# Error Handling and Recovery

Procedures for diagnosing and recovering from errors in the Dup Shimati system.

---

## Common Error Messages and Fixes

### ME Validation Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `unknown ME: <id>` | The ME identifier is not in the registry. | Check spelling. Use `tablet info` to verify ME count. Valid physics ME are listed in `emesh/stdlib/physics.me`. |
| `ME <id> is computed (read-only)` | Attempted to set a computed ME directly. | Computed ME derive from dependencies. Set the upstream input ME instead. For example, set `spatial_dimensions` rather than `force_law_exponent`. |
| `ME <id>: value <v> outside range [min, max]` | The value exceeds the declared bounds. | Check the ME definition for its valid range. For example, `spatial_dimensions` has range [1, 26]. |
| `ME <id>: expected integer, got float` | Type mismatch between the value and ME domain. | Use the correct type. Integers must not have decimal points (use `3`, not `3.0`). |
| `ME <id>: invalid enum value "<v>"` | The string is not one of the ME's declared enum values. | Check valid values. For `compact_topology`, valid values are: `calabi_yau_3`, `g2_holonomy`, `spin7`, `toroidal`, `orbifold`, `custom`. |

### Gate Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `gate position locked (ZIKU)` | Gate traversal has been locked with the ZIKU operation. | Unlock gate traversal before navigating. In the TUI, this is cleared on restart. |
| `already at deepest gate (7)` | Pressed `[` (descend) at Gate 7. | You are at the deepest level. Press `]` to ascend. |
| `already at surface gate (1)` | Pressed `]` (ascend) at Gate 1. | You are at the shallowest level. Press `[` to descend. |
| `gate level must be 1-7` | CLI `tablet gate` was given a number outside 1-7. | Use a value between 1 and 7 inclusive. |

### Evaluation Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `dependency cycle detected: resolved N of M ME` | The ME dependency graph contains a cycle. | Review your `.me` file. Two or more computed ME depend on each other. Break the cycle by removing one dependency. |
| `evaluation failed: <details>` | A computed ME's effect function returned an error. | Check the specific ME mentioned. Common causes: division by zero in effect blocks, missing dependency value. |

### System Errors

