# CLI Reference

Complete command reference for the `tablet` command-line interface.

---

## Synopsis

```
tablet <command> [arguments...]
```

`make all` builds it as `me-engine/tablet`.

The `tablet` CLI is the non-interactive interface to the Tablet. Most commands
map to one of the 50 Named Operations (Names of Marduk).

## Configuration

The CLI reads `tablet.toml` from the current directory. There is no flag for
another path. Without the file the CLI uses built-in defaults. Persistence
depends only on `TABLET_PASSPHRASE`, not on the config file.

## Persistence

Set `TABLET_PASSPHRASE` to keep changes between runs. The first run creates the holder key at `holder.key_file` and later runs need the same passphrase. Changes go to the encrypted WAL in `storage.wal_dir`. Without the variable the CLI runs in memory.

If a crash leaves an incomplete record, the next run copies the segment to a `.torn` file and then cuts the record.

---

## Commands

### key-gen

Create the holder key.

```bash
$ TABLET_PASSPHRASE='...' tablet key-gen
holder:3fa9... ./data/holder.key
```

The Ed25519 private key is encrypted with a key that Argon2id derives from
`TABLET_PASSPHRASE` and saved to `[holder] key_file`. Keep the passphrase:
there is no way to recover the key without it. An existing key is never
replaced. Setting `TABLET_PASSPHRASE` on another command that opens the
Tablet creates the key too, if it is missing. `verify` does not.

---

### key-show

Print the fingerprint of the holder's public key. No passphrase is needed.

```bash
$ tablet key-show
holder:3fa9... ./data/holder.key
```

---

### claim

Claim the Tablet as holder.

**Syntax:** `tablet claim`

**Operation:** HEGAL (op 26) -Claim the Tablet

**Description:** Marks the Tablet as claimed for the length of this command.
It writes no decree and binds no key, so the claim is gone when the command
ends and a second `claim` succeeds too.

**Example:**

```bash
$ tablet claim
[OK] HEGAL (Claim)
  Tablet claimed (HEGAL). You are the holder.
```

---

### set

Set a single ME value.

**Syntax:** `tablet set <me_id> <value>`

**Operation:** ASARU (op 6) -Set single ME value

**Description:** Sets the specified ME to the given value. The value is
validated against the ME's domain (type and range). All computed ME are
re-evaluated. The value is saved only when `TABLET_PASSPHRASE` is set.

**Arguments:**

| Arg | Type | Description |
|-----|------|-------------|
| `me_id` | string | The ME identifier (e.g., `spatial_dimensions`) |
| `value` | auto-detected | Integer, float, boolean (`true`/`false`), or enum string. Write a float with a decimal point or exponent (`1.0`, not `1`) |

**Example** (with `TABLET_PASSPHRASE` set):

```bash
$ tablet set spatial_dimensions 5
[OK] ASARU (Set)

$ tablet set gravity_coupling 5.9e-39
[OK] ASARU (Set)

$ tablet set compact_topology calabi_yau_3
[OK] ASARU (Set)
[WARN] m_theory_topology: Topology incompatible with compact dimension count
```

A change that breaks a physics rule is still saved. Commands such as `set`,
`get`, `status` and `destiny` then list the broken rules until the values agree
again; `compare` lists those of the alternate values. Here, `tablet set
compact_dimensions 6` clears the warning.

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `unknown ME: xyz` | ME ID not in registry | Check spelling |
| `cannot set computed ME: xyz` | Attempted to set a computed ME | Computed ME derive from dependencies; set the upstream ME instead |
| `ME spatial_dimensions: value 30 outside range [1, 26]` | Value out of declared bounds | Use a value in the range |
| `ME spatial_dimensions: expected integer, got float` | Type mismatch | Use the correct type (e.g., `3` not `3.0` for integers) |

With `TABLET_PASSPHRASE` set, these print as `FATAL: set <me_id>: ...` and exit
with status 1. Without it, they print as `[FAIL] ASARU (Set): ...`, the
computed case reads `ME xyz is computed (read-only)` and the exit status is 0.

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
| `ME xyz not found` | ME not registered | Check spelling |

---

### destiny

Compute the destiny of the current configuration.

**Syntax:** `tablet destiny`

**Operation:** ZAHRIM (op 21) -Compute destiny

