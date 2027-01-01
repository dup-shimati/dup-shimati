# CLI Reference

Complete command reference for the `tablet` command-line interface.

---

## Synopsis

```
tablet <command> [arguments...]
```

The `tablet` CLI provides non-interactive access to all core Tablet operations.
Each command maps to one of the 50 Named Operations (Names of Marduk).

## Configuration

The CLI loads `tablet.toml` from the current directory. Override with:

```bash
tablet --config /path/to/tablet.toml <command>
```

If no config file is found, sensible defaults are used (in-memory mode, no
persistence).

## Persistence

Set `TABLET_PASSPHRASE` to keep changes between runs. The first run creates the holder key at `holder.key_file` and later runs need the same passphrase. Changes go to the encrypted WAL in `storage.wal_dir`. Without the variable the CLI runs in memory.

If a crash leaves an incomplete record, the next run copies the segment to a `.torn` file and then cuts the record.

---

## Commands

### key-gen

Generate a new holder Ed25519 keypair.

**Syntax:** `tablet key-gen`

**Operation:** Holder key generation (via Nammu FFI)

**Description:** Creates a new Ed25519 signing keypair. The private key is
encrypted with Argon2id-derived key from a passphrase you provide, then saved
to the path specified in `config.holder.key_file`.

**Example:**

```bash
$ tablet key-gen
Key generation requires Rust FFI (nammu::holder::key_generate).
Key file path: ./data/holder.key
Use the Rust CLI or call the FFI function directly.
```

**Notes:** Full key generation requires the Rust CGo bridge to be linked. In
standalone CLI mode, this command shows the configured key file path.

---

### key-show

Show the holder's public key fingerprint.

**Operation:** N/A (utility command)

```
tablet key-show
```

**Example output:**

```
Key file path: ./data/holder.key
```

**Notes:** Displays the configured key file path. Full key display requires
the Rust CGo bridge.

---

### claim

Claim the Tablet as holder.

**Syntax:** `tablet claim`

**Operation:** HEGAL (op 26) -Claim the Tablet

**Description:** Issues a HEGAL decree, binding the current keypair as the
Tablet's holder. This is a nam-tar (irreversible) operation. Only one holder
can be active at a time.

**Example:**

```bash
$ tablet claim
[OK] HEGAL (Claim)
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `tablet already claimed` | Another holder key is bound | Use `tablet info` to see current holder |
| `key file not found` | No keypair at configured path | Run `tablet key-gen` first |

---

### set

Set a single ME value.

**Syntax:** `tablet set <me_id> <value>`

**Operation:** ASARU (op 6) -Set single ME value

**Description:** Sets the specified ME to the given value. The value is
validated against the ME's domain (type and range). All dependent computed
ME are automatically re-evaluated.

**Arguments:**

| Arg | Type | Description |
|-----|------|-------------|
| `me_id` | string | The ME identifier (e.g., `spatial_dimensions`) |
| `value` | auto-detected | Integer, float, boolean (`true`/`false`), or enum string |

**Example:**

```bash
$ tablet set spatial_dimensions 5
[OK] ASARU (Set)

$ tablet set gravity_coupling 5.9e-39
[OK] ASARU (Set)

$ tablet set compact_topology calabi_yau_3
[OK] ASARU (Set)
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `unknown ME: xyz` | ME ID not in registry | Check spelling; use `tablet info` for ME count |
| `ME xyz is computed (read-only)` | Attempted to set a computed ME | Computed ME derive from dependencies; set the upstream ME instead |
| `ME xyz: value 30 outside range [1, 26]` | Value out of declared bounds | Check the ME definition for valid range |
| `ME xyz: expected integer, got float` | Type mismatch | Use the correct type (e.g., `3` not `3.0` for integers) |

---

### get

Read a ME value.

**Syntax:** `tablet get <me_id>`

**Operation:** NAMRU (op 10) -Query ME value

**Description:** Retrieves the current value of the specified ME from the
active configuration.

**Example:**

```bash
$ tablet get spatial_dimensions
[OK] NAMRU (Get)
  spatial_dimensions = 3

$ tablet get force_law_exponent
[OK] NAMRU (Get)
  force_law_exponent = 2
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `unknown ME: xyz` | ME not registered | Check spelling |

---

### destiny

Compute the destiny of the current configuration.

**Syntax:** `tablet destiny`

**Operation:** ZAHRIM (op 21) -Compute destiny

**Description:** Evaluates all computed ME, runs the seven Annuna judges,
and computes the overall viability of the current universe configuration.
The result shows whether the configuration supports stable orbits, atomic
binding, molecular chemistry, and biological viability.

**Example:**

```bash
$ tablet destiny
[OK] ZAHRIM (Destiny)
  Orbital stability:  true
  Atomic binding:     true
  Molecular chem:     true
  Thermo cost:        1.000
  Force law exponent: 2.0
  Bio viability:      1.000
  All Annuna passed:  true
  Overall viability:  1.000
