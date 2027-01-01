# Configuration Guide

Complete reference for `tablet.toml` configuration.

---

## Overview

The Tablet reads its configuration from a TOML file. The repository ships an
example at `config/tablet.toml`.

- `me-engine` reads the file named by `--config`, or `tablet.toml` in the
  current directory.
- `tablet` reads `tablet.toml` in the current directory.
- Without a file, the built-in defaults apply.

```bash
cp config/tablet.toml tablet.toml
```

Relative paths resolve against the directory you run the command from.

## What the engine reads today

| Setting | Effect |
|---------|--------|
| `[tablet]` | Name and spec version in logs and `tablet info`. |
| `[storage] wal_dir` | Where the decree log lives. |
| `[holder] key_file` | Where the holder key lives. |
| `[logging]` | `me-engine` logging. |
| `[grpc]` | The local API. |
| `[crypto]` Argon2 costs | Cost of protecting a holder key, applied when the key is created. |
| `[batch] mode`, `[crypto]` algorithm names | Printed by `tablet info` only. |

A key file keeps the Argon2 costs it was created with, so changing them later
does not lock you out and does not re-protect an existing key. Memory must be
65536 to 4194304 KiB, iterations 3 to 64, parallelism 1 to 64. A key with
non-default costs needs this version or later to open.

Every other setting is accepted and has no effect yet. The sections below describe what the other settings are meant for.

---

## [tablet] -Identity

```toml
[tablet]
name = "My Tablet of Destinies"
spec_major = 1
spec_minor = 0
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `name` | string | `"My Tablet of Destinies"` | Human-readable name for this Tablet instance. Shown in `tablet info` and the TUI title bar. |
| `spec_major` | integer | `1` | Specification major version. Do not change unless performing a format migration. |
| `spec_minor` | integer | `0` | Specification minor version. |

---

## [storage] -Persistence

```toml
[storage]
wal_dir = "./data/wal"
archive_dir = "./data/archive"
crystal_dir = "./data/crystals"
segment_max_bytes = 67108864
max_payload_bytes = 16777216
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `wal_dir` | string | `"./data/wal"` | Directory for the append-only Write-Ahead Log (decree chain). |
| `archive_dir` | string | `"./data/archive"` | Directory for compressed pre-Crystal segments. Archived segments are moved here during metabolic cycles (nam-shub). |
| `crystal_dir` | string | `"./data/crystals"` | Directory for Crystal snapshots (distilled history). |
| `segment_max_bytes` | integer | `67108864` (64 MB) | Maximum size of a single WAL segment file before rotation. |
| `max_payload_bytes` | integer | `16777216` (16 MB) | Maximum decree payload size. Payloads exceeding this are rejected. |

### Storage Sizing

| Scale | WAL Size | Index RAM | Cold Start | Crystal Frequency |
|-------|----------|-----------|------------|-------------------|
| 10K decrees | ~4 MB | 380 KB | < 100 ms | Not needed |
| 100K decrees | ~40 MB | 3.8 MB | < 500 ms | Not needed |
| 1M decrees | ~400 MB | 38 MB | < 2 sec | Recommended |
| 10M decrees | ~4 GB | 380 MB | < 10 sec | Required |
| 100M decrees | ~40 GB | 3.8 GB | < 60 sec | Automatic |

### Recommendations

- **Research use**: Default settings are appropriate. Place `wal_dir` on an
  SSD for best performance.
- **Long-term archival**: Set `archive_dir` to a separate disk or network
  storage. Archives are compressed with zstd and rarely accessed.
- **Shared filesystem**: Avoid NFS or network mounts for `wal_dir` due to
  fsync semantics. Use local storage.

---

## [batch] -Write Batching

