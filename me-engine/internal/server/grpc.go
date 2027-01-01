// Package server implements the Tablet API service.
//
// The TabletServer maps operations to the ME registry and persists
// state changes to the Rust WAL via the CGo bridge.
package server

import (
	"context"
	"encoding/json"
	"fmt"
	"sync"
	"time"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/bridge"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/gate"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/stability"
)

// TabletServer is the central coordinator for the Tablet of Destinies.
//
// It holds the ME registry, current configuration, gate session,
// stability controller, and optionally a Rust WAL handle for persistence.
type TabletServer struct {
	mu      sync.RWMutex
	reg     *me.Registry
	config  *me.Configuration
	session *gate.Session
	melam   *stability.Components

	sequence  uint64
	startedAt time.Time

	// WAL handle via CGo bridge. Nil = in-memory mode (tests).
	abzu     *bridge.AbzuHandle
	dead     bool
	readOnly bool
}

// NewTabletServer creates a server in memory-only mode (for tests).
func NewTabletServer(reg *me.Registry) *TabletServer {
	return newServer(reg, nil)
}

// NewPersistentTabletServer creates a server backed by an encrypted Rust WAL.
// The passphrase unlocks the holder key in keyFile, which is created on first
// use. Values from earlier runs are replayed into the configuration.
func NewPersistentTabletServer(reg *me.Registry, walDir, keyFile string, passphrase []byte) (*TabletServer, error) {
	abzu, err := bridge.AbzuOpenHolder(walDir, keyFile, passphrase)
	if err != nil {
		return nil, fmt.Errorf("failed to open WAL: %w", err)
	}

	s := newServer(reg, abzu)
	if err := s.replay(); err != nil {
		abzu.Close()
		return nil, fmt.Errorf("replay WAL: %w", err)
	}
	s.dead = abzu.IsDead()
	return s, nil
}

// decree is the payload of one persisted change.
type decree struct {
	Op    string   `json:"op"`
	MeID  string   `json:"me_id"`
	Value me.Value `json:"value"`
}

// replay applies recovered decrees. An unknown or out-of-range value is an
// error: starting with part of the state would be silent data loss.
func (s *TabletServer) replay() error {
	payloads, err := s.abzu.Replay()
	if err != nil {
		return err
	}
	for i, p := range payloads {
		var d decree
		if err := json.Unmarshal(p, &d); err != nil {
			return fmt.Errorf("decree %d: %w", i, err)
		}
		def, ok := s.reg.Get(d.MeID)
		if !ok || def.Computed {
			return fmt.Errorf("decree %d: %q is not a settable ME", i, d.MeID)
		}
		if err := def.Validate(d.Value); err != nil {
			return fmt.Errorf("decree %d: %w", i, err)
		}
		s.config.Set(d.MeID, d.Value)
	}
	s.sequence = uint64(len(payloads))
	_, err = me.Evaluate(s.reg, s.config)
	return err
}

func newServer(reg *me.Registry, abzu *bridge.AbzuHandle) *TabletServer {
	cfg := me.NewConfiguration("initial")
	for _, id := range reg.IDs() {
		if def, ok := reg.Get(id); ok && !def.Computed {
			cfg.Set(id, def.Default)
		}
	}
	_, _ = me.Evaluate(reg, cfg)

	return &TabletServer{
		reg: reg, config: cfg, session: gate.NewSession(),
		melam:     &stability.Components{E: 0.5, D: 0.5, N: 0.5, C: 0.5, I: 1.0},
		startedAt: time.Now(), abzu: abzu,
	}
}

// Close releases the WAL handle. Must be called before process exit.
func (s *TabletServer) Close() {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.abzu != nil {
		s.abzu.Close()
		s.abzu = nil
	}
}

// persistDecree writes a change to the WAL. Nil abzu = no-op (tests).
func (s *TabletServer) persistDecree(op string, meID string, val me.Value) error {
	if s.abzu == nil {
		return nil
	}
	bytes, err := json.Marshal(decree{Op: op, MeID: meID, Value: val})
	if err != nil {
		return fmt.Errorf("serialize decree: %w", err)
	}
	return s.abzu.Commit(bytes)
}

