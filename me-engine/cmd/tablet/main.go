// Package main is the `tablet` CLI for the Dup Shimati system.
//
// Usage:
//
//	tablet key-gen          Generate holder keypair
//	tablet key-show         Show public key fingerprint
//	tablet claim            Claim the Tablet (HEGAL)
//	tablet set <me> <val>   Set ME value (ASARU)
//	tablet get <me>         Read ME value (NAMRU)
//	tablet destiny          Compute destiny (ZAHRIM)
//	tablet status           Health check (ADDU)
//	tablet snapshot         Create snapshot (MUMMU)
//	tablet rollback <seq>   Rollback (GISHNUMUNAB)
//	tablet verify           Chain integrity audit (LUGALABDUBUR)
//	tablet export           Export decree range (PAGALGUENNA)
//	tablet gate <level>     Set gate level (TUTU)
//	tablet gates            View all gates (ZIUKKINNA)
//	tablet info             System info
//	tablet compare <me=val> Compare destiny (ENBILULU)
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/bridge"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/config"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func main() {
	if len(os.Args) < 2 {
		printUsage()
		os.Exit(0)
	}

	cmd := os.Args[1]

	// Load config
	cfg, err := config.Load("tablet.toml")
	if err != nil {
		fatal("load config: %v", err)
	}

	// Build registry
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		fatal("register ME: %v", err)
	}

	// TABLET_PASSPHRASE unlocks the holder key and persists changes.
	// Without it the CLI runs in memory.
	srv := server.NewTabletServer(reg)
	if pass := []byte(os.Getenv("TABLET_PASSPHRASE")); len(pass) > 0 {
		_ = os.Unsetenv("TABLET_PASSPHRASE")
		if _, err := os.Stat(cfg.Holder.KeyFile); os.IsNotExist(err) {
			fmt.Fprintf(os.Stderr, "creating holder key %s, keep this passphrase\n", cfg.Holder.KeyFile)
		}
		srv, err = server.NewPersistentTabletServer(reg, cfg.Storage.WALDir, cfg.Holder.KeyFile, pass, bridge.KdfParams{
			MemoryKiB: cfg.Crypto.Argon2MemoryKB, Iterations: cfg.Crypto.Argon2Iterations, Lanes: cfg.Crypto.Argon2Parallelism,
		})
		clear(pass)
		if err != nil {
			fatal("open tablet: %v", err)
		}
	}
	defer srv.Close()

	// Build dispatcher
	srvCfg := srv.GetConfig()
	disp := operations.NewDispatcher(reg, srvCfg)

	switch cmd {
	case "key-gen":
		fmt.Println("Key generation requires Rust FFI (nammu::holder::key_generate).")
		fmt.Printf("Key file path: %s\n", cfg.Holder.KeyFile)
		fmt.Println("Use the Rust CLI or call the FFI function directly.")

	case "key-show":
		fmt.Println("Key display requires Rust FFI (nammu::holder::key_show).")
		fmt.Printf("Key file path: %s\n", cfg.Holder.KeyFile)

	case "claim":
		r := disp.Execute(operations.Request{Op: operations.OpHegal, ConfigID: "cli-holder"})
		printResult("HEGAL (Claim)", r)

	case "set":
		if len(os.Args) < 4 {
			fatal("usage: tablet set <me_id> <value>")
		}
		meID := os.Args[2]
		valStr := os.Args[3]
		val := parseValue(valStr)
		if srv.IsPersisted() {
			if err := srv.SetMe(meID, val); err != nil {
				fatal("set %s: %v", meID, err)
			}
		}
		r := disp.Execute(operations.Request{Op: operations.OpAsaru, MeID: meID, Value: &val})
		if !srv.IsPersisted() {
			fmt.Fprintln(os.Stderr, "WARNING: not saved, set TABLET_PASSPHRASE to persist changes")
		}
		printResult("ASARU (Set)", r)

	case "get":
		if len(os.Args) < 3 {
			fatal("usage: tablet get <me_id>")
		}
		r := disp.Execute(operations.Request{Op: operations.OpNamru, MeID: os.Args[2]})
		printResult("NAMRU (Get)", r)
		if r.Value != nil {
			fmt.Printf("  %s = %s\n", os.Args[2], r.Value.String())
		}

	case "destiny":
		r := disp.Execute(operations.Request{Op: operations.OpZahrim})
		printResult("ZAHRIM (Destiny)", r)
		if r.Destiny != nil {
			d := r.Destiny
			fmt.Printf("  Orbital stability:  %v\n", d.OrbitalStability)
			fmt.Printf("  Atomic binding:     %v\n", d.AtomicBinding)
			fmt.Printf("  Molecular chem:     %v\n", d.MolecularChem)
			fmt.Printf("  Thermo cost:        %.3f\n", d.ThermoCost)
			fmt.Printf("  Force law exponent: %.1f\n", d.ForceLawExponent)
			fmt.Printf("  Bio viability:      %.3f\n", d.BioViability)
			fmt.Printf("  All Annuna passed:  %v\n", d.AllAnnunaPassed)
			fmt.Printf("  Overall viability:  %.3f\n", d.OverallViability)
		}

	case "status":
		r := disp.Execute(operations.Request{Op: operations.OpAddu})
		printResult("ADDU (Status)", r)
		h := srv.HealthCheck()
		fmt.Printf("  me-lam:    %.3f (%s)\n", h.MeLam, h.MeLamStatus)
		fmt.Printf("  action:    %s\n", h.Action)
		fmt.Printf("  decrees:   %d\n", h.DecreeCount)
		fmt.Printf("  persisted: %v\n", h.Persisted)
		fmt.Printf("  dead:      %v\n", h.IsDead)

	case "snapshot":
		r := disp.Execute(operations.Request{Op: operations.OpMummu})
		printResult("MUMMU (Snapshot)", r)

	case "rollback":
		r := disp.Execute(operations.Request{Op: operations.OpGishnumunab})
		printResult("GISHNUMUNAB (Rollback)", r)

	case "verify":
		r := disp.Execute(operations.Request{Op: operations.OpLugalabdubur})
		printResult("LUGALABDUBUR (Verify)", r)

	case "export":
		r := disp.Execute(operations.Request{Op: operations.OpPagalguenna})
		printResult("PAGALGUENNA (Export)", r)

	case "gate":
		if len(os.Args) < 3 {
			fatal("usage: tablet gate <1-7>")
		}
		level, err := strconv.Atoi(os.Args[2])
		if err != nil {
			fatal("invalid gate level: %s", os.Args[2])
		}
		r := disp.Execute(operations.Request{Op: operations.OpTutu, GateLevel: level})
		printResult("TUTU (Gate)", r)
		if r.GateView != nil {
			fmt.Printf("  Gate %d: %s\n", r.GateView.Level, r.GateView.GateName)
			fmt.Printf("  Visible: %d ME, Stripped: %d\n",
				len(r.GateView.Visible), len(r.GateView.Stripped))
		}

	case "gates":
		r := disp.Execute(operations.Request{Op: operations.OpZiukkinna})
		printResult("ZIUKKINNA (All Gates)", r)
		for _, g := range r.AllGates {
			fmt.Printf("  Gate %d: %s (%d visible, %d stripped)\n",
				g.Level, g.GateName, len(g.Visible), len(g.Stripped))
		}

	case "info":
		fmt.Printf("Tablet:     %s\n", cfg.Tablet.Name)
		fmt.Printf("Spec:       %d.%d\n", cfg.Tablet.SpecMajor, cfg.Tablet.SpecMinor)
		fmt.Printf("ME count:   %d\n", reg.Count())
		fmt.Printf("WAL dir:    %s\n", cfg.Storage.WALDir)
		fmt.Printf("Batch mode: %s\n", cfg.Batch.Mode)
		fmt.Printf("Crypto:     %s/%s/%s/%s\n",
			cfg.Crypto.HashAlgorithm, cfg.Crypto.SignatureAlgorithm,
			cfg.Crypto.AEADAlgorithm, cfg.Crypto.KDFAlgorithm)
		r := disp.Execute(operations.Request{Op: operations.OpGibil})
		fmt.Printf("  %s\n", r.Error)

	case "compare":
		if len(os.Args) < 3 {
			fatal("usage: tablet compare <me_id=value> [me_id=value ...]")
		}
		overrides := make(map[string]me.Value)
		for _, arg := range os.Args[2:] {
			parts := strings.SplitN(arg, "=", 2)
			if len(parts) != 2 {
				fatal("invalid override: %s (expected me_id=value)", arg)
			}
			overrides[parts[0]] = parseValue(parts[1])
		}
		r := disp.Execute(operations.Request{Op: operations.OpEnbilulu, Values: overrides})
		printResult("ENBILULU (Compare)", r)

	case "sensitivity":
		meID := ""
		if len(os.Args) >= 3 {
			meID = os.Args[2]
		}
		if meID != "" {
			r := disp.Execute(operations.Request{Op: operations.OpEpadun, MeID: meID})
			printResult("EPADUN (Sensitivity)", r)
		} else {
			r := disp.Execute(operations.Request{Op: operations.OpEnbilululEpadun})
			printResult("ENBILULU-EPADUN (Batch Sensitivity)", r)
		}

	case "pause":
		r := disp.Execute(operations.Request{Op: operations.OpKinma})
		printResult("KINMA (Pause)", r)

	case "resume":
		r := disp.Execute(operations.Request{Op: operations.OpEsiskur})
		printResult("ESISKUR (Resume)", r)

	case "hash":
		r := disp.Execute(operations.Request{Op: operations.OpMesharu})
		printResult("MESHARU (Hash)", r)

	default:
		fmt.Fprintf(os.Stderr, "Unknown command: %s\n", cmd)
		printUsage()
		os.Exit(1)
	}
}

