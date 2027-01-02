package grpcservice

import (
	"context"
	"testing"

	pb "github.com/dup-shimati/dup-shimati/me-engine/proto/v1"
)

func TestSetAndReadReportBrokenRules(t *testing.T) {
	reg := registry(t)
	srv := persistent(t, reg, t.TempDir())
	defer srv.Close()
	client, stop := start(t, srv, reg)
	defer stop()

	set, err := client.SetMe(context.Background(), &pb.SetMeRequest{
		MeId:  "compact_dimensions",
		Value: &pb.MeValue{Value: &pb.MeValue_Integer{Integer: 6}},
	})
	if err != nil {
		t.Fatal(err)
	}
	read, err := client.ReadState(context.Background(), &pb.ReadStateRequest{})
	if err != nil {
		t.Fatal(err)
	}
	want := "m_theory_topology: Topology incompatible with compact dimension count"
	for name, got := range map[string][]string{"set": set.GetWarnings(), "read": read.GetWarnings()} {
		if len(got) != 1 || got[0] != want {
			t.Errorf("%s warnings = %q", name, got)
		}
	}
}