// SetMe implements ASARU: set a single ME value, persisted to WAL.
func (s *TabletServer) SetMe(meID string, val me.Value) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	if s.dead {
		return fmt.Errorf("Tablet is dead")
	}
	def, ok := s.reg.Get(meID)
	if !ok {
		return fmt.Errorf("unknown ME: %s", meID)
	}
	if def.Computed {
		return fmt.Errorf("cannot set computed ME: %s", meID)
	}
	if err := def.Validate(val); err != nil {
		return err
	}

	if s.readOnly {
		return fmt.Errorf("Tablet is read-only after a failed write; restart to recover")
	}

	old := s.config.Values[meID]
	restore := func() {
		s.config.Set(meID, old)
		_, _ = me.Evaluate(s.reg, s.config)
	}

	s.config.Set(meID, val)
	if _, err := me.Evaluate(s.reg, s.config); err != nil {
		restore()
		return fmt.Errorf("evaluation: %w", err)
	}
	if err := s.persistDecree("ASARU", meID, val); err != nil {
		// A failed write may leave a torn record. Appending after it would
		// lose the later decrees, so stop until recovery has run.
		restore()
		s.readOnly = true
		return fmt.Errorf("persist (the change may still appear after restart): %w", err)
	}
	s.sequence++
	return nil
}

// ReadState implements NAMTILLAKU: read state at the current gate level.
func (s *TabletServer) ReadState() gate.View {
	s.mu.RLock()
	defer s.mu.RUnlock()

	narrative := ""
	if s.session.CurrentGate == gate.AnKi {
		v := s.config.GetFloat("biological_viability", 0)
		if v > 0.5 {
			narrative = fmt.Sprintf("A viable universe (viability=%.2f)", v)
		} else if v > 0 {
			narrative = fmt.Sprintf("A marginally viable universe (viability=%.2f)", v)
		} else {
			narrative = "A barren universe: no biological viability."
		}
	}
	return gate.Project(s.config, s.reg, s.session.CurrentGate, narrative)
}

// TraverseGate implements ASARE/NEBERU/TUTU.
func (s *TabletServer) TraverseGate(direction string, target uint8) (gate.View, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	var err error
	switch direction {
	case "descend":
		err = s.session.Descend()
	case "ascend":
		err = s.session.Ascend()
	case "jump":
		err = s.session.JumpTo(gate.Number(target))
	default:
		err = fmt.Errorf("unknown direction: %s", direction)
	}
	if err != nil {
		return gate.View{}, err
	}
	return gate.Project(s.config, s.reg, s.session.CurrentGate, ""), nil
}

// RunAnnuna runs the seven judges.
func (s *TabletServer) RunAnnuna() ([7]bool, bool) {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return gate.RunAnnunaJudgment(s.config)
}

// HealthCheck implements ADDU.
func (s *TabletServer) HealthCheck() HealthReport {
	s.mu.RLock()
	defer s.mu.RUnlock()

	ml := stability.ComputeMeLam(s.melam)
	status := stability.Classify(ml)
	action := stability.DetermineAction(s.melam, ml)

	var dc uint64
	if s.abzu != nil {
		dc, _ = s.abzu.DecreeCount()
	} else {
		dc = s.sequence
	}

	return HealthReport{
		MeLam: ml, MeLamStatus: status.String(), Action: action.String(),
		Components: *s.melam, DecreeCount: dc,
		Uptime: time.Since(s.startedAt), GatePosition: uint8(s.session.CurrentGate),
		Persisted: s.abzu != nil, IsDead: s.dead,
	}
}

// UpdateMeLamComponents updates me-lam input signals.
func (s *TabletServer) UpdateMeLamComponents(c stability.Components) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.melam = &c
}

// GetConfig returns a copy of the current configuration.
func (s *TabletServer) GetConfig() *me.Configuration {
	s.mu.RLock()
	defer s.mu.RUnlock()
	cp := me.NewConfiguration(s.config.ID)
	for id, val := range s.config.Values {
		cp.Set(id, val)
	}
	cp.Resolved = s.config.Resolved
	return cp
}

// Sequence returns the current decree sequence number.
func (s *TabletServer) Sequence() uint64 {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.sequence
}

// IsPersisted returns whether the server is backed by a WAL.
func (s *TabletServer) IsPersisted() bool {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.abzu != nil
}

// HealthReport is the result of a health check.
type HealthReport struct {
	MeLam        float64
	MeLamStatus  string
	Action       string
	Components   stability.Components
	DecreeCount  uint64
	Uptime       time.Duration
	GatePosition uint8
	Persisted    bool
	IsDead       bool
}

// Serve starts the gRPC service on the given address.
// Use grpcservice.NewService() for the full gRPC wrapper.
// This method provides a convenience entrypoint that delegates to grpcservice.
func (s *TabletServer) Serve(ctx context.Context, addr string, reg *me.Registry) error {
	if addr == "" {
		return fmt.Errorf("gRPC listen address not configured")
	}
	// Note: Full gRPC with protoc-generated stubs requires running:
	//   protoc --go_out=. --go-grpc_out=. proto/dup_shimati/v1/service.proto
	// Until then, the grpcservice.Service serves a TCP health endpoint.
	return fmt.Errorf("gRPC listen address configured but grpcservice not wired into main; use grpcservice.NewService()")
}
