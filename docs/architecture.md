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
              CGo FFI    |           |   CGo FFI
                    +----v---+  +----v---------+
                    | L1a:   |  | L1b:         |
                    | Apsu   |  | Tiamat       |
                    | (Rust) |  | (Rust)       |
                    | WAL    |  | Population   |
                    | Chain  |  | Mutation     |
                    | Snap-  |  | Fitness      |
                    | shots  |  |              |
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
                    |  Entropy (OsRng)         |
                    |  Constant-time ops       |
                    |  PII redaction           |
                    +--------------------------+
```

### Supporting Modules

```
igi-gal   (Rust)    Self-observation: heartbeat, breath, dream cycles
nam-shub  (Rust)    Metabolic cycle: Crystal distillation + archival
bal       (Rust)    Succession: dormancy, interregnum, key challenges
emesh     (Rust)    Custom DSL: PEG grammar, parser, bytecode compiler
```

## Data Flow

### Write Path (Setting a ME Value)

```
User input (CLI/TUI)
    |
    v
[Go] Dispatcher.Execute(ASARU, me_id, value)
    |
    v
[Go] Registry.Validate(me_id, value)        # Domain check
    |
    v
[Go] Configuration.Set(me_id, value)         # Update in-memory state
    |
    v
[Go] Evaluator.Evaluate(registry, config)    # Re-evaluate computed ME
    |                                         # (topological sort order)
    v
[Go] TabletServer.SetMe() --> Bridge.AbzuAppend()
    |
    v
[Rust/CGo] Apsu WAL                          # Serialize decree
    |                                         # Sign with Ed25519
    |                                         # Seal with XChaCha20
    |                                         # Chain hash (BLAKE3)
    v                                         # Batch + fsync
[Disk] WAL segment file
```

### Read Path (Computing Destiny)

```
User input: `tablet destiny`
    |
    v
[Go] Dispatcher.Execute(ZAHRIM)
    |
    v
[Go] Evaluator.Evaluate(registry, config)    # Resolve all computed ME
    |
    v
[Go] Destiny.Compute(config)                 # Evaluate Annuna judges
    |                                         # Compute viability scores
    |                                         # Compute physical constraints
    v
[Go/Kotlin] Destiny Result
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
[Go] Gate.Descend()                          # gatePos++ (1->2->...->7)
    |
    v
[Go] Gate.View(level)                        # Compute visible/stripped ME
    |                                         # Each gate strips specific items:
    |                                         #   Gate 1: sovereignty metadata
    |                                         #   Gate 2: communication labels
    |                                         #   Gate 3: dependency info
    |                                         #   Gate 4: constraint results
    |                                         #   Gate 5: signature data
    |                                         #   Gate 6: computed values
    |                                         #   Gate 7: all remaining metadata
    v
[Go] GateViewData { Level, Visible, Stripped }
    |
    v
[TUI] Render with stripped ME hidden
```

### Exploration Cycle (Tiamat/Mingling)

```
[Rust] Tiamat.Generate(population, temperature)
    |
    v
Candidate configurations (mutations of existing population)
    |
    v
[Rust] Mingling.UCB1Select(candidates)       # Balance explore/exploit
    |
    v
Selected candidates for evaluation
    |
    v
[Go/CGo] Evaluate each candidate             # Run through Annuna judges
    |
    v
[Rust] Mingling.Promote(viable_candidates)   # Promote to decree chain
    |
    v
[Rust] Apsu.Append(decree)                   # Persist as decree
    |
    v
[Rust] Igi-gal.UpdateMetrics()               # Update E, D, N, C, I
    |
    v
[Rust] ComputeMeLam()                        # Compute equilibrium index
    |
    v
[Rust] RestoringForce()                      # Adjust temperature
                                              # d(alpha)/dt = -k(M - M*)
```

## Cross-Language Boundaries

### Go to Rust: CGo FFI

The Go ME Engine communicates with Rust layers through CGo FFI. The
boundary is defined in two FFI modules:

| Rust Module | File | Functions Exposed |
|-------------|------|-------------------|
| Nammu FFI | `rust-workspace/nammu/src/ffi.rs` | `nammu_hash`, `nammu_sign`, `nammu_verify`, `nammu_seal`, `nammu_open`, `nammu_kdf` |
| Apsu FFI | `rust-workspace/apsu/src/ffi.rs` | `apsu_open`, `apsu_open_encrypted`, `apsu_append`, `apsu_read`, `apsu_close`, `apsu_snapshot`, `apsu_recover` |

The Go bridge package (`me-engine/internal/bridge/`) wraps the CGo calls
with Go-idiomatic error handling:

```go
// bridge.AbzuOpen wraps apsu_open FFI
func AbzuOpen(path string) (*AbzuHandle, error)

