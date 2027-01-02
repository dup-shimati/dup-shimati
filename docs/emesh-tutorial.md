# Emesh DSL Tutorial

A guide to writing ME definitions in the Emesh domain-specific language.

---

## What is Emesh?

Emesh (Sumerian: "cultivated land") is a custom language for defining ME
parameters, their types, ranges, dependencies, effect functions, and
constraints. The Emesh compiler (Rust, pest parser) parses `.me` files
into an AST and compiles effect blocks into ME-byte bytecode for execution.

Source files:
- Grammar: `emesh/grammar/emesh.pest`
- Standard library: `emesh/stdlib/physics.me`
- Compiler: `emesh/compiler/`

The compiler is a Rust library with no command-line tool. The engine does not
load `.me` files at run time. It runs the compiled form of
`emesh/stdlib/physics.me`, which is built into the binary. To change its rules,
edit that file, run `UPDATE_RULES=1 cargo test` in `emesh/compiler/`, then
rebuild the engine. Add a new ME to its group in
`me-engine/pkg/domain/physics/registry.go`.

## Writing Your First .me File

Create a file called `my_domain.me`:

```
domain my_physics {

  me particle_count {
    type: integer
    range: [1, 1000]
    default: 100
    description: "Number of particles in the simulation"
  }

}
```

This defines a single ME named `particle_count` in the domain `my_physics`.
It accepts integer values from 1 to 1000 with a default of 100.

### File Structure

Every `.me` file contains one or more `domain` blocks. Each domain contains
ME declarations, computed ME declarations, and constraint declarations:

```
domain <name> {
  me <id> { ... }
  computed me <id> { ... }
  constraint <id> { ... }
}
```

Comments use `//` for line comments and `/* ... */` for block comments.

## ME Types

Emesh supports four value types:

### integer

Whole numbers within a bounded range.

```
me spatial_dimensions {
  type: integer
  range: [1, 26]
  default: 3
  description: "Number of large spatial dimensions"
}
```

### float64

64-bit floating-point numbers within a bounded range.

```
me gravity_coupling {
  type: float64
  range: (0.0, 1.0]
  default: 5.9e-39
  description: "Gravitational coupling constant"
}
```

Scientific notation is supported: `5.9e-39`, `1.616e-35`, `1.0e3`.

### boolean

True or false. Typically used for computed ME (stability checks).

```
computed me orbital_stability {
  type: boolean
  depends_on: [spatial_dimensions]
  effect: |
    self = spatial_dimensions <= 3
  |
  fidelity: EXACT
  description: "Whether stable closed orbits can exist"
}
```

### enum

A named set of discrete values.

```
me compact_topology {
  type: enum {
    calabi_yau_3,
    g2_holonomy,
    spin7,
    toroidal,
    orbifold,
    custom
  }
  default: g2_holonomy
  depends_on: [compact_dimensions]
  description: "Topology of compactified dimensions"
}
```

## Range Syntax

Ranges define the valid bounds for integer and float ME. Four bracket
styles control inclusivity:

| Syntax | Meaning | Example |
|--------|---------|---------|
| `[min, max]` | Inclusive on both ends | `[1, 26]` -values 1 through 26 |
| `(min, max]` | Exclusive minimum, inclusive maximum | `(0.0, 1.0]` -greater than 0, up to 1 |
| `[min, max)` | Inclusive minimum, exclusive maximum | `[0.0, 1.0)` -0 up to but not 1 |
| `(min, max)` | Exclusive on both ends | `(0.0, 1.0)` -strictly between 0 and 1 |

The engine refuses a value equal to an excluded bound. A `me` of type integer or float64 without a range
accepts only 0 when you set it.

### Examples

```
// Integer range: spatial_dimensions can be 1, 2, 3, ..., 26
range: [1, 26]

// Float range: gravity_coupling must be > 0 and <= 1
range: (0.0, 1.0]

// Float range: compact_radius must be > 0 and <= 0.001 meters
range: (0.0, 1.0e-3]

// Exclusive on both sides: temperature strictly between 0 and 1
range: (0.0, 1.0)
```

## ME Fields Reference

A complete list of fields available in ME declarations:

