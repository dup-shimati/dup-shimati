# Error Handling and Recovery

Procedures for diagnosing and recovering from errors in the Dup Shimati system.

---

## Common Error Messages and Fixes

### ME Validation Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `unknown ME: <id>` | The ME identifier is not in the registry. | Check spelling. Use `tablet info` to verify ME count. Valid physics ME are listed in `emesh/stdlib/physics.me`. |
| `ME <id> is computed (read-only)` or `cannot set computed ME: <id>` | Attempted to set a computed ME directly. | Computed ME derive from dependencies. Set the upstream input ME instead. For example, set `spatial_dimensions` rather than `force_law_exponent`. |
| `ME <id>: value <v> outside range [min, max]` | The value exceeds the declared bounds. | Check the ME definition for its valid range. For example, `spatial_dimensions` has range [1, 26]. |
| `ME <id>: expected integer, got <kind>` | Type mismatch between the value and ME domain. | Use the correct type. Integers must not have decimal points (use `3`, not `3.0`). |
| `ME <id>: invalid enum value "<v>"` | The string is not one of the ME's declared enum values. | Check valid values. For `compact_topology`, valid values are: `calabi_yau_3`, `g2_holonomy`, `spin7`, `toroidal`, `orbifold`, `custom`. |

### Gate Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `gate level must be 1-7` | CLI `tablet gate` was given a number outside 1-7. | Use a value between 1 and 7 inclusive. |

In the TUI, `[` does nothing at Gate 7 and `]` does nothing at Gate 1.

### Evaluation Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `dependency cycle detected: resolved N of M ME` | Computed ME depend on each other. | The rules are built into the binary from `emesh/stdlib/physics.me`. Break the cycle there and rebuild. |
| `evaluation failed: <details>` or `evaluation: <details>` | A computed ME rule returned an error. | Check the ME named in the message. One cause is division by zero in an effect block. |

