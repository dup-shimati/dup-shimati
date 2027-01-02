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

Every other setting is accepted and has no effect yet. Unknown keys are ignored
without a warning. The sections below list the settings with their defaults.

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
| `name` | string | `"Tablet of Destinies"` | Human-readable name for this Tablet instance. Shown in `tablet info` and the `me-engine` startup log. |
| `spec_major` | integer | `1` | Specification major version. |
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
| `archive_dir` | string | `"./data/archive"` | Not read. Archiving is not built. |
| `crystal_dir` | string | `"./data/crystals"` | Not read. Crystal snapshots are not written. |
| `segment_max_bytes` | integer | `67108864` (64 MB) | Not read. The log starts a new segment at 64 MB. |
| `max_payload_bytes` | integer | `16777216` (16 MB) | Not read. Reading the log rejects payloads over 16 MB. |

### Recommendations

Keep `wal_dir` on local storage. Avoid NFS and other network mounts, which may
not honor fsync.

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
| `mode` | string | `"default"` | One of: `default`, `paranoid`, `throughput`. Shown by `tablet info`. |
| `max_batch_size` | integer | `0` | Not read. |
| `max_batch_timeout_ms` | integer | `0` | Not read. |

Batching is not in use. The log syncs every decree to disk before it reports
success, whatever the mode. `me-engine` warns about an unknown mode.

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
| `absence_threshold_days` | integer | `90` | Not read. The engine has no dormancy behavior. |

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
| `argon2_memory_kb` | integer | `131072` (128 MB) | Argon2id memory parameter. Minimum: 65536 (64 MB). |
| `argon2_iterations` | integer | `3` | Argon2id time parameter. |
| `argon2_parallelism` | integer | `4` | Argon2id parallelism parameter. |

### Algorithm Details

| Algorithm | Crate | Purpose | Notes |
|-----------|-------|---------|-------|
| BLAKE3 | `blake3` | Decree hashing, chain integrity | Keyless |
| Ed25519 | `ed25519-dalek` | Decree signatures | Constant-time; zeroize on drop |
| XChaCha20-Poly1305 | `chacha20poly1305` (RustCrypto) | WAL encryption at rest | AEAD |
| Argon2id | `argon2` | Passphrase -> seal key | Memory-hard; GPU-resistant |

### KDF Tuning

| Setting | Memory | Time | Use Case |
|---------|--------|------|----------|
| Minimum accepted | 64 MB | 3 iter | Low-memory systems |
| Default | 128 MB | 3 iter | Standard hardware |
| High security | 256 MB | 4 iter | Dedicated server with 16+ GB RAM |
| Maximum | 1 GB | 5 iter | Air-gapped key generation |

Higher memory and iteration counts increase the time and cost of brute-force
attacks on the holder passphrase.

The algorithm names are only printed by `tablet info`. Changing them does not
change the algorithms. Algorithm migration is not built.

---

## [exploration] -Generative Engine

The engine does not read this section yet.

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
| `initial_temperature` | float | `0.55` | Starting exploration temperature [0.0, 1.0]. |
| `melam_target` | float | `0.55` | Target me-lam value. |
| `ucb1_constant` | float | `1.414` | UCB1 exploration constant. |
| `max_population` | integer | `1000` | Maximum Tiamat population size. |
| `max_batch_candidates` | integer | `100` | Maximum candidates per exploration round. |

---

## [observation] -Self-Monitoring (Igi-gal)

The engine does not read this section yet and runs no periodic checks.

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
| `heartbeat_interval_secs` | integer | `60` | Heartbeat interval (seconds). |
| `breath_interval_secs` | integer | `900` (15 min) | Metric collection interval (seconds). |
| `dream_interval_hours` | integer | `24` | Self-analysis interval (hours). |
| `storage_pressure_threshold` | float | `0.8` | Storage pressure trigger [0.0, 1.0]. |
| `cold_start_threshold_ms` | integer | `30000` (30 sec) | Index rebuild time trigger. |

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
| `level` | string | `"info"` | Minimum log level. One of: `error`, `warn`, `info`, `debug`. Any other value means `info`. |
| `format` | string | `"json"` | Log output format. `json` for structured logging, `pretty` for human-readable. |
| `file` | string | `""` (empty) | Log file path. Logs go to stderr and to this file. Empty = stderr only. |
| `redact_sensitive` | bool | `true` | Whether to redact sensitive log fields. Keep it `true` outside development. |

### Log Levels

| Level | What Is Logged |
|-------|---------------|
| `error` | Startup and gRPC server failures |
| `warn` | Failed `SetMe` requests, read-only API notice |
| `info` | Startup, ME count, health at start, gRPC address, shutdown |
| `debug` | ME evaluation order |

### Redaction

When `redact_sensitive = true`, the logger checks field names, not message text:

- `private_key`, `passphrase`, `password`, `secret`, `seed`, `seal_key`: the
  value becomes `[REDACTED-CRITICAL]`
- `hash`, `signature`: values over 8 characters keep the first and last 4
- `public_key`, `holder_key`: values over 8 characters keep the first 4

Setting `redact_sensitive = false` prints a configuration warning.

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

The TUI does not read the configuration file yet.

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