| Field | Required | Applies To | Description |
|-------|----------|------------|-------------|
| `type` | No (the engine assumes float64) | All | Value type: `integer`, `float64`, `boolean`, `enum{...}` |
| `range` | No | integer, float64 | Valid value bounds |
| `default` | No | Non-computed | Default value for new configurations |
| `depends_on` | No | All | List of ME this depends on |
| `constraint` | No | All | Inline constraint expression. Not enforced |
| `effect` | Yes (computed) | Computed | Effect block that computes the value. A `me` without `computed` does not run it |
| `fidelity` | No | Computed | Trustworthiness: `EXACT` (default), `NUMERICAL`, `SCALING`, `SURROGATE` |
| `description` | No | All | Human-readable description |
| `immutable` | No | Non-computed | Marks a value as fixed. Not enforced |
| `supersedes` | No | All | ID of the ME this replaces. Not used by the engine |
| `migration` | No | All | Effect block for migrating from a superseded ME. Never runs |

## Computed ME with depends_on and effect

Computed ME are read-only parameters whose values are derived from other ME.
They are declared with the `computed` keyword:

```
computed me force_law_exponent {
  type: float64
  depends_on: [spatial_dimensions]
  effect: |
    self = (spatial_dimensions - 1) as float64
  |
  fidelity: EXACT
  description: "Gravitational force radial exponent"
}
```

### Dependency Resolution