```

**Output fields:**

| Field | Type | Description |
|-------|------|-------------|
| Orbital stability | bool | Bertrand's theorem: stable closed orbits possible |
| Atomic binding | bool | Ehrenfest criterion: bound electron states exist |
| Molecular chem | bool | Stable molecules can form |
| Thermo cost | float | Energy cost relative to 3+7 baseline (1.0 = normal) |
| Force law exponent | float | Gravitational force falls as r^(-n) |
| Bio viability | float | Composite biological viability [0.0 - 1.0] |
| All Annuna passed | bool | All seven judges approve this configuration |
| Overall viability | float | Combined viability score [0.0 - 1.0] |

---

### status

Display system health.

**Syntax:** `tablet status`

**Operation:** ADDU (op 44) -System health check

**Description:** Computes the current me-lam equilibrium index and reports
the system's overall health status.

**Example:**

```bash
$ tablet status
[OK] ADDU (Status)
  me-lam:    0.550 (HEALTHY)
  action:    none
  decrees:   42
  persisted: true
  dead:      false
```

**Output fields:**

| Field | Description |
|-------|-------------|
| me-lam | Equilibrium index [0.0 - 1.0]. Target: [0.4, 0.7] |
| status | DEAD / CRISIS / STRESSED / HEALTHY / OVERHEATED / PEAK |
| action | Restoring action (none if healthy) |
| decrees | Total decree count in the WAL |
| persisted | Whether WAL persistence is active |
| dead | Whether the system is in an unrecoverable state |

**me-lam status values:**

| Status | Range | Meaning |
|--------|-------|---------|
| DEAD | = 0 | Unrecoverable; one or more components at zero |
| CRISIS | < 0.3 | System is in disorder; automatic restoring forces activate |
| STRESSED | [0.3, 0.4) | Below target but recovering |
| HEALTHY | [0.4, 0.7] | Target equilibrium range |
| OVERHEATED | (0.7, 0.8] | Transient high performance; cooling forces activate |
| PEAK | > 0.8 | Unsustainable; aggressive cooling applied |

---

### snapshot

Create a state snapshot.

**Syntax:** `tablet snapshot`

**Operation:** MUMMU (op 31) -Create snapshot

**Description:** Captures a snapshot of the current state. Snapshots serve
as rollback points. They are stored in the Crystal directory configured in
`storage.crystal_dir`.

**Example:**

```bash
$ tablet snapshot
[OK] MUMMU (Snapshot)
```

---

### rollback

Roll back to the most recent snapshot.

**Syntax:** `tablet rollback`

**Operation:** GISHNUMUNAB (op 32) -Rollback to snapshot

**Description:** Reverts the active configuration to the most recent snapshot.
Rollback cannot cross a nam-tar (irreversible decree) boundary or a Crystal
boundary.

**Example:**

```bash
$ tablet rollback
[OK] GISHNUMUNAB (Rollback)
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `no snapshots available` | No MUMMU snapshot exists | Create a snapshot first |
| `rollback blocked by nam-tar` | An irreversible decree exists after the snapshot | Cannot roll back past irreversible operations |

---

### verify

Verify the integrity of the decree hash chain.

**Syntax:** `tablet verify`

**Operation:** LUGALABDUBUR (op 33) -Chain integrity audit

**Description:** Walks the entire decree chain and verifies:
- INV-1: Each decree's parent_hash matches the hash of the previous decree
- INV-2: Sequence numbers are monotonically increasing
- INV-3: All signatures are valid
- INV-7: Crystal consistency (if Crystals exist)

**Example:**

```bash
$ tablet verify
[OK] LUGALABDUBUR (Verify)
```

---

### export

Export a range of decrees.

**Syntax:** `tablet export`

**Operation:** PAGALGUENNA (op 34) -Export decree range

**Description:** Exports decrees for external audit or backup. Output format
is JSON.

**Example:**

```bash
$ tablet export
[OK] PAGALGUENNA (Export)
```

---

### gate

Set the current gate level.

**Syntax:** `tablet gate <1-7>`

**Operation:** TUTU (op 13) -Jump to gate level