```toml
[batch]
mode = "default"
# max_batch_size = 10
# max_batch_timeout_ms = 10
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `mode` | string | `"default"` | Preset batch configuration. One of: `default`, `paranoid`, `throughput`. |
| `max_batch_size` | integer | (from mode) | Override: maximum decrees per batch before fsync. |
| `max_batch_timeout_ms` | integer | (from mode) | Override: maximum time (ms) before batch fsync. |

### Batch Modes

| Mode | Batch Size | Timeout | Fsync Frequency | Use Case |
|------|-----------|---------|-----------------|----------|
| `default` | 10 | 10 ms | Every 10 decrees or 10 ms | Balanced research use |
| `paranoid` | 1 | 0 ms | Every single decree | Critical data, maximum durability |
| `throughput` | 100 | 50 ms | Every 100 decrees or 50 ms | Heavy Tiamat exploration |

### Durability Trade-off

With `default` mode, the last batch (up to 10 decrees or 10 ms of work)
can be lost on power failure. The WAL recovery process discards incomplete
batches via CRC and hash chain verification. This is the same trade-off as
PostgreSQL's `synchronous_commit = off`.

Use `paranoid` mode when:
- Every decree is critical and cannot be lost
- You are performing authority operations (HEGAL, SIRSIR)
- You are creating Crystals or performing crypto migration

### Performance by Storage Device

| Device | Default Mode | Paranoid Mode | Throughput Mode |
|--------|-------------|---------------|-----------------|
| NVMe SSD | ~5 us/decree | ~150 us/decree | ~2 us/decree |
| SATA SSD | ~5 us/decree | ~400 us/decree | ~2 us/decree |
| HDD | ~5 us/decree | ~8 ms/decree | ~2 us/decree |

---

## [holder] -Holder Identity

```toml
[holder]
key_file = "./data/holder.key"
absence_threshold_days = 90
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `key_file` | string | `"./data/holder.key"` | Path to the holder's encrypted Ed25519 private key file. Generated with `tablet key-gen`. |
| `absence_threshold_days` | integer | `90` | Days without holder activity before the system enters dormancy stage 1 (Waiting). |

### Dormancy Stages

| Days Absent | Stage | System Behavior |
|-------------|-------|-----------------|
| 0 - 90 | Active | Normal operation |
| 90 - 365 | Waiting | Background exploration continues; no holder-initiated decrees |
| 365 - 3650 | Dormant | Exploration pauses; reduced maintenance frequency |
| 3650+ | Hibernation | All background processes pause except integrity checks |

---

## [crypto] -Cryptographic Algorithms

```toml
[crypto]
hash_algorithm = "blake3"
signature_algorithm = "ed25519"
aead_algorithm = "xchacha20-poly1305"
kdf_algorithm = "argon2id"
argon2_memory_kb = 131072
argon2_iterations = 3
argon2_parallelism = 4
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `hash_algorithm` | string | `"blake3"` | Hash function for decree chain and integrity. |
| `signature_algorithm` | string | `"ed25519"` | Digital signature algorithm for decree signing. |
| `aead_algorithm` | string | `"xchacha20-poly1305"` | Authenticated encryption for WAL payloads. |
| `kdf_algorithm` | string | `"argon2id"` | Key derivation function for holder passphrase. |
| `argon2_memory_kb` | integer | `131072` (128 MB) | Argon2id memory parameter. OWASP minimum: 65536 (64 MB). |
| `argon2_iterations` | integer | `3` | Argon2id time parameter. |
| `argon2_parallelism` | integer | `4` | Argon2id parallelism parameter. |

### Algorithm Details

| Algorithm | Crate | Purpose | Notes |
|-----------|-------|---------|-------|
| BLAKE3 | `blake3` (audited) | Decree hashing, chain integrity | Keyless; ~1 us/KB |
| Ed25519 | `ed25519-dalek` (audited, IETF) | Decree signatures | Constant-time; zeroize on drop |
| XChaCha20-Poly1305 | `chacha20poly1305` (RustCrypto) | WAL encryption at rest | AEAD; ~5 us/KB |
| Argon2id | `argon2` (OWASP recommended) | Passphrase -> seal key | Memory-hard; GPU-resistant |

### KDF Tuning

| Setting | Memory | Time | Use Case |
|---------|--------|------|----------|
| OWASP minimum | 64 MB | 3 iter | Low-memory systems |
| Default | 128 MB | 3 iter | Standard hardware |
| High security | 256 MB | 4 iter | Dedicated server with 16+ GB RAM |
| Maximum | 1 GB | 5 iter | Air-gapped key generation |

Higher memory and iteration counts increase the time and cost of brute-force
attacks on the holder passphrase. The default settings result in ~1 second
KDF time on modern hardware.

### Crypto Migration

Changing algorithm preferences triggers a crypto migration Crystal. The
system creates a bridge decree signed by both old and new algorithms,
allowing the hash chain to be verified across algorithm generations.

---

## [exploration] -Generative Engine

```toml
[exploration]
initial_temperature = 0.55
melam_target = 0.55
ucb1_constant = 1.414
max_population = 1000
max_batch_candidates = 100
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `initial_temperature` | float | `0.55` | Starting exploration temperature [0.0, 1.0]. 0.0 = pure Tiamat (hot, explorative); 1.0 = pure Apsu (cold, exploitative). |
| `melam_target` | float | `0.55` | Target me-lam equilibrium value. The restoring force drives the system toward this value. |
| `ucb1_constant` | float | `1.414` | UCB1 exploration constant (sqrt(2) by default). Higher values favor exploration over exploitation. |
| `max_population` | integer | `1000` | Maximum Tiamat population size. Larger populations explore more broadly but use more memory. |
| `max_batch_candidates` | integer | `100` | Maximum candidates generated per exploration round. |