Dependencies are declared with `depends_on: [me_id_1, me_id_2, ...]`.
The engine resolves dependencies using topological sort (Kahn's algorithm).
A dependency cycle is a fatal error:

```
// ERROR: circular dependency
computed me a { depends_on: [b] effect: | self = b | }
computed me b { depends_on: [a] effect: | self = a | }
```

Dependencies can chain arbitrarily deep:

```
me x { type: integer range: [1, 10] default: 3 }

computed me y {
  type: float64
  depends_on: [x]
  effect: | self = x as float64 * 2.0 |
}

computed me z {
  type: float64
  depends_on: [y]
  effect: | self = y + 1.0 |
}
```

### Fidelity Levels

Each computed ME declares how trustworthy its computation is. The engine stores
the tag and does not check it.

| Level | Meaning | Example in physics.me |
|-------|---------|-----------------------|
| `EXACT` | Analytical closed-form result | orbital_stability |
| `NUMERICAL` | Numerical solution | none |
| `SCALING` | Scaling law extrapolation | biological_viability |
| `SURROGATE` | Surrogate model estimate (least reliable) | none |

## Effect Block Syntax

Effect blocks are the executable code inside computed ME. They are
delimited by pipe characters (`| ... |`) and compile to ME-byte bytecode.

### Statements

#### let -Local Variable Binding

```
effect: |
  let total = spatial_dimensions + compact_dimensions
  let ratio = total as float64 / 10.0
  self = ratio
|
```

`let` binds a value to a local name. The name lasts to the end of the block
that declares it.

#### self = -Assignment to Output

Every computed effect block must assign to `self` at least once. The final
value of `self` is the computed ME's result:

```
effect: |
  self = spatial_dimensions <= 3
|
```

#### if/else -Conditional

```
effect: |
  if spatial_dimensions == 3 {
    self = 0.95
  } else {
    self = 0.0
  }
|
```

The `else` branch is optional:

```
effect: |
  self = 0.0
  if molecular_chemistry {
    self = 1.0
  }
|
```

Nested conditionals are supported:

```
effect: |
  if spatial_dimensions <= 3 {
    if gravity_coupling > 0.0 {
      self = true
    } else {
      self = false
    }
  } else {
    self = false
  }
|
```

#### match -Pattern Matching

```
effect: |
  match spatial_dimensions {
    1 => 0.0,
    2 => 0.1,
    3 => 1.0,
    _ => 0.0,
  }
|
```

The `_` pattern matches any value not covered by previous arms. Match
arms use `=>` to separate pattern from result, and commas between arms
are optional.

### Expressions

Effect blocks support standard arithmetic and comparison expressions:

| Operator | Meaning | Example |
|----------|---------|---------|
| `+` | Addition | `x + y` |
| `-` | Subtraction or negation | `x - y`, `-x` |
| `*` | Multiplication | `x * y` |
| `/` | Division | `x / y` |
| `==` | Equal | `x == 3` |
| `!=` | Not equal | `x != 0` |
| `<` | Less than | `x < 10` |
| `<=` | Less or equal | `x <= 3` |
| `>` | Greater than | `x > 0.0` |
| `>=` | Greater or equal | `x >= 1` |
| `&&` | Logical AND | `a && b` |
| `\|\|` | Logical OR | `a \|\| b` |
| `!` | Logical NOT | `!a` |
| `as` | Type cast | `x as float64` |
| `in` | Set membership | `topology in [toroidal, custom]` |

The engine cannot test enum values yet. It refuses to load a rule that compares
with an enum name, including with `in`.

### Type Casting

Use `as` to convert between numeric types:

```
// Integer to float
let d = spatial_dimensions as float64
self = d * 2.5

// Float to integer (truncates)
let n = some_float as integer
```

Available casts: `as float64`, `as integer`, `as boolean`.

### Function Calls

The engine has one function, `log10(x)`. The grammar accepts other calls such
as `sqrt(x)`, but the engine refuses to load a rule that makes one. All
arithmetic is floating point, including between integers.

### Accessing Dependencies

Inside an effect block, dependency ME are accessed by their ID directly
(no prefix or qualification needed):

```
computed me molecular_chemistry {
  type: boolean
  depends_on: [atomic_binding, em_coupling]
  effect: |
    // atomic_binding and em_coupling are directly available
    self = atomic_binding && em_coupling > 1.0e-5
  |
}
```

## Constraints

Constraints describe cross-ME invariants. You declare them at the domain level.
A change that breaks one still goes through, and the CLI, TUI and gRPC API report it.

```
constraint total_dimensionality_positive {
  applies_to: [spatial_dimensions, temporal_dimensions, compact_dimensions]
  invariant: spatial_dimensions + temporal_dimensions + compact_dimensions >= 2
  violation_message: "Total dimensionality must be at least 2"
}
```

### Constraint Fields

| Field | Description |
|-------|-------------|
| `applies_to` | List of ME IDs this constraint covers |
| `invariant` | Boolean expression that should be `true` |
| `violation_message` | Human-readable text for a violation |

### Constraint Examples

```
// Dimensional bound from bosonic string theory
constraint bosonic_string_bound {
  applies_to: [spatial_dimensions, compact_dimensions]
  invariant: spatial_dimensions + compact_dimensions <= 26
  violation_message: "Exceeds bosonic string theory dimensional bound (26)"
}

// Topology compatibility
constraint m_theory_topology {
  applies_to: [compact_dimensions, compact_topology]
  invariant: (compact_dimensions == 7 && compact_topology in [g2_holonomy, toroidal, custom])
          || (compact_dimensions == 6 && compact_topology in [calabi_yau_3, toroidal, custom])
          || (compact_dimensions != 6 && compact_dimensions != 7
              && compact_topology in [toroidal, orbifold, custom])
  violation_message: "Topology incompatible with compact dimension count"
}
```

An invariant may read only the ME in `applies_to`. An enum value name stands for
that value. A value that breaks a constraint is accepted and reported as
`[WARN] <name>: <message>`. The Annuna judges run their own fixed checks and do
not read these constraints.

### Inline Constraints

You can also declare a constraint inline within a ME definition. The compiler
drops it.

```
me compact_dimensions {
  type: integer
  range: [0, 22]
  default: 7
  depends_on: [spatial_dimensions]
  constraint: self + spatial_dimensions <= 26
  description: "Number of compactified dimensions"
}
```

## Full Example: A Minimal Physics Domain

Here is a complete `.me` file defining a small but functional physics domain:

```
// gravity.me - Minimal gravitational physics domain
// Explores how spatial dimensionality affects gravitational behavior.

domain gravity {

  // --- Input ME (user-configurable) ---

  me dimensions {
    type: integer
    range: [1, 11]
    default: 3
    description: "Number of large spatial dimensions"
  }

  me mass_ratio {
    type: float64
    range: (0.0, 1.0e6]
    default: 1.0
    description: "Mass ratio of orbiting body to central body"
  }

  me orbit_eccentricity {
    type: float64
    range: [0.0, 1.0)
    default: 0.0
    description: "Orbital eccentricity (0 = circular)"
  }

  // --- Computed ME (derived) ---

  computed me force_exponent {
    type: float64
    depends_on: [dimensions]
    effect: |
      // Gauss's law in d dimensions: F ~ r^(-(d-1))
      self = (dimensions - 1) as float64
    |
    fidelity: EXACT
    description: "Radial force law exponent"
  }

  computed me stable_orbits {
    type: boolean
    depends_on: [dimensions]
    effect: |
      // Bertrand's theorem: closed orbits only for d <= 3
      self = dimensions <= 3
    |
    fidelity: EXACT
    description: "Whether stable closed orbits exist"
  }

  computed me perturbation_stability {
    type: float64
    range: [0.0, 1.0]
    depends_on: [dimensions, orbit_eccentricity]
    effect: |
      if dimensions <= 3 {
        // Stable: perturbation decays
        self = 1.0 - orbit_eccentricity * 0.1
      } else if dimensions == 4 {
        // Marginally unstable
        self = 0.3 - orbit_eccentricity * 0.3
      } else {
        // Completely unstable for d >= 5
        self = 0.0
      }
    |
    fidelity: SCALING
    description: "Perturbation stability score [0=unstable, 1=stable]"
  }

  computed me viability {
    type: float64
    range: [0.0, 1.0]
    depends_on: [stable_orbits, perturbation_stability, mass_ratio]
    effect: |
      if !stable_orbits {
        self = 0.0
      } else {
        if mass_ratio > 1000.0 {
          self = perturbation_stability * 0.5
        } else {
          self = perturbation_stability
        }
      }
    |
    fidelity: SCALING
    description: "Overall gravitational viability"
  }

  // --- Constraints ---

  constraint physical_dimensions {
    applies_to: [dimensions]
    invariant: dimensions >= 1
    violation_message: "At least 1 spatial dimension required"
  }

  constraint reasonable_mass {
    applies_to: [mass_ratio]
    invariant: mass_ratio > 0.0
    violation_message: "Mass ratio must be positive"
  }
}
```

This domain defines:
- 3 input ME (configurable by the user)
- 4 computed ME (automatically derived)
- 2 constraints (declared, not enforced)

The dependency graph is:

```
dimensions -----> force_exponent
    |-----------> stable_orbits -----> viability
    |-----------> perturbation_stability --^
orbit_eccentricity ---^              mass_ratio ---^
```

## ME Evolution (supersedes)

The grammar lets a new ME name the one it supersedes. Migration is not built:

```
me quantum_gravity_coupling {
  type: float64
  range: (0.0, 1.0]
  default: 5.9e-39
  supersedes: gravity_coupling
  migration: |
    // How to convert old values to the new parameter
    self = gravity_coupling * 1.0  // identity for now
  |
  description: "Quantum-corrected gravitational coupling"
}
```

The compiler parses `supersedes` and `migration` and leaves both out of its
output. No configuration gets converted.

## Compilation Pipeline

The Emesh pipeline works as follows:

```
.me file  -->  pest parser  -->  AST  -->  codegen  -->  ME-IR (JSON)
                                              |
                                              v
                                   ME-byte bytecode (effects)
                                              |
                                              v
                               Go ME Registry (runtime evaluation)
```

1. The pest parser (`emesh/grammar/emesh.pest`) tokenizes and parses the
   `.me` file into an abstract syntax tree.
2. The codegen phase (`emesh/compiler/src/codegen.rs`) converts the AST
   into ME-IR (intermediate representation in JSON format).
3. Effect blocks are compiled to ME-byte bytecode for execution.
4. The Go loader (`me-engine/internal/loader/`) reads the ME-IR and builds
   the runtime `me.Registry`. The engine uses it for the built-in physics rules
   only.

## Tips

- Keep ME IDs lowercase with underscores: `spatial_dimensions`, not
  `SpatialDimensions`.
- Group related ME together and use comments to mark groups.
- Start with EXACT fidelity for analytical results; use SCALING for
  approximations.
- Use `let` bindings in effect blocks to break complex expressions into
  readable steps.