**Description:** Jumps directly to the specified gate level (1-7). Each
gate strips one layer of information. See the
[TUI Manual](tui-manual.md) for details on what each gate reveals.

**Example:**

```bash
$ tablet gate 3
[OK] TUTU (Gate)
  Gate 3: Gate 3: Double Strand (Twin Beads)
  Visible: 12 ME, Stripped: 4
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `invalid gate level: 0` | Level outside 1-7 | Use a level between 1 and 7 |
| `gate position locked (ZIKU)` | Gate traversal is locked | Unlock first (not available in CLI) |

---

### gates

View all gate levels simultaneously.

**Syntax:** `tablet gates`

**Operation:** ZIUKKINNA (op 14) -View all gate levels

**Description:** Shows a summary of all seven gates with the count of
visible and stripped ME at each level.

**Example:**

```bash
$ tablet gates
[OK] ZIUKKINNA (All Gates)
  Gate 1: Gate 1: Shugurra (Crown of the Steppe) (16 visible, 0 stripped)
  Gate 2: Gate 2: Lapis Beads (Small Stones) (16 visible, 0 stripped)
  Gate 3: Gate 3: Double Strand (Twin Beads) (12 visible, 4 stripped)
  Gate 4: Gate 4: Breastplate (Come, Man, Come!) (10 visible, 6 stripped)
  Gate 5: Gate 5: Gold Ring (9 visible, 7 stripped)
  Gate 6: Gate 6: Lapis Measuring Rod and Line (7 visible, 9 stripped)
  Gate 7: Gate 7: Royal Robe (Pala Garment) (5 visible, 11 stripped)
```

---

### info

Display system information.

**Syntax:** `tablet info`

**Operation:** GIBIL (op 43) -system info + crypto algorithm query

**Description:** Shows the Tablet's name, specification version, ME count,
storage paths, batch mode, and active cryptographic algorithms.

**Example:**

```bash
$ tablet info
Tablet:     My Tablet of Destinies
Spec:       1.0
ME count:   16
WAL dir:    ./data/wal
Batch mode: default
Crypto:     blake3/ed25519/xchacha20-poly1305/argon2id
  GIBIL: crypto algorithms: blake3, ed25519, xchacha20-poly1305, argon2id
```

---

### compare

Compare the current destiny with a hypothetical configuration.

**Syntax:** `tablet compare <me_id=value> [me_id=value ...]`

**Operation:** ENBILULU (op 23) -Compare two destinies

**Description:** Computes destiny for the current configuration with the
specified overrides applied, allowing you to compare "what if" scenarios
without permanently changing any values.

**Example:**

```bash
$ tablet compare spatial_dimensions=5
[OK] ENBILULU (Compare)

$ tablet compare spatial_dimensions=4 compact_dimensions=6
[OK] ENBILULU (Compare)
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `invalid override: foo` | Missing `=` separator | Use `me_id=value` format |

---

### sensitivity

Run sensitivity analysis on one or all ME.

**Syntax:** `tablet sensitivity [me_id]`

**Operations:**
- With `me_id`: EPADUN (op 24) -single ME sensitivity analysis
- Without: ENBILULU-EPADUN (op 46) -batch sensitivity across all ME

**Description:** Varies the specified ME (or all ME) across its range and
reports how the destiny changes. Useful for identifying which parameters
have the strongest influence on viability.

**Example:**

```bash
$ tablet sensitivity spatial_dimensions
[OK] EPADUN (Sensitivity)

$ tablet sensitivity
[OK] ENBILULU-EPADUN (Batch Sensitivity)
```

---

### pause

Pause generative operations.

**Syntax:** `tablet pause`

**Operation:** KINMA (op 41) -System pause

**Description:** Halts Tiamat exploration and automatic restoring forces.
The Tablet remains responsive to manual operations but does not generate
new candidates or adjust temperature.

**Example:**

```bash
$ tablet pause
[OK] KINMA (Pause)
```

---

### resume

Resume generative operations.

**Syntax:** `tablet resume`

**Operation:** ESISKUR (op 42) -System resume

**Description:** Resumes Tiamat exploration and automatic restoring forces
after a pause.

**Example:**

```bash
$ tablet resume
[OK] ESISKUR (Resume)
```

---

### hash

Compute a full system state hash.

**Syntax:** `tablet hash`

**Operation:** MESHARU (op 50) -Full system state hash

**Description:** Computes a BLAKE3 hash over the entire system state: all
ME values, decree chain head, configuration, and metadata. Useful for
verifying that two Tablets are in identical states.

**Example:**

