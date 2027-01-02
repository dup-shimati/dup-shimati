# Architecture Overview

System architecture of the Dup Shimati generative cosmological state engine.

---

## Layer Diagram

```
                    +--------------------------+
                    |     Layer 5: An.ki       |
                    |    Viewports (Multi)     |
                    |  TUI (Go) | CLI (Go)    |
                    |  Compose (Kotlin, WIP)   |
                    +----------+---------------+
                               |
                    +----------v---------------+
                    |     Layer 4: Nam.tar      |
                    |  Destiny Processor (Kt)  |
                    |  Exact + Scaling tiers    |
                    +----------+---------------+
                               |
                    +----------v---------------+
                    |     Layer 3: Authority    |
                    |        (Rust)            |
                    |  Holder bonding          |
                    |  Proof-of-understanding  |
                    |  Turtle trap honeypot    |
                    +----------+---------------+
                               |
                    +----------v---------------+
                    |     Layer 2: ME Engine    |
                    |         (Go)             |
                    |  50 Named Operations     |
                    |  Registry + Evaluation   |
                    |  Gate protocol           |
                    |  me-lam computation      |
                    |  gRPC server             |
                    +----+-----------+---------+
                         |           |
              CGo FFI    |           |   not linked
                    +----v---+  +----v---------+
                    | L1a:   |  | L1b:         |
                    | Apsu   |  | Tiamat       |
                    | (Rust) |  | (Rust)       |
                    | WAL    |  | Population   |
                    | Chain  |  | Mutation     |
                    |        |  | Fitness      |
                    +----+---+  +----+---------+
                         |           |
                    +----v-----------v---------+
                    |    Layer 1*: Mingling     |
                    |        (Rust)            |
                    |  UCB1 bandit             |
                    |  Temperature control     |
                    |  Candidate promotion     |
                    +----------+---------------+
                               |
                    +----------v---------------+
                    |    Layer 0: Nammu         |
                    |        (Rust)            |
                    |  BLAKE3 hashing          |
                    |  Ed25519 signatures      |
                    |  XChaCha20 AEAD          |
                    |  Argon2id KDF            |
                    |  Entropy (OS RNG)        |
                    |  Constant-time ops       |
                    |  PII redaction           |
                    +--------------------------+
```

The diagram shows layers, not calls. The Go binaries link only Nammu and Apsu. Tiamat, Mingling, Authority, igi-gal, nam-shub and bal are Rust libraries that no binary calls. Go does not call the Kotlin processor.

### Supporting Modules

```
igi-gal   (Rust)    Self-observation: me-lam, maturity level, crypto age
nam-shub  (Rust)    Metabolic cycle: Crystal distillation + archival
bal       (Rust)    Succession: dormancy stages, claim challenges, ME lifecycle
emesh     (Rust)    Custom DSL: PEG grammar, parser, bytecode compiler
```

## Data Flow

### Write Path (Setting a ME Value)

```
User input: `tablet set <me_id> <value>` with TABLET_PASSPHRASE set
    |
    v
[Go] TabletServer.SetMe(me_id, value)
    |
    v
[Go] Definition.Validate(value)              # Domain check
    |
    v
[Go] Configuration.Set(me_id, value)         # Update in-memory state
    |
    v
[Go] me.Evaluate(registry, config)           # Re-evaluate computed ME
    |                                         # (topological sort order)
    v
[Go] bridge Commit()
    |
    v
[Rust/CGo] apsu_commit                       # Build decree
    |                                         # Sign with Ed25519
    |                                         # Serialize (MessagePack)
    |                                         # Seal with XChaCha20
    |                                         # CRC32 + chain hash (BLAKE3)
    v                                         # Write + fsync
[Disk] WAL segment file
```

Without TABLET_PASSPHRASE, `tablet set` runs ASARU in memory and saves nothing. The TUI never saves.

### Read Path (Computing Destiny)

```
User input: `tablet destiny`
    |
    v
[Go] Dispatcher.Execute(ZAHRIM)
    |
    v
[Go] destiny.ComputeInProcess(config)        # Evaluate Annuna judges
    |                                         # Compute viability scores
    |                                         # Compute physical constraints
    v
[Go] Destiny Result
    |
    v
[Go] Response with OrbitalStability, AtomicBinding,
     MolecularChem, ThermoCost, BioViability, etc.
```

