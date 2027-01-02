// Package grpcservice serves the TabletService gRPC API on a Unix socket.
//
// The socket's directory is the access control: only the holder's user (and
// root) can reach it. There is no other authentication, so TCP is refused.
//
// SetMe, ReadState and HealthCheck work. The other methods return Unimplemented.
package grpcservice

import (
	"context"
	"errors"
	"fmt"
	"io/fs"
	"log/slog"
	"maps"
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"
	"time"

	"google.golang.org/grpc"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/status"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
	pb "github.com/dup-shimati/dup-shimati/me-engine/proto/v1"
)

// Listen opens the Unix socket named by addr, written unix:///absolute/path.
// It creates the parent directory if needed and rejects one that other users
// can enter.
func Listen(addr string) (net.Listener, error) {
	path, ok := strings.CutPrefix(addr, "unix://")
	path = filepath.Clean(path)
	if !ok || !filepath.IsAbs(path) {
		return nil, fmt.Errorf("grpc.listen_addr %q: want unix:///absolute/path", addr)
	}

	dir := filepath.Dir(path)
	if err := os.MkdirAll(dir, 0o700); err != nil {
		return nil, fmt.Errorf("socket directory: %w", err)
	}
	info, err := os.Lstat(dir)
	if err != nil {
		return nil, fmt.Errorf("socket directory: %w", err)
	}
	owner, ok := info.Sys().(*syscall.Stat_t)
	if !info.IsDir() || info.Mode().Perm()&0o077 != 0 || !ok || int(owner.Uid) != os.Getuid() {
		return nil, fmt.Errorf("socket directory %s: want a directory you own with mode 0700", dir)
	}

	// Whoever can rename a parent can put another socket at this path.
	real, err := filepath.EvalSymlinks(dir)
	if err != nil {
		return nil, fmt.Errorf("socket directory: %w", err)
	}
	for _, p := range []string{dir, real} {
		if err := checkParents(p); err != nil {
			return nil, err
		}
	}

	// Remove a socket left behind by an engine that did not shut down.
	switch old, err := os.Lstat(path); {
	case errors.Is(err, fs.ErrNotExist):
	case err != nil:
		return nil, fmt.Errorf("socket %s: %w", path, err)
	case old.Mode()&fs.ModeSocket == 0:
		return nil, fmt.Errorf("%s exists and is not a socket", path)
	default:
		if conn, err := net.Dial("unix", path); err == nil {
			conn.Close()
			return nil, fmt.Errorf("another engine already listens on %s", path)
		}
		if err := os.Remove(path); err != nil {
			return nil, fmt.Errorf("remove old socket: %w", err)
		}
	}

	lis, err := net.Listen("unix", path)
	if err != nil {
		return nil, fmt.Errorf("listen %s: %w", path, err)
	}
	if err := os.Chmod(path, 0o600); err != nil {
		lis.Close()
		return nil, fmt.Errorf("socket mode: %w", err)
	}
	return lis, nil
}

// checkParents rejects a path that a user other than the owner or root could
// redirect: every part belongs to one of them, and no directory is writable by
// others unless its sticky bit protects the entries.
func checkParents(path string) error {
	for p := path; ; p = filepath.Dir(p) {
		info, err := os.Lstat(p)
		if err != nil {
			return fmt.Errorf("socket directory: %w", err)
		}
		owner, ok := info.Sys().(*syscall.Stat_t)
		if !ok || (int(owner.Uid) != os.Getuid() && owner.Uid != 0) {
			return fmt.Errorf("socket directory: %s belongs to another user", p)
		}
		if info.IsDir() && info.Mode().Perm()&0o022 != 0 && info.Mode()&fs.ModeSticky == 0 {
			return fmt.Errorf("socket directory: other users can write to %s", p)
		}
		if p == filepath.Dir(p) {
			return nil
		}
	}
}

// Shutdown lets running requests finish for up to timeout, then cuts them off.
func Shutdown(gs *grpc.Server, timeout time.Duration) {
	timer := time.AfterFunc(timeout, gs.Stop)
	defer timer.Stop()
	gs.GracefulStop()
}

type service struct {
	pb.UnimplementedTabletServiceServer
	srv    *server.TabletServer
	reg    *me.Registry
	logger *slog.Logger
}

// NewServer returns a gRPC server for srv. Serve it only on a listener from
// Listen. A maxBytes of 0 keeps the gRPC default message size.
func NewServer(srv *server.TabletServer, reg *me.Registry, logger *slog.Logger, maxBytes int) *grpc.Server {
	var opts []grpc.ServerOption
	if maxBytes > 0 {
		opts = append(opts, grpc.MaxRecvMsgSize(maxBytes))
	}
	gs := grpc.NewServer(opts...)
	pb.RegisterTabletServiceServer(gs, &service{srv: srv, reg: reg, logger: logger})
	return gs
}

