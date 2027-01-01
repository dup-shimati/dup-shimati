//go:build cgo

package grpcservice

import (
	"context"
	"io"
	"log/slog"
	"net"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"google.golang.org/grpc"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/credentials/insecure"
	"google.golang.org/grpc/status"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
	pb "github.com/dup-shimati/dup-shimati/me-engine/proto/v1"
)

// sockDir returns a 0700 directory with a path short enough for a Unix socket.
func sockDir(t *testing.T) string {
	t.Helper()
	dir, err := os.MkdirTemp("", "g")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	return dir
}

func registry(t *testing.T) *me.Registry {
	t.Helper()
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	return reg
}

// start serves srv on a fresh socket and returns a client and a stop function.
func start(t *testing.T, srv *server.TabletServer, reg *me.Registry) (pb.TabletServiceClient, func()) {
	t.Helper()
	path := filepath.Join(sockDir(t), "s")
	lis, err := Listen("unix://" + path)
	if err != nil {
		t.Fatal(err)
	}
	info, err := os.Stat(path)
	if err != nil {
		t.Fatal(err)
	}
	if info.Mode().Perm() != 0o600 {
		t.Errorf("socket mode %o, want 600", info.Mode().Perm())
	}
	gs := NewServer(srv, reg, slog.New(slog.NewTextHandler(io.Discard, nil)), 0)
	go func() { _ = gs.Serve(lis) }()
	conn, err := grpc.NewClient("unix://"+path, grpc.WithTransportCredentials(insecure.NewCredentials()))
	if err != nil {
		t.Fatal(err)
	}
	return pb.NewTabletServiceClient(conn), func() {
		conn.Close()
		gs.Stop()
		srv.Close()
	}
}

func persistent(t *testing.T, reg *me.Registry, dir string) *server.TabletServer {
	t.Helper()
	srv, err := server.NewPersistentTabletServer(reg, filepath.Join(dir, "wal"), filepath.Join(dir, "key"), []byte("pass"))
	if err != nil {
		t.Fatal(err)
	}
	return srv
}

func dims(n int64) *pb.SetMeRequest {
	return &pb.SetMeRequest{MeId: "spatial_dimensions", Value: &pb.MeValue{Value: &pb.MeValue_Integer{Integer: n}}}
}

func TestSetSurvivesRestart(t *testing.T) {
	ctx, reg, dir := context.Background(), registry(t), t.TempDir()

	client, stop := start(t, persistent(t, reg, dir), reg)
	if _, err := client.SetMe(ctx, dims(7)); err != nil {
		t.Fatal(err)
	}
	stop()

	client, stop = start(t, persistent(t, reg, dir), reg)
	defer stop()
	state, err := client.ReadState(ctx, &pb.ReadStateRequest{})
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range state.MeValues {
		if e.MeId == "spatial_dimensions" {
			if got := e.Value.GetInteger(); got != 7 {
				t.Fatalf("spatial_dimensions = %d, want 7", got)
			}
			health, err := client.HealthCheck(ctx, &pb.HealthRequest{})
			if err != nil {
				t.Fatal(err)
			}
			if health.DecreeCount != 1 {
				t.Errorf("decree count %d, want 1", health.DecreeCount)
			}
			return
		}
	}
	t.Fatal("spatial_dimensions missing from state")
}

func TestRejections(t *testing.T) {
	ctx, reg := context.Background(), registry(t)
	memory, stopMemory := start(t, server.NewTabletServer(reg), reg)
	defer stopMemory()
	saved, stopSaved := start(t, persistent(t, reg, t.TempDir()), reg)
	defer stopSaved()

	want := func(name string, code codes.Code, err error) {
		t.Helper()
		if status.Code(err) != code {
			t.Errorf("%s: got %v, want %v", name, err, code)
		}
	}
	_, err := memory.SetMe(ctx, dims(7))
	want("set without passphrase", codes.FailedPrecondition, err)
	_, err = saved.SetMe(ctx, dims(-1))
	want("out of range", codes.InvalidArgument, err)
	_, err = saved.SetMe(ctx, &pb.SetMeRequest{MeId: "nope", Value: dims(1).Value})
	want("unknown ME", codes.InvalidArgument, err)
	_, err = saved.SetMe(ctx, &pb.SetMeRequest{MeId: "spatial_dimensions"})
	want("missing value", codes.InvalidArgument, err)
	_, err = saved.ReadState(ctx, &pb.ReadStateRequest{GateLevel: 3})
	want("another gate", codes.InvalidArgument, err)
	_, err = saved.SystemHash(ctx, &pb.SystemHashRequest{})
	want("not built yet", codes.Unimplemented, err)
}

