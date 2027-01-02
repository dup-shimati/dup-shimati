# Dup Shimati - Tablet of Destinies

A multi-language generative cosmological state engine for exploring the parameter space of dimensional physics. Built on Sumerian cosmological architecture mapped to formal software engineering.

## What It Does

You hold a Tablet. You configure the parameters of a hypothetical universe - how many spatial dimensions, what coupling constants, what compactification topology. The Tablet computes the destiny of that universe: can atoms form? Can orbits be stable? Can life emerge?

The Seven Gates of Inanna's Descent set how many of the computed values you see. The Annuna - seven computational judges - evaluate every configuration. The Tablet shows a me-lam equilibrium score. It does not change yet, because no exploration runs.

With `TABLET_PASSPHRASE` set, the Tablet saves the values you change in an append-only, hash-chained, encrypted Write-Ahead Log. Without it, changes last only as long as the program. Decrees cannot be reversed. The Tablet is designed to run for centuries.

## Quick Start

```bash
make all            # Build Rust + Go + Kotlin
make test           # All tests across all languages
make bench          # Criterion benchmarks

# CLI, built by make all. The passphrase is what makes changes persist.
export TABLET_PASSPHRASE='choose-a-passphrase'
(cd me-engine && ./tablet destiny)
(cd me-engine && ./tablet set spatial_dimensions 5)
(cd me-engine && ./tablet status)

# Interactive TUI
(cd viewport/tui && go run ./cmd/tablet/)

# Kotlin destiny smoke test
(cd destiny && ./gradlew run)
```

### Prerequisites

- Rust >= 1.88 (stable)
- Go >= 1.26
- JDK >= 21 LTS (for Kotlin)

Build order matters: Rust must build before Go (CGo FFI).

## Architecture

```
Layer 0:  Nammu     [Rust]    Entropy, crypto (BLAKE3, Ed25519, XChaCha20, Argon2id)
Layer 1a: Apsu      [Rust]    WAL, decree chain, fsync on every decree
Layer 1b: Tiamat    [Rust]    Population-based exploration, mutation, fitness
Layer 1*: Mingling  [Rust]    UCB1 bandit, temperature control, promotion
Layer 2:  ME Engine [Go]      50 Named Operations (MEs), evaluation, gRPC
Layer 3:  Authority [Rust]    Holder bonding, proof-of-understanding, turtle trap
Layer 4:  Destiny   [Kotlin]  Physics processor (exact + scaling tiers)
Layer 5:  Viewports [Multi]   TUI (Go/Bubble Tea), CLI (Go), Compose (KMP)
```

Supporting crates: `igi-gal` (observation/me-lam), `nam-shub` (metabolic cycle/crystals), `bal` (succession).

The CLI, TUI and engine run Nammu, Apsu and the ME Engine. Tiamat, Mingling, Authority and the supporting crates are libraries that no program runs yet. The Kotlin processor runs on its own.

### Cross-Language Boundaries

- **Go <-> Rust**: CGo FFI via `nammu/src/ffi.rs` and `apsu/src/ffi.rs`
- **Go and Kotlin**: not connected. The programs compute destiny in Go.
- **Proto**: gRPC API defined in `proto/dup_shimati/v1/service.proto`

### Emesh DSL

Custom language for physics ME definitions. Grammar: `emesh/grammar/emesh.pest`. Compiler: `emesh/compiler/` (Rust, pest-based PEG parser; the Go engine runs the compiled bytecode).

## Security

The system implements the following cryptographic mechanisms. These have not been independently audited.

- Encryption at rest: XChaCha20-Poly1305 AEAD on WAL payloads
- Signatures: Ed25519 on every decree
- Key derivation: Argon2id KDF (128MB, 3 iterations)
- Constant-time comparison of chain hashes
- Zeroization of the private key and derived keys on drop
- The engine redacts log fields whose names look secret
- Data minimization: decrees hold the holder public key and ME values; there is no erasure mechanism

See [SECURITY.md](SECURITY.md) for cryptographic details and known limitations.

## Disclaimer

This software is provided "as-is" without warranty of any kind. By downloading, building, running, modifying, or deploying this software, you accept full responsibility for its use. The authors and copyright holders bear no liability for any damages, data loss, security incidents, or regulatory consequences arising from the use or misuse of this software.

This project is not a certified product. It has not undergone independent security audit, penetration testing, or formal verification. Nothing in this repository constitutes legal, security, compliance, or professional advice. Users are solely responsible for evaluating whether this software is appropriate for their use case and for ensuring compliance with all applicable laws and regulations in their jurisdiction.

The cryptographic implementations rely on third-party Rust crates and have not been independently verified. Do not use this software to protect sensitive data in production without your own security review.

## Directory Structure

```
rust-workspace/     Cargo workspace: nammu, apsu, tiamat, mingling, authority, igi-gal, nam-shub, bal
me-engine/          Go module: ME evaluation, gRPC server, bridge, stability, destiny, gala, edubba
destiny/            Kotlin/Gradle: physics destiny processor (Tier 1 exact + Tier 3 scaling)
emesh/              Custom DSL: PEG grammar + compiler (parser, AST, codegen)
viewport/           TUI (Go/Bubble Tea) + Compose (KMP)
proto/              gRPC protobuf definitions
config/             TOML configuration (tablet.toml)
docs/               Getting started, CLI and TUI references, tutorials
.github/            CI workflows, issue/PR templates
```

## Documentation

- [Getting Started](docs/getting-started.md) - First-time setup and walkthrough
- [CLI Reference](docs/cli-reference.md) - All tablet commands with examples
- [TUI Manual](docs/tui-manual.md) - Interactive terminal interface guide
- [Emesh Tutorial](docs/emesh-tutorial.md) - Writing .me domain files
- [Configuration Guide](docs/configuration-guide.md) - All TOML settings
- [Architecture](docs/architecture.md) - System design and data flow
- [Error Recovery](docs/error-recovery.md) - Troubleshooting and recovery
- [Changelog](CHANGELOG.md) - What each version does and does not do

## License

Multi-license. The root [LICENSE](LICENSE) holds the BSL terms for `rust-workspace/`. The directories under their own license carry a LICENSE file:

| Directory | License | Copyright | Converts to |
|---|---|---|---|
| `rust-workspace/` (core) | BSL 1.1 | SARA STAR QUANT LLC | MPL-2.0 on 2030-04-07 |
| `rust-workspace/nammu/` (crypto) | Apache-2.0 | SARA STAR QUANT LLC | |
| `me-engine/` | MIT | Petro Zverkov | |
| `destiny/` | MIT | Petro Zverkov | |
| `emesh/` | MIT | Petro Zverkov | |
| `viewport/` | MIT | Petro Zverkov | |
| `proto/` | MIT | Petro Zverkov | |
| everything else | MIT | Petro Zverkov | |

Non-commercial research and academic use of BSL-licensed components is permitted without restriction.
For commercial licensing inquiries, contact pzverkov@protonmail.com.

All contributions require a [DCO sign-off](DCO).