### Temperature Interpretation

| Temperature | Behavior |
|-------------|----------|
| 0.0 | Pure Tiamat (hot): maximum exploration, random configurations |
| 0.25 | High exploration: mostly explore new regions |
| 0.55 | Balanced (default): roughly equal exploration and exploitation |
| 0.75 | Conservative: mostly refine known-good configs |
| 1.0 | Pure Apsu (cold): maximum exploitation, only refine |

The temperature is adjusted automatically by the me-lam restoring force.
You set the initial value; the system converges toward `melam_target`.

### Recommended Settings

| Use Case | Temperature | Population | UCB1 |
|----------|-------------|------------|------|
| Focused research (known region) | 0.3 | 200 | 1.0 |
| General exploration | 0.55 | 1000 | 1.414 |
| Wide survey (new domain) | 0.75 | 2000 | 2.0 |
| Benchmark (deterministic) | 0.0 | 1 | 0.0 |

---

## [observation] -Self-Monitoring (Igi-gal)

```toml
[observation]
heartbeat_interval_secs = 60
breath_interval_secs = 900
dream_interval_hours = 24
storage_pressure_threshold = 0.8
cold_start_threshold_ms = 30000
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `heartbeat_interval_secs` | integer | `60` | Basic health check interval (seconds). Checks WAL writable, index responsive, me-lam bounds. |
| `breath_interval_secs` | integer | `900` (15 min) | Full metric collection interval. Computes me-lam index and applies restoring forces. |
| `dream_interval_hours` | integer | `24` | Deep self-analysis interval (hours). Runs trend analysis, maturity assessment, and generates self-observation report. |
| `storage_pressure_threshold` | float | `0.8` | Nam-shub (metabolic cycle) trigger. When storage pressure exceeds this value, Crystal distillation begins automatically. |
| `cold_start_threshold_ms` | integer | `30000` (30 sec) | Nam-shub trigger. If index rebuild takes longer than this, a metabolic cycle is triggered. |

### Tuning Observation Intervals

| Scenario | Heartbeat | Breath | Dream |
|----------|-----------|--------|-------|
| Active research session | 30 sec | 5 min | 1 hour |
| Background server | 60 sec | 15 min | 24 hours |
| Dormant system | 5 min | 1 hour | 7 days |
| Resource-constrained | 5 min | 30 min | 24 hours |

Shorter intervals provide faster response to problems but consume more
CPU. On resource-constrained systems, lengthen intervals to reduce overhead.

---

## [logging] -Log Configuration

```toml
[logging]
level = "info"
format = "json"
file = ""
redact_sensitive = true
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `level` | string | `"info"` | Minimum log level. One of: `error`, `warn`, `info`, `debug`, `trace`. |
| `format` | string | `"json"` | Log output format. `json` for structured logging, `pretty` for human-readable. |
| `file` | string | `""` (empty) | Log file path. Empty = stderr only. |
| `redact_sensitive` | bool | `true` | Whether to redact PII and sensitive data in log output. **Must be `true` in production.** |

### Log Levels

| Level | What Is Logged |
|-------|---------------|
| `error` | Unrecoverable errors, invariant violations, crash-level events |
| `warn` | Recoverable issues, constraint violations, me-lam outside bounds |
| `info` | Decree operations, gate traversals, health checks, snapshots |
| `debug` | Evaluation details, dependency resolution, batch sync events |
| `trace` | Raw byte-level operations, FFI calls, hash computations |

### PII Redaction