// bridge.AbzuAppend wraps apsu_append FFI
func (h *AbzuHandle) Append(payload []byte) (uint64, error)
```

### CGo FFI Safety

The FFI boundary follows strict safety rules:

1. **Null checks**: All pointer parameters are checked for null on the
   Rust side before dereferencing.
2. **Length validation**: Buffer lengths are validated before read/write.
3. **Error codes**: Rust functions return integer error codes; Go checks
   these and converts to `error` values.
4. **Memory ownership**: Rust allocates and frees its own memory; Go
   allocates and frees its own. No cross-language ownership transfer.
5. **Panic safety**: Rust FFI functions use `catch_unwind` to prevent
   panics from crossing the FFI boundary (undefined behavior in CGo).

### Go to Kotlin: Subprocess / gRPC

The Kotlin Destiny Processor runs as either:

- **Subprocess mode**: Go launches the Kotlin JAR, sends JSON config on
  stdin, reads JSON destiny result from stdout. Simple, no network.
- **gRPC mode**: Both sides implement the service defined in
  `proto/dup_shimati/v1/service.proto`. Used for distributed deployments.

## Security Model

### Encryption at Rest

All decree payloads in the WAL are encrypted with XChaCha20-Poly1305 AEAD
(Authenticated Encryption with Associated Data):

```
Plaintext payload
    |
    v
[Nammu] seal(key, nonce, plaintext, aad) -> ciphertext + tag
    |
    v
Store ciphertext in WAL segment
    |
    v
[Nammu] open(key, nonce, ciphertext, tag) -> plaintext   (on read)
```

The seal key is derived from the holder's passphrase via Argon2id KDF:

```
passphrase + salt -> Argon2id(128MB, 3 iter, 4 threads) -> 32-byte seal key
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
Ed25519.verify(holder_public_key, signable_bytes, signature)  (on read)
```

### Hash Chain Integrity

The decree chain uses BLAKE3 hashing to create an append-only integrity
chain:

```
Decree[0]: hash = BLAKE3(payload)    parent_hash = [0; 32]
Decree[1]: hash = BLAKE3(payload)    parent_hash = Decree[0].hash
Decree[2]: hash = BLAKE3(payload)    parent_hash = Decree[1].hash
...
```

**Invariant INV-1**: For all i > 0, `decree[i].parent_hash == hash(decree[i-1])`.
Any break in this chain indicates tampering or corruption.

All hash comparisons use constant-time operations (`nammu::security::ct_eq_32`)
to prevent timing side-channel attacks.

### Key Derivation Flow

```
User enters passphrase
    |
    v
[Nammu] Argon2id KDF
    |   Memory: 128 MB
    |   Iterations: 3
    |   Parallelism: 4
    |   Salt: random 16 bytes (stored with key file)
    v
32-byte master key
    |
    +-- Derive seal key (for WAL encryption)
    |
    +-- Derive signing key (Ed25519 private key)
    |
    v
Passphrase and master key zeroized in memory
```

### Turtle Trap (Honeypot)

The turtle trap (named after the myth of Enki's turtle) detects
unauthorized access:

```
Unauthorized decree attempt
    |
    v
[Authority] Turtle trap detects invalid signature
    |
    v
Fork the decree chain into a sandboxed branch
    |
    v
Allow the attacker to operate in the sandbox (decoy)
    |
    v
Log all attacker operations (forensic evidence)
    |
    v
[IRKINGU] Destroy the sandboxed fork when discovered
```

The attacker believes they have access to the real Tablet, but they are
operating in a sandboxed copy that cannot affect the real decree chain.

## Exploration/Exploitation Balance

The system maintains a balance between exploring new configurations (Tiamat)
and exploiting known-good configurations (Apsu) through the Mingling
boundary layer.

### The Three Substrates

| Substrate | Role | Analogy |
|-----------|------|---------|
| **Apsu** (freshwater) | Persistence, order, accumulated wisdom | Exploitation |
| **Tiamat** (saltwater) | Generation, mutation, diversity | Exploration |
| **Mingling** (where they meet) | Selection, promotion, temperature | The balance |

### UCB1 Bandit Algorithm

The Mingling layer uses the Upper Confidence Bound (UCB1) algorithm to
select which candidate configurations to evaluate:

```
UCB1(candidate) = exploitation_score + C * sqrt(ln(total_evals) / candidate_evals)