### System Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `open tablet: failed to open WAL: wrong passphrase or missing holder key` | The holder key cannot be unlocked: wrong passphrase, missing or unreadable key file. | Check `TABLET_PASSPHRASE` and `[holder] key_file`. |
| `open tablet: failed to open WAL: apsu_open_holder failed: -1` | An I/O error, or another process has the log open. | Stop the other process, then check disk space and permissions. |
| `... apsu_open_holder failed: -7` | A record or segment file is damaged. | See [WAL Corruption Recovery](#wal-corruption-recovery). |
| `Tablet is read-only after a failed write; restart to recover` | A write to the log failed in a running process. | Fix the disk problem, then restart the process. |

### Configuration Errors

The `tablet` CLI stops on a TOML parse error. Only `me-engine` checks values. It prints `CONFIG WARNING: <message>` and continues.

| Error | Cause | Resolution |
|-------|-------|------------|
| `parse config tablet.toml: <details>` | TOML syntax error in configuration file. | Check the config file for syntax errors. Common issues: missing quotes on strings, unclosed brackets, invalid TOML syntax. |
| `exploration.initial_temperature must be in [0.0, 1.0]` | Temperature value out of bounds. | Set `initial_temperature` to a value between 0.0 and 1.0. |
| `crypto.argon2_memory_kb below OWASP minimum (65536 KB)` | Argon2 memory parameter too low. | Set `argon2_memory_kb` to at least 65536 (64 MB). Default is 131072 (128 MB). |
| `WARNING: logging.redact_sensitive=false` | PII redaction is disabled. | Set `redact_sensitive = true` in production. Only disable for local debugging. |
| `batch.mode '<name>' not recognized` | Invalid batch mode name. | Use one of: `default`, `paranoid`, `throughput`. |

---

## WAL Corruption Recovery

### Symptoms

- Commands stop with `open tablet: failed to open WAL`
- `tablet verify` reports cut records or an empty log
- The decree count is lower than the one you noted

### Diagnosis

Run the chain integrity audit:

```bash
TABLET_PASSPHRASE='...' tablet verify
```

A damaged log does not open:

```
FATAL: open tablet: failed to open WAL: apsu_open_holder failed: -7
```

The number is an error code. It does not say which record broke.

### Recovery Procedure

#### Case 1: Incomplete Last Record

A crash or power failure during a write can leave a half-written last record or
a run of zeros at the end of the log. Opening the log saves a copy of the segment
as `.torn`, then cuts that part. An all-zero new segment goes the same way.
`tablet verify` fails while a `.torn` file is in the log directory. Inspect the
file, then move it away.

Each change is synced to disk before the command reports success.

#### Case 2: Segment File Corruption (Rare)

If a WAL segment file is corrupted (bad sectors, filesystem error):

1. List the segments:
   ```bash
   ls -la data/wal/
   # Segments are named sequentially: segment_000000.wal, segment_000001.wal, ...
   ```

2. A damaged record makes the log refuse to open. Nothing is discarded. The
   only exception is a half-written or all-zero end of the log with no intact
   record behind it, which is cut after a copy is saved as `.torn`.

3. There is no repair tool. Restore the `data/wal` directory and the holder
   key from your own backup.

---

## Crash Recovery Procedure

### After an Unexpected Crash

After a crash:

1. **Restart the system normally.** The log is checked each time it opens.

2. **Check the decree count:**
   ```bash
   TABLET_PASSPHRASE='...' tablet status
   ```
   Compare the decree count with your expectation. A change that was still being
   written at the time of the crash can be missing.

3. **Verify chain integrity:**
   ```bash
   TABLET_PASSPHRASE='...' tablet verify
   ```
   This should pass. If it does not, see
   [WAL Corruption Recovery](#wal-corruption-recovery).

### What the Recovery Process Does

Opening a saved tablet does this (`rust-workspace/apsu/src/wal.rs`):

1. **Lock and unlock**: Locks the log directory and unlocks the holder key with
   the passphrase.

2. **Segment scan**: Reads each segment file in order. A gap in the numbering
   stops the open.

3. **Record checks**: Checks each record's CRC32, decrypts it, then checks its
   hash, parent hash, sequence number and Ed25519 signature.

4. **Failure**: Any failed check stops the open. The one exception is a
   half-written or all-zero end of the log (see Case 1).

5. **Replay**: Applies the saved ME values. An unknown or out-of-range value
   stops the open.

---

## Snapshots and Rollback

Neither is built yet: `tablet snapshot` and `tablet rollback` fail and change
nothing. Use the backup and restore steps below.

## Backup and Restore

A tablet is two things: the log directory (`[storage] wal_dir`, by default
`data/wal`) and the holder key (`[holder] key_file`, by default
`data/holder.key`). The passphrase is in neither, and nothing works without it.

Stop every Tablet process first. A copy taken during a write can end in a
half-written record.

Run these from the directory that holds `data/`. `make all` builds `tablet` into
`me-engine/`.

Back up. Use a new folder each time, because `cp` into an existing one nests
the log inside it:

```bash
mkdir ~/tablet-backup-1
cp -R data/wal ~/tablet-backup-1/wal
cp data/holder.key ~/tablet-backup-1/holder.key
TABLET_PASSPHRASE='...' tablet verify   # note the decree count
```

Restore. Keep the damaged files until the restored tablet checks out:

```bash
mv data data.old
mkdir data
cp -R ~/tablet-backup-1/wal data/wal
cp ~/tablet-backup-1/holder.key data/holder.key
TABLET_PASSPHRASE='...' tablet verify   # compare the decree count
```

- The log and the key belong together. The log does not open without its key,
  or with the key of another tablet.
- Everything written after the backup is gone.
- An older copy passes `verify` like a current one. The decree count is what
  tells them apart, so note it with each backup.
- Anyone with the key file and the passphrase can sign as you. Store the backup
  accordingly.

---

## Reviving a Dead System

Revival is not built. The REVIVAL operation (op 47) returns an error: death is
final. No `tablet` command runs it.

The me-lam inputs are fixed in the current build, so me-lam does not drop to
zero.

---

## Diagnostic Commands

Set `TABLET_PASSPHRASE` to read the saved tablet. Without it, commands run in
memory on default values.

### Quick Health Check

```bash
tablet status
```

Shows me-lam, decree count, persistence status and whether the system
is dead.

### Chain Integrity

```bash
tablet verify
```

Checks the hashes, order and signatures of all decrees. It cannot tell if
records were removed from the end.

### System Information

```bash
tablet info
```

Shows Tablet name, specification version, ME count, log directory,
batch mode and cryptographic algorithms.

### State Summary

```bash
tablet hash
```

Prints the size of the state text and the ME count. It does not print a hash yet.

### All Gate Levels

```bash
tablet gates
```

Shows how many ME are visible and stripped at each gate level.

---

## Invariant Violations

These checks protect the saved state.

| What is checked | On violation |
|-----------------|--------------|
| Parent hash and record hash | The log does not open. |
| Sequence numbers | The log does not open. |
| Holder signature on every decree | The log does not open. |
| ME type and range of saved values | The log does not open. |
| ME type and range of new values | The change is rejected. |

### When the Log Does Not Open

1. **Do not attempt to modify WAL files manually.** This will make
   recovery harder.

2. **Check for hardware issues**, such as disk errors.

3. **Restore from your backup** of `data/wal` and the holder key. There is no
   tool that repairs a log or rebuilds one from a Crystal yet.

---

## Preventive Measures

### Regular Backups

Back up `data/wal` and the holder key, with no Tablet process running,
especially before:
- Configuration experiments
- Authority operations
- System upgrades

### Batch Mode

`[batch] mode` has no effect yet. Every change is synced to disk.

### Verify After Upgrades

After upgrading the system software, run:

```bash
tablet verify
tablet status
```

Verify that the chain is intact and the system is healthy before
making new changes.

### Back Up the Log and Key

Follow [Backup and Restore](#backup-and-restore). There is no Crystal directory
to copy yet.
