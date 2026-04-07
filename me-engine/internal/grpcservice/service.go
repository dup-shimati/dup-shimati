// Package grpcservice implements the TabletService gRPC server.
//
// This file provides the handler implementations that delegate to
// the TabletServer. It requires protoc-generated stubs from
// proto/dup_shimati/v1/service.proto.
//
// Build:
//   protoc --go_out=. --go-grpc_out=. proto/dup_shimati/v1/service.proto
//   go build ./...
//
// Until protoc is run, this package compiles but the Serve() function
// returns an error. The TabletServer's direct Go API is used instead.
package grpcservice

import (
	"context"
	"fmt"
	"log/slog"
	"net"
	"time"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/gala"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
)

// Service wraps the TabletServer for gRPC exposure.
type Service struct {
	srv    *server.TabletServer
	reg    *me.Registry
	disp   *operations.Dispatcher
	logger *slog.Logger
}

// NewService creates a gRPC service wrapper.
func NewService(srv *server.TabletServer, reg *me.Registry, logger *slog.Logger) *Service {
	cfg := srv.GetConfig()
	return &Service{
		srv:    srv,
		reg:    reg,
		disp:   operations.NewDispatcher(reg, cfg),
		logger: logger,
	}
}

// SetMe handles the ASARU RPC.
func (s *Service) SetMe(ctx context.Context, meID string, val me.Value) error {
	s.logger.Info("gRPC SetMe", "me_id", meID)
	return s.srv.SetMe(meID, val)
}

// ReadState handles the NAMTILLAKU RPC.
func (s *Service) ReadState(ctx context.Context, gateLevel uint32) map[string]me.Value {
	view := s.srv.ReadState()
	return view.ME
}

// ComputeDestiny handles the ZAHRIM RPC.
func (s *Service) ComputeDestiny(ctx context.Context) (*destiny.Result, string) {
	cfg := s.srv.GetConfig()
	result := destiny.ComputeInProcess(cfg)
	interp := gala.Interpret(result)
	return result, interp.Summary
}

// HealthCheck handles the ADDU RPC.
func (s *Service) HealthCheck(ctx context.Context) server.HealthReport {
	return s.srv.HealthCheck()
}

// TraverseGate handles ASARE/NEBERU/TUTU RPCs.
func (s *Service) TraverseGate(ctx context.Context, direction string, target uint8) error {
	_, err := s.srv.TraverseGate(direction, target)
	return err
}

// Serve starts the gRPC server on the given address.
// This requires protoc-generated stubs to be compiled.
// Without them, it serves a basic TCP health check.
func (s *Service) Serve(ctx context.Context, addr string) error {
	listener, err := net.Listen("tcp", addr)
	if err != nil {
		return fmt.Errorf("listen %s: %w", addr, err)
	}
	defer listener.Close()

	s.logger.Info("gRPC service listening", "addr", addr)

	// Without protoc-generated stubs, we serve a basic TCP healthcheck.
	// Clients connect, receive a status line, and disconnect.
	go func() {
		for {
			conn, err := listener.Accept()
			if err != nil {
				return
			}
			h := s.srv.HealthCheck()
			msg := fmt.Sprintf("DUP-SHIMATI OK melam=%.3f status=%s decrees=%d\n",
				h.MeLam, h.MeLamStatus, h.DecreeCount)
			conn.Write([]byte(msg))
			conn.Close()
		}
	}()

	// Wait for context cancellation
	<-ctx.Done()
	s.logger.Info("gRPC service shutting down")
	return nil
}

// StreamDestiny handles the GUGAL RPC (server-streaming).
// Sends destiny updates at the specified interval.
func (s *Service) StreamDestiny(ctx context.Context, interval time.Duration, callback func(*destiny.Result, string) error) error {
	ticker := time.NewTicker(interval)
	defer ticker.Stop()

	for {
		select {
		case <-ctx.Done():
			return nil
		case <-ticker.C:
			cfg := s.srv.GetConfig()
			result := destiny.ComputeInProcess(cfg)
			interp := gala.Interpret(result)
			if err := callback(result, interp.Summary); err != nil {
				return err
			}
		}
	}
}
