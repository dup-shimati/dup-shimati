# TUI Manual

User manual for the Dup Shimati interactive terminal user interface.

---

## Launching the TUI

```bash
# From the project root:
cd viewport/tui
go run ./cmd/tablet/

# Or if built:
make tui
cd viewport/tui && ./tablet
```

The TUI opens in alternate screen mode (your terminal content is preserved
and restored on exit).

The TUI keeps everything in memory. It reads no `tablet.toml`, opens no WAL and
shares no state with the `tablet` CLI. Changes are lost on exit.

## Keyboard Shortcuts

| Key | Action | Operation |
|-----|--------|-----------|
| `j` or `Down` | Move cursor down to next ME | N/A |
| `k` or `Up` | Move cursor up to previous ME | N/A |
| `+` or `=` | Increment selected ME value | ASARU (op 6) |
| `-` | Decrement selected ME value | ASARU (op 6) |
| `[` | Descend one gate (deeper) | ASARE (op 11) |
| `]` | Ascend one gate (shallower) | NEBERU (op 12) |
| `e` | Re-evaluate all computed ME | Evaluate |
| `h` | Log ME counts and gate (ADDU) | ADDU (op 44) |
| `q` or `Ctrl+C` | Quit the TUI | N/A |

### Value Adjustment Behavior

When you press `+` or `-`:

- **Integer ME**: Value changes by 1 (e.g., `spatial_dimensions`: 3 -> 4)
- **Float ME**: Value changes by 5% of the total range (e.g., if range is
  [0, 1], step is 0.05)
- **Boolean ME**: Not adjustable (computed only)
- **Enum ME**: Not adjustable in the TUI
- **Computed ME**: Ignored (read-only; change their dependencies instead)

A step that would leave the ME's declared range has no effect.

After each adjustment, all computed ME are re-evaluated and the on-screen log
records the change. The cursor also moves over hidden ME. `+`/`-` still change
them.

## Screen Layout

The TUI displays five main sections from top to bottom (some ME lines omitted):

```
 DUP SHIMATI - Tablet of Destinies     Me-lam: 0.55    Gate: 1/7

Seven Gates: [1] 2  3  4  5  6  7   shugurra (crown)

ME Parameters
--------------------------------------------------------------------------------
> atomic_binding            = true [EXACT]
  biological_viability      = 0.8075 [SCALING]
  compact_dimensions        = 7
  compact_radius_meters     = 1.616e-35
  compact_topology          = g2_holonomy
  ...
  weak_coupling             = 1.166e-05

Decree Log
--------------------------------------------------------------------------------
  [INIT] Tablet initialized with 3+1 baseline

j/k: select ME  +/-: adjust value  [/]: descend/ascend gate  e: evaluate  h: health  q: quit
```

### 1. Title Bar

The top line shows:

- **Title**: "DUP SHIMATI - Tablet of Destinies" (purple background)
- **Me-lam indicator**: Current equilibrium index with color coding
  - Green: HEALTHY (0.4 - 0.7)
  - Orange: Outside target range
- **Gate indicator**: Current gate position (e.g., "Gate: 3/7")

### 2. Gate Navigator

A horizontal bar showing all seven gates. The active gate is highlighted
in red bold with brackets (e.g., `[3]`). Inactive gates are shown in gray.
The current gate's Sumerian name and item are displayed on the right.

Gate names from Inanna's Descent. Each gate also hides everything the gates
above it hide:

| Gate | Item | Body Part | What the TUI Hides |
|------|------|-----------|-----------------|
| 1 | shugurra (crown) | Head | Nothing |
| 2 | lapis beads | Neck | Nothing |
| 3 | double strand | Breast | Nothing |
| 4 | breastplate | Chest | Computed quantum-scale and biology ME (7) |
| 5 | gold ring | Wrist | Nothing more |
| 6 | measuring rod | Hand | All computed ME (14) |
| 7 | royal robe | Body | Nothing more |

### 3. ME List

The main content area displaying all ME parameters. Each line shows:

```
[cursor] [name (padded)]   = [value] [fidelity tag]
```