**Description:** Runs the seven Annuna judges and computes the overall
viability of the current configuration. The result shows whether the
configuration supports stable orbits, atomic binding, molecular chemistry and
biological viability.

**Example:**

```bash
$ tablet destiny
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

**Description:** Prints the me-lam equilibrium index, the decree count and the
persistence state. Nothing feeds live signals into me-lam yet, so the CLI
always reports 0.548.

**Example** (new Tablet, no `TABLET_PASSPHRASE`):

```bash
$ tablet status
[OK] ADDU (Status)
  ME registered: 24, config values: 24, gate: 1, resolved: true
  me-lam:    0.548 (HEALTHY)
  action:    none
  decrees:   0
  persisted: false
  dead:      false
```

**Output fields:**

| Field | Description |
|-------|-------------|
| me-lam | Equilibrium index [0.0 - 1.0], with its status in parentheses. Target: [0.4, 0.7] |
| action | Suggested restoring action (none if healthy). Nothing carries it out |
| decrees | Decree count in the WAL |
| persisted | Whether WAL persistence is active |
| dead | Whether the WAL marks the Tablet as dead |

**me-lam status values:**

| Status | Range |
|--------|-------|
| DEAD | = 0 |
| CRISIS | < 0.3 |
| STRESSED | [0.3, 0.4) |
| HEALTHY | [0.4, 0.7] |
| OVERHEATED | (0.7, 0.8] |
| PEAK | > 0.8 |

---

### snapshot

Not built yet. The command fails and stores nothing.

---

### rollback

Not built yet. There are no stored snapshots, so the command fails and changes
nothing.

---

### verify

Check the decree log.

```bash
$ TABLET_PASSPHRASE='...' tablet verify
checked 12 decrees: hashes, order and signatures match
records removed from the end would not show, compare the count with your last one
```

Opening the log checks every decree's hash, its link to the one before, its
sequence number and the holder's signature. A damaged or altered log does not
open, and the command exits with an error. It also fails when:

- `TABLET_PASSPHRASE` is not set, because nothing can be checked.
- The log is empty.
- The log directory holds a `.torn` copy. Opening the log cuts a half-written
  last record and keeps that copy. Inspect it, then move it away.

Nothing records how long the log should be, so removing whole decrees from the
end goes unnoticed. Compare the count with the one you last saw.

---

### export

Not built yet. The command fails and writes nothing.

---

### gate

Set the current gate level.

**Syntax:** `tablet gate <1-7>`

**Operation:** TUTU (op 13) -Jump to gate level

**Description:** Shows how many ME are visible at the given gate level (1-7).
The level is not saved between commands. ME values are hidden from gate 4 down.
See the [TUI Manual](tui-manual.md) for what each gate hides.

**Example:**

```bash
$ tablet gate 3
[OK] TUTU (Gate)
  Gate 3: Kur-igi (double strand) - Relationships
  Visible: 24 ME, Stripped: 0
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `gate level must be 1-7` | Level outside 1-7 | Use a level between 1 and 7 |
| `invalid gate level: abc` | Level is not a number | Use a level between 1 and 7 |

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
  Gate 1: Kur-gal (shugurra/crown) - Sovereignty (24 visible, 0 stripped)
  Gate 2: Kur-mah (lapis beads) - Communication (24 visible, 0 stripped)
  Gate 3: Kur-igi (double strand) - Relationships (24 visible, 0 stripped)
  Gate 4: Kur-dim (breastplate) - Validation (17 visible, 7 stripped)
  Gate 5: Kur-nam (gold ring) - Commitment (17 visible, 7 stripped)
  Gate 6: Kur-sag (measuring rod) - Computation (9 visible, 15 stripped)
  Gate 7: Kur-nu (royal robe) - Raw Substrate (9 visible, 15 stripped)
```

---

### info

Display system information.

**Syntax:** `tablet info`

**Operation:** GIBIL (op 43) -system info + crypto algorithm query

**Description:** Shows the Tablet's name, specification version, ME count,
WAL directory, batch mode and the algorithm names from the config, then the
fixed algorithm list.

**Example:**

```bash
$ tablet info
Tablet:     My Tablet of Destinies
Spec:       1.0
ME count:   24
WAL dir:    ./data/wal
Batch mode: default
Crypto:     blake3/ed25519/xchacha20-poly1305/argon2id
  crypto: hash=BLAKE3(50yr), sig=Ed25519(30yr), aead=XChaCha20-Poly1305(40yr), kdf=Argon2id(50yr)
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
  viability delta: -0.807 (current=0.807, alternate=0.000)