// SetMe handles ASARU. Without a persistent server there is no signature and
// no log, so it refuses the write.
func (s *service) SetMe(_ context.Context, req *pb.SetMeRequest) (*pb.SetMeResponse, error) {
	if !s.srv.IsPersisted() {
		return nil, status.Error(codes.FailedPrecondition, "read-only: start the engine with TABLET_PASSPHRASE")
	}
	def, ok := s.reg.Get(req.GetMeId())
	if !ok {
		return nil, status.Error(codes.InvalidArgument, "unknown ME")
	}
	if def.Computed {
		return nil, status.Error(codes.InvalidArgument, "cannot set a computed ME")
	}
	val, err := fromProto(req.GetValue())
	if err == nil {
		err = def.Validate(val)
	}
	if err != nil {
		return nil, status.Error(codes.InvalidArgument, err.Error())
	}
	if err := s.srv.SetMe(def.ID, val); err != nil {
		s.logger.Warn("SetMe failed", "me_id", def.ID, "error", err)
		return nil, status.Error(codes.FailedPrecondition, err.Error())
	}
	return &pb.SetMeResponse{Success: true, Warnings: s.warnings()}, nil
}

// ReadState handles NAMTILLAKU. It returns the server's current gate view.
func (s *service) ReadState(_ context.Context, req *pb.ReadStateRequest) (*pb.ReadStateResponse, error) {
	view := s.srv.ReadState()
	if req.GetGateLevel() != uint32(view.Gate) {
		return nil, status.Errorf(codes.InvalidArgument, "only gate %d is readable", view.Gate)
	}
	entries := func(values map[string]me.Value, computed bool) []*pb.MeEntry {
		var out []*pb.MeEntry
		for _, id := range slices.Sorted(maps.Keys(values)) {
			e := &pb.MeEntry{MeId: id, Value: toProto(values[id]), IsComputed: computed}
			if f, ok := view.Fidelity[id]; ok {
				e.Fidelity = fidelityName(f)
			}
			out = append(out, e)
		}
		return out
	}
	return &pb.ReadStateResponse{
		MeValues:       entries(view.ME, false),
		ComputedValues: entries(view.Computed, true),
		Narrative:      view.Narrative,
		GateLevel:      uint32(view.Gate),
		Warnings:       s.warnings(),
	}, nil
}

func (s *service) warnings() []string {
	var out []string
	for _, v := range s.reg.Violations(s.srv.GetConfig()) {
		out = append(out, v.String())
	}
	return out
}

// HealthCheck handles ADDU.
func (s *service) HealthCheck(context.Context, *pb.HealthRequest) (*pb.HealthResponse, error) {
	h := s.srv.HealthCheck()
	return &pb.HealthResponse{
		MeLam:                 h.MeLam,
		MeLamStatus:           h.MeLamStatus,
		RestoringAction:       h.Action,
		ExplorationEfficiency: h.Components.E,
		DiscoveryRate:         h.Components.D,
		NoveltyDistribution:   h.Components.N,
		ConvergenceSignal:     h.Components.C,
		IntegritySignal:       h.Components.I,
		DecreeCount:           h.DecreeCount,
		UptimeSeconds:         uint64(h.Uptime.Seconds()),
	}, nil
}

func fromProto(v *pb.MeValue) (me.Value, error) {
	switch x := v.GetValue().(type) {
	case *pb.MeValue_Integer:
		return me.IntVal(x.Integer), nil
	case *pb.MeValue_Float64:
		return me.FloatVal(x.Float64), nil
	case *pb.MeValue_Boolean:
		return me.BoolVal(x.Boolean), nil
	case *pb.MeValue_EnumValue:
		return me.EnumVal(x.EnumValue), nil
	default:
		return me.Value{}, errors.New("value missing or of an unsupported type")
	}
}

func toProto(v me.Value) *pb.MeValue {
	switch v.Kind {
	case me.DomainInteger:
		return &pb.MeValue{Value: &pb.MeValue_Integer{Integer: v.Int}}
	case me.DomainFloat:
		return &pb.MeValue{Value: &pb.MeValue_Float64{Float64: v.Float}}
	case me.DomainBoolean:
		return &pb.MeValue{Value: &pb.MeValue_Boolean{Boolean: v.Bool}}
	case me.DomainEnum:
		return &pb.MeValue{Value: &pb.MeValue_EnumValue{EnumValue: v.Str}}
	}
	return &pb.MeValue{}
}

func fidelityName(f me.Fidelity) string {
	switch f {
	case me.FidelityExact:
		return "EXACT"
	case me.FidelityNumerical:
		return "NUMERICAL"
	case me.FidelityScaling:
		return "SCALING"
	case me.FidelitySurrogate:
		return "SURROGATE"
	}
	return ""
}