- **Cursor**: `> ` indicates the currently selected ME (moveable with j/k)
- **Name**: Sorted by ID, left-aligned, padded to 25 characters
  - Blue: editable ME
  - Orange: computed ME (read-only, derived from dependencies)
- **Value**: The current value in the active configuration
  - Green: editable values
  - Orange: computed values
- **Fidelity tag** (computed ME only):
  - `[EXACT]` in green: analytical/closed-form result
  - `[SCALING]` in orange: scaling law approximation

From gate 4 down, some ME are hidden. A note at the bottom of the ME list shows
how many:

```
  (7 ME stripped at this gate level)
```

### 4. Decree Log

The most recent 5 entries of an in-memory log. It is not the decree chain. Each entry is prefixed
with the operation name in brackets:

| Prefix | Meaning |
|--------|---------|
| `[INIT]` | System initialization |
| `[ASARU]` | ME value set |
| `[EVAL]` | Computed ME re-evaluated |
| `[ASARE]` | Descended one gate |
| `[NEBERU]` | Ascended one gate |
| `[ADDU]` | ME count, value count, gate and resolved flag |

### 5. Help Bar

The bottom line shows available keyboard shortcuts in gray text.

## How to Read the Me-lam Indicator

The me-lam (radiant splendor) value is the system's equilibrium signal. The TUI
shows a fixed 0.55: it does not compute me-lam. Your changes do not move it.

The engine's me-lam formula takes five components: E (exploration efficiency),
D (discovery rate), N (novelty distribution), C (convergence signal) and I
(integrity signal). It combines a floor (minimum component) with the geometric
mean:

```
M = floor^(1/3) * geometric_mean^(2/3)
```

A zero in any component makes me-lam zero.

| Value | Meaning |
|-------|---------|
| 0.0 | DEAD |
| 0.0 - 0.3 | CRISIS |
| 0.3 - 0.4 | STRESSED |
| 0.4 - 0.7 | HEALTHY |
| 0.7 - 0.8 | OVERHEATED |
| > 0.8 | PEAK |

## Gate Navigation Workflow

The Seven Gates hide computed ME in steps. Press `[` to go one gate deeper and
`]` to come back. The TUI starts at gate 1, where all ME are visible with their
values and fidelity tags.

- Gates 1-3: all 24 ME
- Gates 4-5: 17 ME
- Gates 6-7: the 10 ME that are not computed

### Typical Exploration Session

1. Start at Gate 1, review current configuration
2. Press `j`/`k` to navigate to `spatial_dimensions`
3. Press `+` to increase to 4, then 5
4. Observe that `orbital_stability` changes to `false`
5. Press `h` to log the ADDU line
6. Press `[` repeatedly to descend through gates, watching computed ME
   disappear
7. Press `]` repeatedly to return to Gate 1
8. Press `-` twice to set `spatial_dimensions` back to 3
9. Check that `biological_viability` is above 0 again

## Color Theme

The TUI uses one fixed color scheme:

| Element | Color | ANSI Code |
|---------|-------|-----------|
| Title bar | White on purple | fg:229, bg:57 |
| Section headers | Bold white | fg:229, bold |
| Editable ME names | Blue | fg:39 |
| Editable ME values | Green | fg:156 |
| Computed ME (name + value) | Orange | fg:214 |
| Active gate | Red bold | fg:196, bold |
| Inactive gate | Gray | fg:243 |
| Fidelity EXACT | Green | fg:46 |
| Fidelity SCALING | Orange | fg:214 |
| Status OK (me-lam healthy) | Green | fg:46 |
| Status warn (me-lam outside range) | Orange | fg:214 |
| Help text | Gray | fg:243 |
| Decree log entries | Gray | fg:243 |

## Terminal Requirements

- Terminal size: about 100 columns x 40 rows to show the whole screen
- Unicode support: not required (ASCII only)
- True color: not required (uses 256-color ANSI codes)
- Compatible terminals: iTerm2, Terminal.app, Alacritty, kitty, Windows
  Terminal, xterm-256color