$ tablet compare spatial_dimensions=4 compact_dimensions=6
[OK] ENBILULU (Compare)
  viability delta: -0.807 (current=0.807, alternate=0.000)
```

**Errors:**

| Message | Cause | Fix |
|---------|-------|-----|
| `invalid override: foo` | Missing `=` separator | Use `me_id=value` format |

Overrides are not checked. An unknown ME name changes nothing and an
out-of-range value is accepted.

---

### sensitivity

Run sensitivity analysis on one or all ME.

**Syntax:** `tablet sensitivity [me_id]`

**Operations:**
- With `me_id`: EPADUN (op 24) -single ME sensitivity analysis
- Without: ENBILULU-EPADUN (op 46) -batch sensitivity across all ME

**Description:** With `me_id`, prints the viability at the current value and one
step down and up: integers by 1, floats by 10% (numeric ME only). A step outside
the range does not appear. Without it, raises each numeric settable ME
that is not zero (integers by 1, floats by 10%) and counts how many change the
viability by more than 0.01.

**Example:**

```bash
$ tablet sensitivity spatial_dimensions
[OK] EPADUN (Sensitivity)
  sensitivity(spatial_dimensions): baseline_viability=0.807 | -1=0.000 | +1=0.000

$ tablet sensitivity
[OK] ENBILULU-EPADUN (Batch Sensitivity)
  batch sensitivity: baseline=0.807, 2/24 ME are sensitivity-significant
```

---

### pause

No effect from the CLI. Each command is its own process, so a pause would end
with it. The command fails.

---

### resume

No effect from the CLI, for the same reason as `pause`. The command fails.

---

### hash

Report the size of the state hash input.

**Syntax:** `tablet hash`

**Operation:** MESHARU (op 50) -Full system state hash

**Description:** No hash is computed yet. The command prints the byte length of
the ME values it would hash and the ME count. Do not use it to compare two
Tablets.

**Example:**

```bash
$ tablet hash
[OK] MESHARU (Hash)
  state hash input: 570 bytes, 24 ME
```

---

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | A `[FAIL]` result, an unknown command or a `FATAL:` error |

## Error Message Reference

### Validation Errors

| Error | Meaning |
|-------|---------|
| `unknown ME: <id>` | The ME identifier is not registered in the physics domain |
| `ME <id> not found` | `get` on an unknown ME |
| `ME <id> is computed (read-only)`, `cannot set computed ME: <id>` | Cannot set a computed ME; set its dependencies instead |
| `ME <id>: value <v> outside range [min, max]` | Value violates the ME's declared bounds |
| `ME <id>: expected <type>, got <code>` | Type mismatch (e.g., float given for integer ME) |
| `ME <id>: invalid enum value "<v>"` | Enum value not in the ME's declared set |

### Gate Errors

| Error | Meaning |
|-------|---------|
| `gate level must be 1-7` | Invalid gate number supplied |
| `invalid gate level: <s>` | The argument is not a number |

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
| 31 | MUMMU | `snapshot` (not built) | Integrity |
| 32 | GISHNUMUNAB | `rollback` (not built) | Integrity |
| 33 | LUGALABDUBUR | `verify` | Integrity |
| 34 | PAGALGUENNA | `export` (not built) | Integrity |
| 35 | LUGALDURMAH | (internal) | Integrity |
| 36 | ARANUNNA | (internal) | Defense |
| 37 | DUMUDUKU | (internal) | Defense |
| 38 | LUGALLANNA | (internal) | Defense |
| 39 | LUGALUGGA | (internal) | Defense |
| 40 | IRKINGU | (internal) | Defense |
| 41 | KINMA | `pause` (no effect) | Meta |
| 42 | ESISKUR | `resume` (no effect) | Meta |
| 43 | GIBIL | `info` | Meta |
| 44 | ADDU | `status` | Meta |
| 45 | ASHARU | (internal) | Meta |
| 46 | ENBILULU-EPADUN | `sensitivity` | Transcendence |
| 47 | REVIVAL | (internal) | Transcendence |
| 48 | SIRSIR-ME | (internal) | Transcendence |
| 49 | GIL | (internal) | Transcendence |
| 50 | MESHARU | `hash` | Transcendence |
