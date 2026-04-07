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
| `h` | Run health check (ADDU) | ADDU (op 44) |
| `q` or `Ctrl+C` | Quit the TUI | N/A |

### Value Adjustment Behavior

When you press `+` or `-`:

- **Integer ME**: Value changes by 1 (e.g., `spatial_dimensions`: 3 -> 4)
- **Float ME**: Value changes by 5% of the total range (e.g., if range is
  [0, 1], step is 0.05)
- **Boolean ME**: Not adjustable (computed only)
- **Enum ME**: Not adjustable via +/- (use the CLI `tablet set` command)
- **Computed ME**: Ignored (read-only; change their dependencies instead)

Values are clamped to the ME's declared range. Attempting to increment
beyond the maximum or decrement below the minimum has no effect.

After each adjustment, all dependent computed ME are automatically
re-evaluated, and the decree log records the change.

## Screen Layout

The TUI displays five main sections from top to bottom:

```
+--------------------------------------------------------------+
| DUP SHIMATI - Tablet of Destinies   Me-lam: 0.55   Gate: 1/7|
+--------------------------------------------------------------+
| Seven Gates:  [1]  2   3   4   5   6   7   shugurra (crown) |
+--------------------------------------------------------------+
| ME Parameters                                                 |
| ------------------------------------------------------------  |
|   spatial_dimensions        = 3                               |
|   temporal_dimensions       = 1                               |
| > compact_dimensions        = 7                               |
|   compact_radius_meters     = 1.616e-35                       |
|   compact_topology          = g2_holonomy                     |
|   gravity_coupling          = 5.9e-39                         |
|   em_coupling               = 0.007297                        |
|   strong_coupling           = 0.118                           |
|   weak_coupling             = 1.166e-05                       |
|   force_law_exponent        = 2 [EXACT]                       |
|   orbital_stability         = true [EXACT]                    |
|   atomic_binding            = true [EXACT]                    |
|   stellar_formation         = true [EXACT]                    |
|   molecular_chemistry       = true [EXACT]                    |
|   thermodynamic_cost        = 1 [EXACT]                       |
|   biological_viability      = 1 [SCALING]                     |
|                                                               |
|   (0 ME stripped at this gate level)                          |
+--------------------------------------------------------------+
| Decree Log                                                    |
| ------------------------------------------------------------  |
|   [INIT] Tablet initialized with 3+1 baseline                |
|   [ASARU] spatial_dimensions = 5                              |
|   [EVAL] Re-evaluated 8 computed ME                           |
|   [ASARE] Descended to Gate 2: lapis beads (neck)            |
|   [ADDU] me-lam: 0.550 (HEALTHY)                             |
+--------------------------------------------------------------+
| j/k: select ME  +/-: adjust  [/]: gate  e: evaluate  h: health  q: quit |
+--------------------------------------------------------------+
```

### 1. Title Bar

The top line shows:

- **Title**: "DUP SHIMATI - Tablet of Destinies" (purple background)
- **Me-lam indicator**: Current equilibrium index with color coding
  - Green: HEALTHY (0.4 - 0.7)
  - Yellow/orange: Outside target range
- **Gate indicator**: Current gate position (e.g., "Gate: 3/7")

### 2. Gate Navigator

A horizontal bar showing all seven gates. The active gate is highlighted
in red bold with brackets (e.g., `[3]`). Inactive gates are shown in gray.
The current gate's Sumerian name and item are displayed on the right.

Gate names from Inanna's Descent:

| Gate | Item | Body Part | What Is Stripped |
|------|------|-----------|-----------------|
| 1 | shugurra (crown) | Head | Sovereignty/authority metadata |
| 2 | lapis beads | Neck | Communication/naming labels |
| 3 | double strand | Breast | Dependency relationships |
| 4 | breastplate | Chest | Constraint pass/fail indicators |
| 5 | gold ring | Wrist | Decree signatures/authority data |
| 6 | measuring rod | Hand | Computed values and fidelity tags |
| 7 | royal robe | Body | All remaining metadata (raw key=value only) |

### 3. ME List

The main content area displaying all ME parameters. Each line shows:

```
[cursor] [name (padded)]   = [value] [fidelity tag]
```

- **Cursor**: `> ` indicates the currently selected ME (moveable with j/k)
- **Name**: Left-aligned, padded to 25 characters
  - Blue: editable ME (can be adjusted with +/-)
  - Orange/yellow: computed ME (read-only, derived from dependencies)
- **Value**: The current value in the active configuration
  - Green: editable values
  - Orange: computed values
- **Fidelity tag** (computed ME only):
  - `[EXACT]` in green: analytical/closed-form result
  - `[SCALING]` in orange: scaling law approximation
  - `[NUMERICAL]` (when available): numerical PDE solution
  - `[SURROGATE]` (when available): ML surrogate estimate

At deeper gate levels, some ME are stripped (hidden). A note at the bottom
of the ME list shows how many ME are hidden:

```
  (4 ME stripped at this gate level)
```

### 4. Decree Log

A scrolling log of the most recent 5 operations. Each entry is prefixed
with the operation name in brackets:

| Prefix | Meaning |
|--------|---------|
| `[INIT]` | System initialization |
| `[ASARU]` | ME value set |
| `[EVAL]` | Computed ME re-evaluated |
| `[ASARE]` | Descended one gate |
| `[NEBERU]` | Ascended one gate |
| `[ADDU]` | Health check result |

### 5. Help Bar

The bottom line shows available keyboard shortcuts in gray text.

## How to Read the Me-lam Indicator

The me-lam (radiant splendor) value in the title bar is the system's
equilibrium health signal. It is computed from five weighted components:

| Component | Weight | What It Measures |
|-----------|--------|-----------------|
| E (Exploration efficiency) | 0.15 | Fraction of Tiamat candidates passing Annuna |
| D (Discovery rate) | 0.25 | New viable configurations per unit time |
| N (Novelty distribution) | 0.25 | Shannon entropy of the viable population |
| C (Convergence signal) | 0.20 | Rate of improvement in best viability score |
| I (Integrity signal) | 0.15 | Fraction of health checks passing cleanly |

The formula combines a floor (minimum component) with the geometric mean:

```
M = floor^(1/3) * geometric_mean^(2/3)
```

This means a single zero component kills the entire me-lam (any component
at zero means the system is dead).

**Interpreting the me-lam value:**

| Value | Color | Meaning | System Response |
|-------|-------|---------|----------------|
| 0.0 | none | DEAD | System halted; requires REVIVAL (op 47) |
| 0.0 - 0.3 | Red | CRISIS | Automatic: increase temperature, widen mutation bounds |
| 0.3 - 0.4 | Yellow | STRESSED | Automatic: gentle corrections underway |
| 0.4 - 0.7 | Green | HEALTHY | Target range; no intervention needed |
| 0.7 - 0.8 | Yellow | OVERHEATED | Automatic: decrease temperature, raise Annuna strictness |
| > 0.8 | Red | PEAK | Automatic: aggressive cooling, reduced throughput |

In the TUI, the me-lam is initially set to 0.55 (center of the healthy
range). As you make changes and the system explores configurations, the
value adjusts to reflect the actual balance between exploration and
exploitation.

## Gate Navigation Workflow

The Seven Gates provide progressive abstraction stripping. Here is a
typical workflow:

### Overview First (Gate 1)

Start at Gate 1 to see the full picture. All ME are visible with their
names, descriptions, dependencies, and fidelity tags. This is where you
understand the big picture.

```
Press: ]  (to confirm you are at Gate 1, or ascend to it)
```

### Drill Down (Gates 2-4)

Descend through gates to strip away metadata and focus on values:

```
Press: [  (descend to Gate 2 -communication labels stripped)
Press: [  (descend to Gate 3 -dependency info stripped)
Press: [  (descend to Gate 4 -constraint pass/fail stripped)
```

### Raw Analysis (Gates 5-7)

Continue descending for progressively more raw views:

```
Press: [  (descend to Gate 5 -signature/authority stripped)
Press: [  (descend to Gate 6 -computed values stripped)
Press: [  (descend to Gate 7 -all metadata stripped, raw values only)
```

At Gate 7 you see the naked substrate: just parameter names and their
values, nothing else. This is where you face the Annuna -the raw truth
of whether this configuration is viable.

### Return to Surface

```
Press: ]  (ascend back through gates, restoring layers)
```

### Typical Exploration Session

1. Start at Gate 1, review current configuration
2. Press `j`/`k` to navigate to `spatial_dimensions`
3. Press `+` to increase to 4, then 5
4. Press `e` to re-evaluate computed ME
5. Press `h` to check health status
6. Observe that `orbital_stability` changes to `false`
7. Press `[` repeatedly to descend through gates, watching ME
   disappear as layers are stripped
8. Press `]` to return to Gate 1
9. Press `-` to set `spatial_dimensions` back to 3
10. Verify destiny is viable again

## Color Theme

The TUI uses the following color scheme (configurable via `tui.theme` in
`tablet.toml`):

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

### Available Themes

| Theme | Description |
|-------|-------------|
| `default` | Standard colors (works on dark and light terminals) |
| `dark` | Optimized for dark terminal backgrounds |
| `light` | Optimized for light terminal backgrounds |
| `accessible` | High-contrast for accessibility |

Set the theme in `tablet.toml`:

```toml
[tui]
theme = "dark"
```

## Terminal Requirements

- Minimum terminal size: 80 columns x 24 rows (recommended: 120 x 40)
- Unicode support: not required (ASCII only)
- True color: not required (uses 256-color ANSI codes)
- Compatible terminals: iTerm2, Terminal.app, Alacritty, kitty, Windows
  Terminal, xterm-256color