where:
  exploitation_score = average viability of similar past configs
  C = UCB1 constant (default: sqrt(2) = 1.414)
  total_evals = total evaluations so far
  candidate_evals = how many times similar configs were evaluated
```

Candidates with high exploitation scores AND high uncertainty (few
evaluations of similar configs) are selected first. This naturally
balances exploring new regions with exploiting promising ones.

### Temperature Control

The exploration temperature alpha controls the mutation intensity in Tiamat:

```
d(alpha)/dt = -k * (M(t) - M_target) + noise(t)

where:
  k = restoring constant (default: 0.1)
  M(t) = current me-lam index
  M_target = target me-lam (default: 0.55)
  noise(t) = small Gaussian perturbation
```

This is a Langevin equation: the me-lam index acts as a potential well,
and the temperature naturally relaxes toward the target equilibrium. When
the system is too hot (too much exploration), the me-lam drops, and the
restoring force cools the temperature. When too cold, the reverse.

### Me-lam Restoring Forces

| Condition | me-lam Range | Action |
|-----------|-------------|--------|
| CRISIS | < 0.3 | Increase temperature, widen mutation bounds |
| STRESSED | [0.3, 0.4) | Gentle temperature increase |
| HEALTHY | [0.4, 0.7] | No intervention |
| OVERHEATED | (0.7, 0.8] | Decrease temperature, raise Annuna strictness |
| PEAK | > 0.8 | Aggressive cooling, reduce throughput |
| Oscillation | amplitude > 0.3 | Lock temperature at mean, reduce throughput 50% |

## Module Dependency Graph

```
nammu (Layer 0)
  ^
  |
  +-- apsu (Layer 1a) -depends on nammu for hash/sign/seal
  |
  +-- tiamat (Layer 1b) -depends on nammu for entropy
  |
  +-- authority (Layer 3) -depends on nammu for signatures
  |
  +-- igi-gal -depends on nammu + apsu for metrics
  |
  +-- nam-shub -depends on nammu + apsu for Crystal creation
  |
  +-- bal -depends on nammu + authority for succession
  |
  +-- emesh/compiler -standalone (pest parser)

mingling (Layer 1*) -depends on tiamat + apsu

me-engine (Layer 2, Go)
  |
  +-- links to nammu (CGo FFI)
  +-- links to apsu (CGo FFI)
  +-- imports gate, me, operations, stability, config, destiny, etc.

destiny (Layer 4, Kotlin) -communicates via subprocess or gRPC

viewport (Layer 5, Go) -imports me-engine internals
```

## Directory Layout

```
dup-shimati/
  |-- rust-workspace/           Cargo workspace
  |   |-- nammu/                Layer 0: Crypto + entropy
  |   |-- apsu/                 Layer 1a: WAL + decree chain
  |   |-- tiamat/               Layer 1b: Population + mutation
  |   |-- mingling/             Layer 1*: UCB1 + temperature
  |   |-- authority/            Layer 3: Holder + turtle trap
  |   |-- igi-gal/              Self-observation
  |   |-- nam-shub/             Crystal distillation
  |   |-- bal/                  Succession + dormancy
  |   |-- tests/                Cross-crate integration tests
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
  |   |   |-- metrics/          Prometheus metrics
  |   |   |-- loader/           Emesh ME-IR loader
  |   |   |-- gala/             Natural language advisory
  |   |   |-- mummu/            ML surrogate pre-filter
  |   |   |-- edubba/           Replication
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
  |
  |-- proto/                    gRPC Protobuf definitions
  |-- config/                   Default TOML configuration
  |-- docs/                     Documentation + specs
```

## Compliance Architecture

The system is designed for compliance with:

| Standard | How |
|----------|-----|
| **GDPR** | Encryption at rest, PII redaction, data minimization. The decree chain is append-only and has no erasure mechanism. Each decree records the holder's public key, which is pseudonymous personal data. Do not put other personal data in decree payloads. |
| **NIST 800-53** | Crypto key management (SC-12), protection at rest (SC-28), audit records (AU-3) |
| **SOC 2** | Logical access control (CC6.1), system monitoring (CC7.2), change management (CC8.1) |
| **OWASP** | Never log credentials, sanitize user input in logs, structured audit events |