When `redact_sensitive = true`:
- Holder public keys are shown as fingerprints (first + last 4 bytes)
- Hash values are masked (first + last byte only)
- Signatures are replaced with `[REDACTED-SENSITIVE]`
- ME values are shown in aggregated form in log context
- Raw decree payloads are never logged

Setting `redact_sensitive = false` generates a configuration warning. This
setting should only be used during local development and debugging.

---

## [grpc] - local API

```toml
[grpc]
listen_addr = ""
# listen_addr = "unix:///Users/you/.dup-shimati/api.sock"
max_message_bytes = 4194304
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `listen_addr` | string | `""` (disabled) | `unix:///absolute/path` of the API socket. Any other form stops startup. |
| `max_message_bytes` | integer | `4194304` (4 MB) | Largest request the engine accepts. |

Only `me-engine --headless` serves the API. `SetMe`, `ReadState` and `HealthCheck` work. The other methods in `proto/dup_shimati/v1/service.proto` return `Unimplemented`.

### Who can connect

The socket's directory is the access control. The engine creates it with mode 0700 and refuses a directory that others can enter or that you do not own. Only your user and root can connect. There is no network access.

Start the engine with `TABLET_PASSPHRASE` to save changes. Every program running as your user can then write signed changes without the passphrase, as with `ssh-agent`. Without the variable the API is read-only and returns default values, because the saved ones stay encrypted.

---

## [tui] -Terminal User Interface

```toml
[tui]
theme = "default"
show_fidelity = true
default_gate = 0
```

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `theme` | string | `"default"` | Color theme. One of: `default`, `dark`, `light`, `accessible`. |
| `show_fidelity` | bool | `true` | Show fidelity tags (`[EXACT]`, `[SCALING]`) inline with computed ME values. |
| `default_gate` | integer | `0` | Gate level to start at. 0 = An.ki (full view), 1-7 = specific gate. |

---

## Complete Example Configuration

### Research Workstation

```toml
[tablet]
name = "Physics Lab Alpha"
spec_major = 1
spec_minor = 0

[storage]
wal_dir = "/data/dup-shimati/wal"
archive_dir = "/data/dup-shimati/archive"
crystal_dir = "/data/dup-shimati/crystals"
segment_max_bytes = 67108864
max_payload_bytes = 16777216

[batch]
mode = "default"

[holder]
key_file = "/data/dup-shimati/holder.key"
absence_threshold_days = 90

[crypto]
hash_algorithm = "blake3"
signature_algorithm = "ed25519"
aead_algorithm = "xchacha20-poly1305"
kdf_algorithm = "argon2id"
argon2_memory_kb = 131072
argon2_iterations = 3
argon2_parallelism = 4

[exploration]
initial_temperature = 0.55
melam_target = 0.55
ucb1_constant = 1.414
max_population = 1000
max_batch_candidates = 100

[observation]
heartbeat_interval_secs = 60
breath_interval_secs = 900
dream_interval_hours = 24
storage_pressure_threshold = 0.8
cold_start_threshold_ms = 30000

[logging]
level = "info"
format = "pretty"
file = ""
redact_sensitive = true

[grpc]
listen_addr = ""
max_message_bytes = 4194304

[tui]
theme = "default"
show_fidelity = true
default_gate = 0
```

### High-Throughput Exploration Server

```toml
[tablet]
name = "Exploration Server 1"

[storage]
wal_dir = "/nvme/dup-shimati/wal"
archive_dir = "/hdd/dup-shimati/archive"
crystal_dir = "/nvme/dup-shimati/crystals"

[batch]
mode = "throughput"

[exploration]
initial_temperature = 0.75
melam_target = 0.55
ucb1_constant = 2.0
max_population = 5000
max_batch_candidates = 500

[observation]
heartbeat_interval_secs = 30
breath_interval_secs = 300
dream_interval_hours = 6

[logging]
level = "warn"
format = "json"
file = "/var/log/dup-shimati/tablet.log"
redact_sensitive = true

[grpc]
listen_addr = "unix:///var/lib/dup-shimati/run/api.sock"
```

### Minimal Development Setup

```toml
[tablet]
name = "Dev Tablet"

[storage]
wal_dir = "./data/wal"

[batch]
mode = "default"

[logging]
level = "debug"
format = "pretty"
redact_sensitive = false

[tui]
theme = "dark"
show_fidelity = true
```