func printUsage() {
	fmt.Println("tablet - Dup Shimati Command Line Interface")
	fmt.Println()
	fmt.Println("Commands:")
	fmt.Println("  key-gen               Generate holder keypair")
	fmt.Println("  key-show              Show public key fingerprint")
	fmt.Println("  claim                 Claim the Tablet (HEGAL)")
	fmt.Println("  set <me> <value>      Set ME value (ASARU)")
	fmt.Println("  get <me>              Read ME value (NAMRU)")
	fmt.Println("  destiny               Compute destiny (ZAHRIM)")
	fmt.Println("  status                Health check (ADDU)")
	fmt.Println("  snapshot              Create snapshot (MUMMU)")
	fmt.Println("  rollback              Rollback to last snapshot")
	fmt.Println("  verify                Chain integrity audit")
	fmt.Println("  export                Export decree range")
	fmt.Println("  gate <1-7>            Set gate level (TUTU)")
	fmt.Println("  gates                 View all gate levels")
	fmt.Println("  info                  System information")
	fmt.Println("  compare <me=val>...   Compare destiny with overrides")
	fmt.Println("  sensitivity [me]      Sensitivity analysis")
	fmt.Println("  pause                 Pause generative ops")
	fmt.Println("  resume                Resume generative ops")
	fmt.Println("  hash                  Full system state hash")
}

func printResult(name string, r operations.Response) {
	if r.OK {
		fmt.Printf("[OK] %s\n", name)
	} else {
		fmt.Printf("[FAIL] %s: %s\n", name, r.Error)
	}
	if r.Error != "" && r.OK {
		fmt.Printf("  %s\n", r.Error)
	}
}

func parseValue(s string) me.Value {
	if s == "true" {
		return me.BoolVal(true)
	}
	if s == "false" {
		return me.BoolVal(false)
	}
	if i, err := strconv.ParseInt(s, 10, 64); err == nil {
		return me.IntVal(i)
	}
	if f, err := strconv.ParseFloat(s, 64); err == nil {
		return me.FloatVal(f)
	}
	return me.EnumVal(s)
}

func fatal(format string, args ...any) {
	fmt.Fprintf(os.Stderr, "FATAL: "+format+"\n", args...)
	os.Exit(1)
}
