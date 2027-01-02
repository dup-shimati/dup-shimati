# Getting Started with Dup Shimati

A first-time user guide for the Tablet of Destinies.

---

## What is Dup Shimati?

Dup Shimati is a generative cosmological state engine. You hold a Tablet -a
persistent, encrypted, append-only record of universe configurations. You set
parameters (spatial dimensions, coupling constants, compactification topology)
and the Tablet computes the destiny of each configuration: can atoms form? Can
orbits be stable? Can life emerge?

The system is built across three languages:

- **Rust** -cryptography, persistence (WAL), exploration engine, security
- **Go** -ME evaluation, operations dispatch, CLI, TUI
- **Kotlin** -physics destiny processor (exact and scaling computations)

## Prerequisites

| Tool | Minimum Version | Check Command |
|------|-----------------|---------------|
| Rust (stable) | 1.88+ | `rustc --version` |
| Go | 1.26+ | `go version` |
| JDK (LTS) | 21+ | `java --version` |

Rust must be installed via [rustup](https://rustup.rs/). Go must include CGo
support (enabled by default on most platforms). The JDK is only needed for the
Kotlin destiny processor and the Compose viewport.

### Platform Notes

- **macOS**: Install Xcode Command Line Tools (`xcode-select --install`) for
  the C linker needed by CGo.
- **Linux (x86_64)**: Ensure `gcc` or `clang` is available for CGo.
- **Windows**: Not currently supported (CGo FFI requires Unix linker).

## Building from Source

```bash
# Clone the repository
git clone https://github.com/dup-shimati/dup-shimati.git
cd dup-shimati

# Build everything (Rust -> Go -> Kotlin, in dependency order)
make all

# Run all tests (308+ across all languages)
make test

# Run benchmarks (Criterion, Rust only)
make bench
```

`make all` builds the command line tool as `me-engine/tablet`. The other guides
call it `tablet`. It reads `tablet.toml` and `data/` from the current
directory, so run it from `me-engine/`:

```bash
cd me-engine
export PATH="$PWD:$PATH"
```

### Build order matters

Rust **must** build before Go. The Go ME engine links against `libnammu` and
`libapsu` via CGo. The Makefile handles this automatically when you use
`make all`.

Individual targets:

```bash
make rust          # Build Rust workspace only
make go            # Build Go ME engine + TUI (requires Rust libs)
make kotlin        # Build Kotlin destiny processor
make lint          # Run clippy + go vet
make rust-doc      # Generate Rust API documentation
```

## Your First Tablet Session

### 1. Run the CLI

The `tablet` CLI is the simplest way to interact with the system:

```bash
# in me-engine
go run ./cmd/tablet/ info
```

Expected output:

```
Tablet:     Tablet of Destinies
Spec:       1.0
ME count:   24
WAL dir:    ./data/wal
Batch mode: default
Crypto:     blake3/ed25519/xchacha20-poly1305/argon2id
  crypto: hash=BLAKE3(50yr), sig=Ed25519(30yr), aead=XChaCha20-Poly1305(40yr), kdf=Argon2id(50yr)
```

### 2. Check System Status

```bash
cd me-engine
go run ./cmd/tablet/ status
```

Expected output:

```
[OK] ADDU (Status)
  ME registered: 24, config values: 24, gate: 1, resolved: true
  me-lam:    0.548 (HEALTHY)
  action:    none
  decrees:   0
  persisted: false
  dead:      false
```

The me-lam value (0.548) indicates the system's equilibrium health. Values in
[0.4, 0.7] are healthy. Its inputs are fixed in the current build.

### 3. Compute a Destiny

With default parameters (3 spatial dimensions, our universe):

```bash
cd me-engine
go run ./cmd/tablet/ destiny
```

Expected output:

```
[OK] ZAHRIM (Destiny)
  Orbital stability:  true
  Atomic binding:     true
  Molecular chem:     true
  Thermo cost:        1.000
  Force law exponent: 2.0
  Bio viability:      0.807
  All Annuna passed:  true
  Overall viability:  0.807
```

### 4. Change a Parameter and See What Happens

Set spatial dimensions to 5 (a universe with 5 large spatial dimensions).

Set a passphrase first. Without `TABLET_PASSPHRASE` the CLI does not save the
change and the next command starts from defaults. The first run creates the
holder key in `data/holder.key`. Keep the passphrase.

```bash
cd me-engine
export TABLET_PASSPHRASE='choose-your-own'
go run ./cmd/tablet/ set spatial_dimensions 5
go run ./cmd/tablet/ destiny
```

Expected output (the first run also says that it creates the key):

```
[OK] ASARU (Set)
[OK] ZAHRIM (Destiny)
  Orbital stability:  false
  Atomic binding:     false
  Molecular chem:     false
  Thermo cost:        1.200
  Force law exponent: 4.0
  Bio viability:      0.000
  All Annuna passed:  false
  Overall viability:  0.000
```

In 5 spatial dimensions, Bertrand's theorem tells us stable closed orbits
cannot exist (the force law exponent is 4 instead of 2). Atoms cannot bind.
Life is impossible. The Annuna judges reject this configuration.

### 5. Explore Gate Levels

The Seven Gates of Inanna's Descent let you peel away layers of abstraction:

```bash
cd me-engine
go run ./cmd/tablet/ gate 1
go run ./cmd/tablet/ gate 7
```

At Gate 1 (shugurra/crown) all 24 ME are visible. At Gate 7 (royal robe) 9 are
visible and 15 are stripped. The CLI prints these counts, not the values.

### 6. Launch the Interactive TUI

For a richer experience, launch the terminal user interface:

```bash
cd viewport/tui
go run ./cmd/tablet/
```

This opens a full-screen terminal application. It runs in memory: it does not
read `tablet.toml` or your saved values. See the
[TUI Manual](tui-manual.md) for keyboard shortcuts and navigation.

## Key Concepts Glossary

| Term | Sumerian Origin | What It Means |
|------|----------------|---------------|
| **ME** (pronounced "may") | divine powers/decrees | A parameter of the universe, set by you or computed. Each ME has a typed domain, range constraints and optional dependencies on other ME. |
| **Decree** | decree of fate | An immutable state change recorded in the WAL. Once written, a decree cannot be altered or deleted. |
| **Gate** | Seven Gates of Inanna's Descent | An abstraction level. Gate 1 shows the most detail; deeper gates show fewer ME. |
| **Annuna** | the seven judges of the underworld | Seven validator functions that evaluate whether a configuration is viable. All seven must pass for a configuration to be classified as viable. |
| **me-lam** | "radiant splendor" | The system's equilibrium health signal. Computed from five components (exploration efficiency, discovery rate, novelty, convergence, integrity), which are fixed in the current build. Target range: [0.4, 0.7]. |
| **Crystal** | compressed history | A distilled summary of the decree chain. The programs do not create Crystals yet. |
| **Tablet** | the Tablet of Destinies | The persistent state of the system: the log (WAL) and the holder key. |
| **Holder** | the one who holds the Tablet | The authenticated user who can issue decrees. Identified by an Ed25519 keypair. |
| **Apsu** | the primordial freshwater abyss | The persistence layer (WAL, decree chain). |
| **Tiamat** | the primordial saltwater chaos | The exploration engine (population, mutation, fitness). A library; the programs do not use it yet. |
| **Mingling** | where Apsu and Tiamat mix | The boundary between exploration and exploitation, governed by UCB1 bandit algorithm and temperature control. A library; the programs do not use it yet. |
| **Nammu** | the primordial mother | The cryptographic foundation (hashing, signing, sealing, KDF). |
| **Destiny** | nam-tar (fate that cannot be altered) | The computed outcome of a configuration: what kind of universe results from these parameters. |
| **Igi-gal** | "great eye" | A self-observation library. The programs do not use it yet. |
| **Nam-shub** | incantation of renewal | The metabolic cycle that distills history into Crystals. A library; the programs do not use it yet. |

## Quick Configuration

The Tablet reads its configuration from `tablet.toml`. Copy the default
config to get started:

```bash
cp config/tablet.toml me-engine/tablet.toml
```

Run the programs from that directory. Settings in the file:

```toml
[tablet]
name = "My Physics Lab"

[storage]
wal_dir = "./data/wal"

[batch]
# No effect yet: every change is synced to disk
mode = "default"

[logging]             # read by me-engine only
level = "info"        # error, warn, info, debug, trace
format = "pretty"     # "json" for production, "pretty" for development

[tui]                 # no effect yet
theme = "default"     # default, dark, light, accessible
show_fidelity = true
```

See the [Configuration Guide](configuration-guide.md) for the complete
reference.

## Next Steps

- [CLI Reference](cli-reference.md) -all commands with examples
- [TUI Manual](tui-manual.md) -keyboard shortcuts and screen layout
- [Emesh DSL Tutorial](emesh-tutorial.md) -writing your own ME definitions
- [Architecture Overview](architecture.md) -how the layers work together
- [Error Recovery](error-recovery.md) -what to do when things go wrong