### Gate Traversal Path

```
User input: `[` (descend gate)
    |
    v
[Go] Dispatcher.Execute(ASARE)
    |
    v
[Go] Dispatcher.execAsare()                  # gatePos++ (up to 7)
    |
    v
[Go] Dispatcher.gateView(level)              # Compute visible/stripped ME
    |                                         # Stripping is cumulative:
    |                                         #   Gates 1-3: no ME hidden
    |                                         #   Gate 4: computed ME in groups 5 and 6
    |                                         #   Gate 5: computed ME with more than
    |                                         #           3 dependencies
    |                                         #   Gate 6: all computed ME
    |                                         #   Gate 7: same ME as Gate 6
    v
[Go] GateViewData { Level, GateName, Visible, Stripped }
    |
    v
[TUI] Render with stripped ME hidden
```

### Exploration Cycle (Tiamat/Mingling)

The exploration cycle is not built. No code connects Tiamat, Mingling, the Go evaluator, the WAL and igi-gal into a loop. The Rust crates provide the parts: mutation and crossover operators (`tiamat`), `mingling_cycle` and `ucb1_score` (`mingling`), me-lam computation (`igi-gal`).

## Cross-Language Boundaries

### Go to Rust: CGo FFI

The Go ME Engine communicates with Rust layers through CGo FFI. The
boundary is defined in two FFI modules:

| Rust Module | File | Functions Exposed |
|-------------|------|-------------------|
| Nammu FFI | `rust-workspace/nammu/src/ffi.rs` | `nammu_entropy_fill`, `nammu_hash_blake3`, `nammu_hash_verify`, `nammu_keypair_generate`, `nammu_keypair_free`, `nammu_keypair_public_key`, `nammu_sign`, `nammu_verify`, `nammu_spec_major`, `nammu_spec_minor` |
| Apsu FFI | `rust-workspace/apsu/src/ffi.rs` | `apsu_open`, `apsu_open_encrypted`, `apsu_open_holder`, `apsu_open_holder_with`, `apsu_close`, `apsu_commit`, `apsu_append`, `apsu_read`, `apsu_replay_next`, `apsu_next_sequence`, `apsu_last_hash`, `apsu_decree_count`, `apsu_is_dead`, `apsu_key_fingerprint` |

The Go bridge package (`me-engine/internal/bridge/`) wraps the CGo calls
with Go-idiomatic error handling. The server uses these:

```go
// AbzuOpenHolder unlocks (or creates) the holder key and opens the WAL
func AbzuOpenHolder(walDir, keyFile string, passphrase []byte, kdf KdfParams) (*AbzuHandle, error)

// Commit signs payload with the holder key and appends it as a decree
func (h *AbzuHandle) Commit(payload []byte) error

// Replay returns the recovered payloads, oldest first
func (h *AbzuHandle) Replay() ([][]byte, error)
```

### CGo FFI Safety

The FFI boundary follows these rules:

1. **Null checks**: The Rust side checks pointer parameters for null before
   dereferencing.
2. **Length validation**: Rust checks the length of variable-size output
   buffers before writing. It trusts the caller for fixed sizes (keys,
   hashes, signatures).
3. **Error codes**: Rust functions that can fail return integer codes; Go
   checks these and converts to `error` values.
4. **Memory ownership**: Rust allocates and frees its own memory; Go
   allocates and frees its own. No cross-language ownership transfer.
5. **Panics**: The FFI functions do not use `catch_unwind`. Release builds
   set `panic = "abort"`, so a Rust panic ends the process.

### Go to Kotlin

Go and Kotlin are not connected. The CLI computes destiny with the Go code in `me-engine/internal/destiny/`. That package has a subprocess client that no binary calls. The Kotlin `main` ignores its input and prints the destiny of the standard 3+1 configuration. The Kotlin processor has no gRPC server.

The service in `proto/dup_shimati/v1/service.proto` is served by the Go engine in headless mode on a Unix socket. Only SetMe, ReadState and HealthCheck work.

## Security Model

### Encryption at Rest

The CLI and the engine encrypt every decree in the WAL with
XChaCha20-Poly1305 AEAD. The entry type, spec version, length, CRC32 and hash
stay in clear text:

```
Serialized decree
    |
    v
[Nammu] seal(key, plaintext) -> nonce + ciphertext + tag
    |
    v
Store the sealed bytes in a WAL segment
    |
    v
[Nammu] open(key, sealed) -> plaintext   (on read)
```

The seal key is derived from the holder's passphrase via Argon2id KDF:

```
passphrase + context string + salt -> Argon2id(128MB, 3 iter, 4 lanes) -> 32-byte seal key
```

### Digital Signatures

Every decree is signed with Ed25519:

```
Decree = { sequence, timestamp, parent_hash, payload, ... }
    |
    v
signable_bytes = canonical serialization of decree fields
    |
    v
signature = Ed25519.sign(holder_private_key, signable_bytes)
    |
    v
Decree + signature stored in WAL
    |
    v
Ed25519.verify(holder_public_key, signable_bytes, signature)  (when the Tablet opens)
```

### Hash Chain Integrity

The decree chain uses BLAKE3 hashing to create an append-only integrity
chain:

```
Decree[0]: hash = BLAKE3(signable_bytes + signature)    parent_hash = none
Decree[1]: hash = BLAKE3(signable_bytes + signature)    parent_hash = Decree[0].hash
Decree[2]: hash = BLAKE3(signable_bytes + signature)    parent_hash = Decree[1].hash
...
```

**Invariant INV-1**: For all i > 0, `decree[i].parent_hash == hash(decree[i-1])`.
Any break in this chain indicates tampering or corruption.

Recovery compares hashes with `nammu::security::ct_eq_32`, which runs in
constant time. The check on append uses a plain comparison.

### Key Derivation Flow

```
User enters passphrase
    |
    +-- [Nammu] Argon2id(passphrase, salt)
    |       Memory: 128 MB, Iterations: 3, Parallelism: 4 (defaults, configurable)
    |       Salt: random 32 bytes (stored in the key file)
    |       Result decrypts the Ed25519 private key in the key file
    |
    +-- [Nammu] Argon2id(passphrase + context string, salt)
            Result is the WAL seal key
```

The Ed25519 key is random, not derived from the passphrase.

### Turtle Trap (Honeypot)

The honeypot is not built. Nothing detects an intruder, forks the decree chain or runs a sandbox. `authority::TurtleTrap` and the Go operations ARANUNNA to IRKINGU only set flags and counters in memory.

Opening a persisted Tablet fails if a decree has another signer or a bad signature.

## Exploration/Exploitation Balance

The Mingling crate is designed to balance exploring new configurations
(Tiamat) against exploiting known-good configurations (Apsu). No binary calls
it yet.

### The Three Substrates

| Substrate | Role | Analogy |
|-----------|------|---------|
| **Apsu** (freshwater) | Persistence, order, accumulated wisdom | Exploitation |
| **Tiamat** (saltwater) | Generation, mutation, diversity | Exploration |
| **Mingling** (where they meet) | Selection, promotion, temperature | The balance |

### UCB1 Bandit Algorithm

The Mingling crate provides an Upper Confidence Bound (UCB1) score function.
`mingling_cycle` does not use it: it sorts candidates by viability.

```
ucb1_score = mean_reward + c * sqrt(ln(total_trials) / region_trials)

where:
  c = constant passed by the caller
  region_trials = 0 gives infinity
```

### Temperature Control

The temperature alpha is in [0, 1]: 1 is cold (exploit), 0 is hot (explore).
Mutation intensity is `1 - alpha`. Each mingling cycle updates it:

```
alpha += -k_level * (M - M_target) - k_trend * sign(dM) * sqrt(|dM|)

where:
  k_level = 0.1
  k_trend = 0.05
  M = current me-lam index
  dM = change in me-lam since the last update (no trend term on the first)
  M_target = 0.55
```

A low me-lam raises alpha and a high me-lam lowers it. There is no noise term.

### Me-lam Status and Actions

The status comes from the me-lam value. The action comes from the weakest of
the five components, except when the status is HEALTHY or DEAD.

| Status | me-lam Range |
|--------|--------------|
| DEAD | 0 |
| CRISIS | (0, 0.3) |
| STRESSED | [0.3, 0.4) |
| HEALTHY | [0.4, 0.7] |
| OVERHEATED | (0.7, 0.8] |
| PEAK | > 0.8 |

| Weakest Component | Action |
|-------------------|--------|
| E (exploration) | tighten mutations |
| D (discovery) | heat up |
| N (novelty) | inject diversity |
| C (convergence) | cool down |
| I (integrity) | halt and audit |

The Go server only reports the action. Nothing carries it out. The server
components stay at their initial values.

## Module Dependency Graph

```
nammu (Layer 0)
  ^
  |
  +-- apsu (Layer 1a) -depends on nammu for hash/sign/seal
  |
  +-- tiamat (Layer 1b) -depends on nammu + apsu
  |
  +-- authority (Layer 3) -depends on nammu + apsu
  |
  +-- igi-gal -depends on nammu + apsu + tiamat
  |
  +-- nam-shub -depends on nammu + apsu for Crystal creation
  |
  +-- bal -depends on nammu + apsu

emesh/compiler -standalone (pest parser)

mingling (Layer 1*) -depends on nammu + apsu + tiamat

me-engine (Layer 2, Go)
  |
  +-- links to nammu (CGo FFI)
  +-- links to apsu (CGo FFI)
  +-- imports gate, me, operations, stability, config, destiny, etc.

destiny (Layer 4, Kotlin) -standalone

viewport/tui (Layer 5, Go) -imports me-engine me, operations, physics
```

## Directory Layout

```
dup-shimati/
  |-- rust-workspace/           Cargo workspace
  |   |-- nammu/                Layer 0: Crypto + entropy
  |   |-- apsu/                 Layer 1a: WAL + decree chain (tests/ has cross-crate tests)
  |   |-- tiamat/               Layer 1b: Population + mutation
  |   |-- mingling/             Layer 1*: UCB1 + temperature
  |   |-- authority/            Layer 3: Holder + turtle trap
  |   |-- igi-gal/              Self-observation
  |   |-- nam-shub/             Crystal distillation
  |   |-- bal/                  Succession + dormancy
  |
  |-- me-engine/                Go module
  |   |-- cmd/
  |   |   |-- me-engine/        Interactive engine binary
  |   |   |-- tablet/           CLI binary
  |   |-- internal/
  |   |   |-- bridge/           CGo FFI wrappers
  |   |   |-- config/           TOML config loader
  |   |   |-- destiny/          Destiny computation
  |   |   |-- gate/             Seven Gates protocol
  |   |   |-- me/               ME definitions + evaluator
  |   |   |-- operations/       50 Named Operations dispatcher
  |   |   |-- server/           TabletServer API
  |   |   |-- stability/        me-lam computation
  |   |   |-- logging/          Structured logging
  |   |   |-- metrics/          Prometheus metrics (no binary serves them)
  |   |   |-- loader/           Emesh ME-IR loader
  |   |   |-- gala/             Text advisory (not used by any binary)
  |   |   |-- mummu/            ML surrogate pre-filter (not used by any binary)
  |   |   |-- edubba/           Replication (not used by any binary)
  |   |   |-- grpcservice/      gRPC service implementation
  |   |-- pkg/
  |       |-- domain/
  |           |-- physics/      Physics domain ME registry
  |
  |-- destiny/                  Kotlin/Gradle module
  |
  |-- emesh/                    Custom DSL
  |   |-- grammar/              PEG grammar (emesh.pest)
  |   |-- stdlib/               Standard library (physics.me)
  |   |-- compiler/             Rust compiler (AST + codegen)
  |
  |-- viewport/                 UI layer
  |   |-- tui/                  Go TUI (Bubble Tea)
  |   |-- compose/              Kotlin Compose desktop (WIP)
  |
  |-- proto/                    gRPC Protobuf definitions
  |-- config/                   Default TOML configuration
  |-- docs/                     Documentation + specs
```

## Compliance Architecture

The system is designed for compliance with:

| Standard | How |
|----------|-----|
| **GDPR** | Encryption at rest, log redaction, data minimization. The decree chain is append-only and has no erasure mechanism. Each decree records the holder's public key, which is pseudonymous personal data. Do not put other personal data in decree payloads. |
| **NIST 800-53** | Crypto key management (SC-12), protection at rest (SC-28), audit records (AU-3) |
| **SOC 2** | Logical access control (CC6.1), system monitoring (CC7.2), change management (CC8.1) |
| **OWASP** | Never log credentials. With `logging.redact_sensitive`, the engine redacts log fields by key name. |