// A client that never finishes its request must not block shutdown.
func TestShutdownWithUnfinishedRequest(t *testing.T) {
	reg := registry(t)
	path := "unix://" + filepath.Join(sockDir(t), "s")
	lis, err := Listen(path)
	if err != nil {
		t.Fatal(err)
	}
	gs := NewServer(server.NewTabletServer(reg), reg, slog.New(slog.NewTextHandler(io.Discard, nil)), 0)
	go func() { _ = gs.Serve(lis) }()
	conn, err := grpc.NewClient(path, grpc.WithTransportCredentials(insecure.NewCredentials()))
	if err != nil {
		t.Fatal(err)
	}
	defer conn.Close()
	if _, err := conn.NewStream(context.Background(), &grpc.StreamDesc{ClientStreams: true}, pb.TabletService_SetMe_FullMethodName); err != nil {
		t.Fatal(err)
	}
	// A second call on the same connection proves the first one has arrived.
	if _, err := pb.NewTabletServiceClient(conn).HealthCheck(context.Background(), &pb.HealthRequest{}); err != nil {
		t.Fatal(err)
	}

	done := make(chan struct{})
	go func() {
		Shutdown(gs, 100*time.Millisecond)
		close(done)
	}()
	select {
	case <-done:
	case <-time.After(5 * time.Second):
		t.Fatal("Shutdown did not return")
	}
}

func TestListenRefuses(t *testing.T) {
	refused := func(name, addr string) {
		t.Helper()
		lis, err := Listen(addr)
		if err == nil {
			lis.Close()
			t.Errorf("%s: Listen(%q) succeeded", name, addr)
		}
	}
	for _, addr := range []string{"127.0.0.1:0", "unix://s", "unix:s"} {
		if _, err := Listen(addr); err == nil || !strings.Contains(err.Error(), "want unix:///absolute/path") {
			t.Errorf("Listen(%q) = %v, want the address format error", addr, err)
		}
	}

	shared := sockDir(t)
	if err := os.Chmod(shared, 0o777); err != nil {
		t.Fatal(err)
	}
	refused("parent others can write to", "unix://"+filepath.Join(shared, "run", "s"))

	open := sockDir(t)
	if err := os.Chmod(open, 0o755); err != nil {
		t.Fatal(err)
	}
	refused("directory others can read", "unix://"+filepath.Join(open, "s"))

	dir := sockDir(t)
	link := filepath.Join(sockDir(t), "l")
	if err := os.Symlink(dir, link); err != nil {
		t.Fatal(err)
	}
	refused("symlinked directory", "unix://"+filepath.Join(link, "s"))

	file := filepath.Join(dir, "f")
	if err := os.WriteFile(file, []byte("keep"), 0o600); err != nil {
		t.Fatal(err)
	}
	refused("regular file", "unix://"+file)
	if b, _ := os.ReadFile(file); string(b) != "keep" {
		t.Error("Listen changed a regular file")
	}

	live := "unix://" + filepath.Join(dir, "live")
	lis, err := Listen(live)
	if err != nil {
		t.Fatal(err)
	}
	defer lis.Close()
	refused("socket in use", live)
}

func TestListenReplacesDeadSocket(t *testing.T) {
	path := filepath.Join(sockDir(t), "s")
	old, err := net.Listen("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	old.(*net.UnixListener).SetUnlinkOnClose(false)
	old.Close()

	lis, err := Listen("unix://" + path)
	if err != nil {
		t.Fatal(err)
	}
	lis.Close()
}