| Error | Cause | Resolution |
|-------|-------|------------|
| `DEAD (no recovery)` | me-lam has reached zero. One or more of the five components (E, D, N, C, I) is zero. | Use `tablet status` to identify which component is zero. Requires REVIVAL (op 47) to attempt system restart. See [Reviving a Dead System](#reviving-a-dead-system). |
| `system is paused` | KINMA (pause) was issued. | Run `tablet resume` to resume operations. |
| `tablet already claimed` | Another holder key has already claimed this Tablet. | A Tablet can only have one active holder. To transfer, the current holder must issue SIRSIR (transfer). |
| `no snapshots available` | Attempted rollback but no MUMMU snapshot exists. | Create a snapshot first with `tablet snapshot`. |
| `rollback blocked by nam-tar` | A nam-tar (irreversible) decree exists after the snapshot. | Irreversible decrees (HEGAL, Crystal creation, crypto migration) cannot be rolled back past. You must work with the current state. |

### Configuration Errors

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

- System fails to start with hash chain verification errors
- `tablet verify` reports chain integrity failure
- Unexpected decree count on restart

### Diagnosis

Run the chain integrity audit:

```bash
tablet verify
```

If this reports a failure, the output indicates where the chain broke:

```
[FAIL] LUGALABDUBUR (Verify): chain integrity violation at sequence 1042:
  expected parent_hash a3f8..9b01, found 0000..0000
```

### Recovery Procedure

#### Case 1: Incomplete Batch (Most Common)

The most common cause of apparent corruption is an incomplete write batch
due to power failure or crash. The system is designed to handle this:

1. On startup, the WAL recovery process automatically:
   - Scans from the beginning of the current segment
   - Verifies each decree's CRC32 and hash chain
   - Discards any incomplete entries at the end
   - Rebuilds the in-memory index

2. The discarded entries were the last uncommitted batch (up to
   `max_batch_size` decrees or `max_batch_timeout_ms` of work). This is
   expected behavior with `default` or `throughput` batch modes.

3. No user action required. The system recovers automatically.

**Prevention**: Use `batch.mode = "paranoid"` to sync every decree. This
eliminates incomplete batches but reduces write throughput.

#### Case 2: Segment File Corruption (Rare)

If a WAL segment file is corrupted (bad sectors, filesystem error):

1. Identify the corrupted segment:
   ```bash
   ls -la data/wal/
   # Segments are named sequentially: segment_000001, segment_000002, ...
   ```

2. If the corruption is in the most recent segment:
   - The recovery process truncates at the last valid decree
   - Data after the corruption point is lost
   - The system can continue appending new decrees

3. If the corruption is in an older segment:
   - The system cannot verify the chain past that point
   - **If a Crystal exists after the corrupted segment**: The Crystal
     contains a validated summary. Start from the Crystal.
   - **If no Crystal exists**: Manual intervention is required. The
     corrupted segment must be repaired or the system must be rebuilt
     from the most recent good snapshot.

4. Rebuild from a snapshot:
   ```bash
   tablet rollback
   # This reverts to the most recent MUMMU snapshot
   ```

#### Case 3: Index Corruption

The in-memory index is rebuilt from the WAL on every startup. If the
index file on disk is corrupted:

1. Delete the index file (the system rebuilds it automatically):
   ```bash
   rm data/wal/index.bin
   # Restart the system
   ```

2. Cold start time increases proportionally to decree count (the entire
   WAL must be scanned to rebuild the index).

3. If cold start is too slow, this is a signal that a Crystal
   (metabolic cycle) is needed.

---

## Crash Recovery Procedure

### After an Unexpected Crash

The system is designed for crash safety. After a crash:

1. **Restart the system normally.** The WAL recovery process runs
   automatically on startup.

2. **Check the decree count:**
   ```bash
   tablet status
   ```
   Compare the decree count with your expectation. If decrees are missing,
   they were in the last uncommitted batch.

3. **Verify chain integrity:**
   ```bash
   tablet verify
   ```
   This should pass. If it does not, see
   [WAL Corruption Recovery](#wal-corruption-recovery).

4. **Check me-lam health:**
   ```bash
   tablet status
   ```
   If me-lam shows CRISIS or DEAD after a crash, the system's restoring
   forces will attempt to recover equilibrium. If me-lam is DEAD, see
   [Reviving a Dead System](#reviving-a-dead-system).

### What the Recovery Process Does

On startup, the WAL recovery module (`apsu::wal::recover`) performs:

1. **Segment scan**: Opens each WAL segment file in sequence order.

2. **CRC verification**: Each entry's CRC32 checksum is verified. Entries
   with invalid CRC are truncated (they were incomplete writes).

3. **Hash chain verification**: Each decree's `parent_hash` is compared
   (using constant-time comparison) against the BLAKE3 hash of the
   previous decree. Any break halts recovery at that point.

4. **Signature verification**: If holder key is available, each decree's
   Ed25519 signature is verified. Invalid signatures trigger the turtle
   trap.

5. **Decryption**: If the WAL is encrypted, each payload is decrypted
   with the seal key. Decryption failure (wrong key or corrupted
   ciphertext) is reported and the entry is skipped.

6. **Index rebuild**: The in-memory index is rebuilt from the verified
   decree chain.

7. **Batch state reset**: The batch write state is reset to accept new
   decrees.

---

## Snapshot and Rollback Workflow

### Creating Snapshots

Snapshots capture the complete system state at a point in time. Create
them before making significant changes:

```bash
# Before a major experiment
tablet snapshot

# Make changes
tablet set spatial_dimensions 11
tablet set compact_dimensions 15
tablet destiny

# Results not what you wanted? Roll back.
tablet rollback
```

### When to Create Snapshots

- Before changing multiple ME values simultaneously
- Before running batch sensitivity analysis
- Before any authority operation (HEGAL, SIRSIR)
- After reaching a configuration you want to preserve
- Before upgrading the system software

### Rollback Rules

Rollback is subject to these rules:

1. **Rollback restores the configuration** to the snapshot state. All ME
   values return to what they were when the snapshot was created.

2. **Decrees after the snapshot are not deleted.** The WAL is append-only.
   Rollback creates a new decree recording that a rollback occurred.

3. **Rollback cannot cross a nam-tar boundary.** Irreversible operations
   include:
   - HEGAL (claim the Tablet)
   - Crystal creation (nam-shub metabolic cycle)
   - Crypto migration
   - Fork operations

4. **Rollback cannot cross a Crystal boundary.** Once a Crystal is
   created, the pre-Crystal state is summarized and archived. You can
   only roll back within the post-Crystal decree chain.

### Snapshot Storage

Snapshots are stored in the directory configured as `storage.crystal_dir`
(default: `./data/crystals`). They are not encrypted separately from the
WAL (they reference WAL state, and the WAL is already encrypted).

---

## Reviving a Dead System

### When me-lam Reaches Zero

A me-lam value of zero means one or more of the five component signals
(E, D, N, C, I) has reached zero. The system enters DEAD status.

**Possible causes:**

| Component | At Zero Means | Likely Cause |
|-----------|--------------|--------------|
| E (Exploration efficiency) | No Tiamat candidates pass Annuna | Mutation bounds too wide; all candidates are invalid |
| D (Discovery rate) | No new viable configs found | Search space exhausted or stuck in local optimum |
| N (Novelty distribution) | Population is a monoculture | Selection pressure too high; diversity collapsed |
| C (Convergence signal) | No improvement in viability | Plateau reached; need to explore different region |
| I (Integrity signal) | Health checks failing | WAL corruption, index issues, or resource exhaustion |

### Revival Procedure

1. **Identify the dead component:**
   ```bash
   tablet status
   ```
   The output shows the me-lam value and the recommended action.

2. **For E = 0 (exploration efficiency collapsed):**
   - Reset the Tiamat population to inject fresh diversity
   - Reduce mutation bounds to generate more conservative candidates
   - Temporarily lower Annuna strictness

3. **For D = 0 (discovery stalled):**
   - Increase temperature to explore new regions
   - Consider expanding the ME range bounds
   - Load a different `.me` domain file

4. **For N = 0 (diversity collapsed):**
   - Reset the population with random seed configurations
   - Increase temperature aggressively
   - Reduce selection pressure

5. **For C = 0 (convergence plateau):**
   - This may not be a problem; it can indicate the search is complete
   - Try a different region of parameter space
   - Add new ME definitions to expand the search space

6. **For I = 0 (integrity failure):**
   - Run `tablet verify` to check chain integrity
   - Check disk space and filesystem health
   - Review system logs for error patterns
   - If the WAL is corrupted, follow the
     [WAL Corruption Recovery](#wal-corruption-recovery) procedure

### Attempting REVIVAL

The REVIVAL operation (op 47) is a last-resort attempt to bring a dead
system back to life:

```
REVIVAL attempts the following:
1. Reset exploration temperature to initial value
2. Reset Tiamat population with fresh random seeds
3. Clear all restoring force history
4. Reset me-lam computation to baseline values
5. Log a REVIVAL decree in the WAL
```

REVIVAL is a nam-tar (irreversible) operation. The system's exploration
history before the revival is preserved in the WAL but the exploration
engine restarts from scratch.

---

## Diagnostic Commands

### Quick Health Check

```bash
tablet status
```

Shows me-lam, decree count, persistence status, and whether the system
is dead.

### Chain Integrity

```bash
tablet verify
```

Walks the entire decree chain and verifies hashes, signatures, and
sequence numbers.

### System Information

```bash
tablet info
```

Shows Tablet name, specification version, ME count, storage paths,
batch mode, and active cryptographic algorithms.

### Full State Hash

```bash
tablet hash
```

Computes a BLAKE3 hash of the entire system state. Useful for verifying
that two systems are in identical states.

### All Gate Levels

```bash
tablet gates
```

Shows a summary of what is visible and hidden at each gate level. Useful
for verifying that gate stripping is working correctly.

---

## Invariant Violations

The system enforces seven invariants (INV-1 through INV-7). Violation of
any invariant is a critical error.

| Invariant | What It Checks | On Violation |
|-----------|---------------|--------------|
| INV-1 | Decree chain hash continuity | System halts. Manual investigation required. |
| INV-2 | Monotonic sequence numbers | System halts. Sequence gap indicates corruption. |
| INV-3 | Single-writer signature validity | Turtle trap activated. Unauthorized decree detected. |
| INV-4 | Nam-tar irreversibility | Rollback rejected. Cannot undo irreversible operations. |
| INV-5 | Annuna unanimity for viable classification | Configuration reclassified. Viable status revoked. |
| INV-6 | ME domain bounds | Configuration quarantined. Out-of-domain value detected. |
| INV-7 | Crystal consistency | Crystal rebuild triggered. Crystal does not match decree history. |

### When the System Halts (INV-1 or INV-2)

If the system halts due to a chain integrity or sequence violation:

1. **Do not attempt to modify WAL files manually.** This will make
   recovery harder.

2. **Check for hardware issues.** Disk errors are the most common cause
   of chain breaks.

3. **Locate the last valid Crystal.** Crystals are validated summaries
   that serve as recovery points.

4. **Rebuild from Crystal.** The system can restart from a Crystal,
   using it as the new genesis point. All pre-Crystal history is in the
   archive and remains readable.

5. **If no Crystal exists**, the system must be rebuilt from the most
   recent valid snapshot, losing all decrees after the snapshot.

---

## Preventive Measures

### Regular Snapshots

Create snapshots regularly, especially before:
- Configuration experiments
- Authority operations
- System upgrades

### Monitor me-lam

Keep me-lam in the healthy range [0.4, 0.7]. If it consistently trends
toward the boundaries, investigate the weakest component.

### Use Paranoid Mode for Critical Operations

Temporarily switch to `paranoid` batch mode for critical operations:

```toml
[batch]
mode = "paranoid"
```

This ensures every decree is immediately fsynced to disk.

### Verify After Upgrades

After upgrading the system software, run:

```bash
tablet verify
tablet status
```

Verify that the chain is intact and the system is healthy before
making new changes.

### Back Up WAL and Crystals

Regularly back up:
- The `wal_dir` directory (the complete decree chain)
- The `crystal_dir` directory (distilled history)
- The `holder.key` file (encrypted private key)

Without the holder key file and passphrase, encrypted WAL entries cannot
be read. Store backups of the key file separately and securely.
