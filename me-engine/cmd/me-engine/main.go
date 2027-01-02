// Package main is the entry point for the Tablet of Destinies ME Engine.
//
// It initializes configuration, logging, the ME registry, the WAL
// (via CGo bridge to Rust), and the TabletServer. Then it starts
// the TUI or runs in headless mode.
//
// Usage:
//
//	me-engine                     # Interactive TUI mode
//	me-engine --config tablet.toml # Custom config
//	me-engine --headless           # Headless mode, serves gRPC if configured
package main

import (
	"context"
	"flag"
	"fmt"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/bridge"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/config"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/grpcservice"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/logging"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func main() {
	// Parse flags
	configPath := flag.String("config", "tablet.toml", "Path to configuration file")
	headless := flag.Bool("headless", false, "Run in headless mode (no TUI)")
	flag.Parse()

	// The default file is optional. A file the caller named is not: starting on
	// the defaults would create a new tablet in the current directory.
	flag.Visit(func(f *flag.Flag) {
		if f.Name != "config" {
			return
		}
		if _, err := os.Stat(*configPath); err != nil {
			fmt.Fprintf(os.Stderr, "FATAL: config: %v\n", err)
			os.Exit(1)
		}
	})

	// --- M0.3: Load configuration ---
	cfg, err := config.Load(*configPath)
	if err != nil {
		fmt.Fprintf(os.Stderr, "FATAL: %v\n", err)
		os.Exit(1)
	}

	// Validate
	warnings := config.Validate(cfg)
	for _, w := range warnings {
		fmt.Fprintf(os.Stderr, "CONFIG WARNING: %s\n", w)
	}

	// --- M0.4: Initialize logging ---
	logger, err := logging.Init(logging.Config{
		Level:           cfg.Logging.Level,
		Format:          cfg.Logging.Format,
		File:            cfg.Logging.File,
		RedactSensitive: cfg.Logging.RedactSensitive,
	})
	if err != nil {
		fmt.Fprintf(os.Stderr, "FATAL: logging init: %v\n", err)
		os.Exit(1)
	}

	logger.Info("Dup Shimati starting",
		"name", cfg.Tablet.Name,
		"spec", fmt.Sprintf("%d.%d", cfg.Tablet.SpecMajor, cfg.Tablet.SpecMinor),
	)

	// --- Register physics ME ---
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		logger.Error("failed to register physics ME", "error", err)
		os.Exit(1)
	}
	logger.Info("ME registry loaded", "count", reg.Count())

	// Verify evaluation order (detect cycles)
	order, err := reg.EvalOrder()
	if err != nil {
		logger.Error("dependency cycle detected", "error", err)
		os.Exit(1)
	}
	logger.Debug("evaluation order", "order", strings.Join(order, " -> "))

	// --- Create TabletServer ---
	// Headless mode saves changes when TABLET_PASSPHRASE unlocks the holder key.
	// Interactive mode is a demo and stays in memory.
	srv := server.NewTabletServer(reg)
	if pass := []byte(os.Getenv("TABLET_PASSPHRASE")); *headless && len(pass) > 0 {
		_ = os.Unsetenv("TABLET_PASSPHRASE")
		srv, err = server.NewPersistentTabletServer(reg, cfg.Storage.WALDir, cfg.Holder.KeyFile, pass, bridge.KdfParams{
			MemoryKiB: cfg.Crypto.Argon2MemoryKB, Iterations: cfg.Crypto.Argon2Iterations, Lanes: cfg.Crypto.Argon2Parallelism,
		})
		clear(pass)
		if err != nil {
			logger.Error("failed to open the tablet", "error", err)
			os.Exit(1)
		}
	}

	// --- M1.5: Signal handling for graceful shutdown ---
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()

	// Print startup summary
	health := srv.HealthCheck()
	logger.Info("Tablet ready",
		"me_lam", fmt.Sprintf("%.3f", health.MeLam),
		"status", health.MeLamStatus,
		"persisted", health.Persisted,
		"decrees", health.DecreeCount,
	)

	if *headless {
		// Headless: serve the API if configured, then wait for a signal.
		if addr := cfg.GRPC.ListenAddr; addr != "" {
			lis, err := grpcservice.Listen(addr)
			if err != nil {
				logger.Error("gRPC", "error", err)
				os.Exit(1)
			}
			gs := grpcservice.NewServer(srv, reg, logger, int(cfg.GRPC.MaxMessageBytes))
			go func() {
				if err := gs.Serve(lis); err != nil {
					logger.Error("gRPC", "error", err)
					stop()
				}
			}()
			defer gs.Stop()
			if !srv.IsPersisted() {
				logger.Warn("gRPC API is read-only and shows default values: set TABLET_PASSPHRASE")
			}
			logger.Info("gRPC listening", "addr", addr)
			<-ctx.Done()
			stop() // a second signal now kills the process
			grpcservice.Shutdown(gs, 5*time.Second)
		} else {
			logger.Info("running in headless mode (Ctrl+C to stop)")
			<-ctx.Done()
		}
	} else {
		// Interactive: print state and dispatch demo operations
		fmt.Println("=== DUP SHIMATI - Tablet of Destinies ===")
		fmt.Printf("ME Engine v0.1.0 (Specification %d.%d)\n",
			cfg.Tablet.SpecMajor, cfg.Tablet.SpecMinor)
		fmt.Printf("Registered %d ME in physics domain.\n", reg.Count())
		fmt.Printf("Evaluation order: %s\n", strings.Join(order, " -> "))
		fmt.Println()

		// Create dispatcher for operations demo
		cfgCopy := srv.GetConfig()
		disp := operations.NewDispatcher(reg, cfgCopy)

		// Show state at each gate
		fmt.Println("--- Descending through the Seven Gates ---")
		for gate := 1; gate <= 7; gate++ {
			resp := disp.Execute(operations.Request{Op: operations.OpTutu, GateLevel: gate})
			if resp.OK && resp.GateView != nil {
				fmt.Printf("\nGate %d (%s): %d ME visible, %d stripped\n",
					resp.GateView.Level, resp.GateView.GateName,
					len(resp.GateView.Visible), len(resp.GateView.Stripped))
			}
		}

		fmt.Println()

		// Set spatial_dimensions = 11 (M-theory)
		fmt.Println("--- ASARU: Setting spatial_dimensions = 11 ---")
		if err := srv.SetMe("spatial_dimensions", me.IntVal(11)); err != nil {
			fmt.Printf("  FAILED: %s\n", err)
		} else {
			fmt.Println("  OK. Computed ME re-evaluated.")
		}

		// Run Annuna judgment
		verdicts, allPassed := srv.RunAnnuna()
		fmt.Println()
		fmt.Println("--- ANNUNA JUDGMENT ---")
		judges := []string{
			"Mathematical Consistency", "Physical Realizability",
			"Structural Stability", "Information Coherence",
			"Entropic Viability", "Observability", "Self-Consistency",
		}
		for i, v := range verdicts {
			mark := "PASS"
			if !v {
				mark = "FAIL"
			}
			fmt.Printf("  Judge %d (%s): %s\n", i+1, judges[i], mark)
		}
		fmt.Printf("  All passed: %v\n", allPassed)

		// Health check
		fmt.Println()
		health = srv.HealthCheck()
		fmt.Printf("ADDU (health): me-lam=%.3f status=%s action=%s decrees=%d\n",
			health.MeLam, health.MeLamStatus, health.Action, health.DecreeCount)

		fmt.Println()
		fmt.Println("The Tablet awaits.")
	}

	// Graceful shutdown
	srv.Close()
	logger.Info("Tablet shut down",
		"decrees", srv.Sequence(),
	)
}