```bash
$ tablet hash
[OK] MESHARU (Hash)
```

---

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Error (unknown command, validation failure, or system error) |

## Error Message Reference

### Validation Errors

| Error | Meaning |
|-------|---------|
| `unknown ME: <id>` | The ME identifier is not registered in the physics domain |
| `ME <id> is computed (read-only)` | Cannot set a computed ME; set its dependencies instead |
| `ME <id>: value <v> outside range [min, max]` | Value violates the ME's declared bounds |
| `ME <id>: expected <type>, got <type>` | Type mismatch (e.g., float given for integer ME) |
| `ME <id>: invalid enum value "<v>"` | Enum value not in the ME's declared set |

### Gate Errors

| Error | Meaning |
|-------|---------|
| `gate position locked (ZIKU)` | Gate traversal was locked; unlock before navigating |
| `already at deepest gate (7)` | Cannot descend below gate 7 |
| `already at surface gate (1)` | Cannot ascend above gate 1 |
| `gate level must be 1-7` | Invalid gate number supplied |

### System Errors

| Error | Meaning |
|-------|---------|
| `evaluation failed: dependency cycle detected` | ME dependency graph has a cycle |
| `no snapshots available` | No MUMMU snapshot exists for rollback |
| `rollback blocked by nam-tar` | Irreversible decree prevents rollback |
| `tablet already claimed` | HEGAL already issued by another holder |
| `system is paused` | Resume with `tablet resume` before using generative operations |
| `DEAD (no recovery)` | me-lam reached zero; system requires revival (op 47) |

## Named Operations Quick Reference

| # | Name | CLI Command | Category |
|---|------|-------------|----------|
| 1 | MARDUK | (internal) | Creation |
| 2 | MARUKKA | (internal) | Creation |
| 3 | MARUTUKKU | (internal) | Creation |
| 4 | LUGALDIMMERANKIA | (internal) | Creation |
| 5 | NARI | (internal) | Creation |
| 6 | ASARU | `set` | State |
| 7 | ASARUALIM | (internal) | State |
| 8 | ASARUALIMNUNNA | (internal) | State |
| 9 | NAMTILLAKU | (internal) | State |
| 10 | NAMRU | `get` | State |
| 11 | ASARE | TUI `[` | Traversal |
| 12 | NEBERU | TUI `]` | Traversal |
| 13 | TUTU | `gate` | Traversal |
| 14 | ZIUKKINNA | `gates` | Traversal |
| 15 | ZIKU | (internal) | Traversal |
| 16 | AGAKU | (internal) | Generative |
| 17 | SHAZU | (internal) | Generative |
| 18 | ZISI | (internal) | Generative |
| 19 | SUHRIM | (internal) | Generative |
| 20 | SUHGURIM | (internal) | Generative |
| 21 | ZAHRIM | `destiny` | Destiny |
| 22 | ZAHGURIM | (internal) | Destiny |
| 23 | ENBILULU | `compare` | Destiny |
| 24 | EPADUN | `sensitivity <me>` | Destiny |
| 25 | GUGAL | (internal) | Destiny |
| 26 | HEGAL | `claim` | Authority |
| 27 | SIRSIR | (internal) | Authority |
| 28 | GILMA | (internal) | Authority |
| 29 | AGILMA | (internal) | Authority |
| 30 | ZULUM | (internal) | Authority |
| 31 | MUMMU | `snapshot` | Integrity |
| 32 | GISHNUMUNAB | `rollback` | Integrity |
| 33 | LUGALABDUBUR | `verify` | Integrity |
| 34 | PAGALGUENNA | `export` | Integrity |
| 35 | LUGALDURMAH | (internal) | Integrity |
| 36 | ARANUNNA | (internal) | Defense |
| 37 | DUMUDUKU | (internal) | Defense |
| 38 | LUGALLANNA | (internal) | Defense |
| 39 | LUGALUGGA | (internal) | Defense |
| 40 | IRKINGU | (internal) | Defense |
| 41 | KINMA | `pause` | Meta |
| 42 | ESISKUR | `resume` | Meta |
| 43 | GIBIL | `info` | Meta |
| 44 | ADDU | `status` | Meta |
| 45 | ASHARU | (internal) | Meta |
| 46 | ENBILULU-EPADUN | `sensitivity` | Transcendence |
| 47 | REVIVAL | (internal) | Transcendence |
| 48 | SIRSIR-ME | (internal) | Transcendence |
| 49 | GIL | (internal) | Transcendence |
| 50 | MESHARU | `hash` | Transcendence |
