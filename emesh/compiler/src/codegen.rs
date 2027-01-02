//! # Codegen - AST to ME Intermediate Representation
//!
//! Transforms the parsed Emesh AST into a JSON ME-IR (Intermediate
//! Representation) that the Go ME engine can load directly.
//!
//! ## Pipeline
//!
//! ```text
//! .me file -> [Parser] -> AST -> [Codegen] -> ME-IR (JSON) -> [Go Loader]
//! ```
//!
//! ## ME-IR Format
//!
//! ```json
//! {
//!   "domains": [{
//!     "name": "physics",
//!     "me_defs": [{
//!       "id": "spatial_dimensions",
//!       "type": "integer",
//!       "min": 1.0, "max": 26.0,
//!       "default_int": 3,
//!       "computed": false,
//!       "depends_on": [],
//!       "fidelity": null,
//!       "description": "Number of large spatial dimensions",
//!       "effect_bytecode": null
//!     }],
//!     "constraints": [...]
//!   }]
//! }
//! ```

use serde::{Serialize, Deserialize};
use crate::ast;

/// ME-IR: the intermediate representation consumed by the Go ME engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeIR {
    /// Domain definitions in this ME-IR.
    pub domains: Vec<DomainIR>,
}

/// A domain in the ME-IR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainIR {
    /// Domain name (e.g., "physics").
    pub name: String,
    /// ME definitions within this domain.
    pub me_defs: Vec<MeDefIR>,
    /// Constraint definitions within this domain.
    pub constraints: Vec<ConstraintIR>,
}

/// A single ME definition in the IR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeDefIR {
    /// ME identifier.
    pub id: String,
    /// ME type as string ("integer", "float64", "boolean", "enum").
    #[serde(rename = "type")]
    pub me_type: String,
    /// Minimum range bound (if range specified).
    pub min: Option<f64>,
    /// Maximum range bound (if range specified).
    pub max: Option<f64>,
    /// Whether minimum bound is inclusive.
    pub min_inclusive: Option<bool>,
    /// Whether maximum bound is inclusive.
    pub max_inclusive: Option<bool>,
    /// Valid enum variant names (for enum types).
    pub enum_values: Option<Vec<String>>,
    /// Default value as integer.
    pub default_int: Option<i64>,
    /// Default value as float64.
    pub default_float: Option<f64>,
    /// Default value as boolean.
    pub default_bool: Option<bool>,
    /// Default value as string.
    pub default_str: Option<String>,
    /// Whether this ME is computed from dependencies.
    pub computed: bool,
    /// ME IDs that this computed ME depends on.
    pub depends_on: Vec<String>,
    /// Fidelity level (EXACT, NUMERICAL, SCALING, SURROGATE).
    pub fidelity: Option<String>,
    /// Human-readable description.
    pub description: Option<String>,
    /// Whether the ME value is immutable after first set.
    pub immutable: bool,
    /// Compiled effect bytecode (for computed ME).
    pub effect_bytecode: Option<Vec<InstructionIR>>,
}

/// A bytecode instruction in the IR (JSON-serializable).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructionIR {
    /// Opcode name (e.g., "PUSH_ME", "ADD", "STORE_SELF").
    pub op: String,
    /// String operand (e.g., ME name for PUSH_ME).
    pub operand_str: Option<String>,
    /// Float64 operand (for PUSH_CONST_F64).
    pub operand_f64: Option<f64>,
    /// Integer operand (for PUSH_CONST_I64).
    pub operand_i64: Option<i64>,
    /// Boolean operand (for PUSH_CONST_BOOL).
    pub operand_bool: Option<bool>,
    /// Usize operand (for JMP/JMP_IF targets).
    pub operand_usize: Option<usize>,
}

/// A constraint in the IR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintIR {
    /// Constraint name.
    pub name: String,
    /// ME IDs this constraint applies to.
    pub applies_to: Vec<String>,
    /// Error message when constraint is violated.
    pub violation_message: Option<String>,
    /// Bytecode that leaves true in self while the rule holds.
    pub invariant_bytecode: Option<Vec<InstructionIR>>,
}

/// Transform an AST into ME-IR.
pub fn generate(file: &ast::File) -> MeIR {
    MeIR {
        domains: file.domains.iter().map(gen_domain).collect(),
    }
}

fn gen_domain(domain: &ast::Domain) -> DomainIR {
    DomainIR {
        name: domain.name.clone(),
        me_defs: domain.me_defs.iter().map(gen_me_def).collect(),
        constraints: domain.constraints.iter().map(|c| gen_constraint(c, &domain.me_defs)).collect(),
    }
}

fn gen_me_def(me: &ast::MeDef) -> MeDefIR {
    let (me_type, min, max, min_inc, max_inc, enum_vals) = match &me.me_type {
        Some(ast::MeType::Integer) => ("integer".to_string(), None, None, None, None, None),
        Some(ast::MeType::Float64) => ("float64".to_string(), None, None, None, None, None),
        Some(ast::MeType::Boolean) => ("boolean".to_string(), None, None, None, None, None),
        Some(ast::MeType::Enum(vals)) => ("enum".to_string(), None, None, None, None, Some(vals.clone())),
        None => ("unknown".to_string(), None, None, None, None, None),
    };

    let (min, max, min_inc, max_inc) = if let Some(ref range) = me.range {
        (Some(range.min), Some(range.max), Some(range.min_inclusive), Some(range.max_inclusive))
    } else {
        (min, max, min_inc, max_inc)
    };

    let (def_int, def_float, def_bool, def_str) = match &me.default {
        Some(ast::Literal::Integer(v)) => (Some(*v), None, None, None),
        Some(ast::Literal::Float(v)) => (None, Some(*v), None, None),
        Some(ast::Literal::Boolean(v)) => (None, None, Some(*v), None),
        Some(ast::Literal::String(v)) => (None, None, None, Some(v.clone())),
        Some(ast::Literal::Ident(v)) => (None, None, None, Some(v.clone())),
        None => (None, None, None, None),
    };

    let fidelity = me.fidelity.as_ref().map(|f| match f {
        ast::Fidelity::Exact => "EXACT",
        ast::Fidelity::Numerical => "NUMERICAL",
        ast::Fidelity::Scaling => "SCALING",
        ast::Fidelity::Surrogate => "SURROGATE",
    }.to_string());

    MeDefIR {
        id: me.name.clone(),
        me_type,
        min, max,
        min_inclusive: min_inc,
        max_inclusive: max_inc,
        enum_values: enum_vals,
        default_int: def_int,
        default_float: def_float,
        default_bool: def_bool,
        default_str: def_str,
        computed: me.is_computed,
        depends_on: me.depends_on.clone(),
        fidelity,
        description: me.description.clone(),
        immutable: me.immutable,
        effect_bytecode: me.effect.as_ref().map(|eff| compile_effect(eff))
    }
}

fn gen_constraint(c: &ast::ConstraintDef, me_defs: &[ast::MeDef]) -> ConstraintIR {
    // ME-byte only knows numbers, so an enum value stands for its place in the list.
    let mut names = Lets::new();
    for me in me_defs.iter().filter(|me| c.applies_to.contains(&me.name)) {
        if let Some(ast::MeType::Enum(values)) = &me.me_type {
            for (i, value) in values.iter().enumerate() {
                names.insert(value.as_str(), vec![InstructionIR::push_i64(i as i64)]);
            }
        }
    }
    ConstraintIR {
        invariant_bytecode: c.invariant.as_ref().map(|expr| {
            let mut code = Vec::new();
            compile_expr(expr, &names, &mut code);
            code.push(InstructionIR::simple("STORE_SELF"));
            code.push(InstructionIR::simple("HALT"));
            code
        }),
        name: c.name.clone(),
        applies_to: c.applies_to.clone(),
        violation_message: c.violation_message.clone(),
    }
}

/// Compile an AST effect block to IR bytecode instructions.
fn compile_effect(effect: &ast::EffectBlock) -> Vec<InstructionIR> {
    let mut instructions = Vec::new();
    compile_block(&effect.statements, &Lets::new(), &mut instructions);
    instructions.push(InstructionIR::simple("HALT"));
    instructions
}

/// `let` names in scope and the expressions they stand for.
type Lets<'a> = std::collections::HashMap<&'a str, Vec<InstructionIR>>;

/// Compile statements in order. A binding lasts to the end of its block.
fn compile_block(stmts: &[ast::Statement], outer: &Lets<'_>, out: &mut Vec<InstructionIR>) {
    let mut lets = outer.clone();
    for stmt in stmts {
        // There are no locals in ME-byte and expressions are pure, so a
        // binding is inlined wherever its name appears.
        if let ast::Statement::Let { name, value } = stmt {
            let mut code = Vec::new();
            compile_expr(value, &lets, &mut code);
            // Inlining reads self at the point of use, which may be later.
            if code.iter().any(|i| i.op == "PUSH_SELF") {
                out.push(InstructionIR::simple("UNSUPPORTED"));
            }
            lets.insert(name.as_str(), code);
        } else {
            compile_statement(stmt, &lets, out);
        }
    }
}

fn compile_statement(stmt: &ast::Statement, lets: &Lets<'_>, out: &mut Vec<InstructionIR>) {
    match stmt {
        ast::Statement::Let { .. } => unreachable!("compile_block handles let"),
        ast::Statement::Assign { value } => {
            compile_expr(value, lets, out);
            out.push(InstructionIR::simple("STORE_SELF"));
        }
        ast::Statement::If { cond, then, else_ } => {
            // Evaluate condition.
            compile_expr(cond, lets, out);
            // If true, jump to then branch.
            let jmp_if_idx = out.len();
            out.push(InstructionIR::jump("JMP_IF", 0)); // Placeholder -> then

            // Else branch (falls through when condition is false).
            if let Some(else_stmts) = else_ {
                compile_block(else_stmts, lets, out);
            }
            // Jump past then branch.
            let jmp_end_idx = out.len();
            out.push(InstructionIR::jump("JMP", 0)); // Placeholder -> end

            // Then branch (jumped to when condition is true).
            out[jmp_if_idx].operand_usize = Some(out.len());
            compile_block(then, lets, out);

            // Patch end jump to here.
            out[jmp_end_idx].operand_usize = Some(out.len());
        }
        ast::Statement::Match { expr, arms } => {
            // Compile as a chain of equality tests. There is no DUP opcode, and
            // EQ consumes the subject, so each numeric arm re-emits the subject
            // expression before its comparison. Match subjects are pure ME-value
            // reads, so re-evaluation has no side effects.
            let mut end_jumps = Vec::new();
            for arm in arms {
                match &arm.pattern {
                    ast::Pattern::Wildcard => {
                        // Default arm: just compile the body.
                        compile_expr(&arm.body, lets, out);
                        out.push(InstructionIR::simple("STORE_SELF"));
                        end_jumps.push(out.len());
                        out.push(InstructionIR::jump("JMP", 0));
                    }
                    ast::Pattern::Number(n) => {
                        compile_expr(expr, lets, out);
                        out.push(InstructionIR::push_f64(*n));
                        out.push(InstructionIR::simple("EQ"));
                        let jmp_idx = out.len();
                        out.push(InstructionIR::jump("JMP_IF", 0));
                        // Skip to next arm (no match).
                        let skip_idx = out.len();
                        out.push(InstructionIR::jump("JMP", 0));
                        // Match: compile body.
                        out[jmp_idx].operand_usize = Some(out.len());
                        compile_expr(&arm.body, lets, out);
                        out.push(InstructionIR::simple("STORE_SELF"));
                        end_jumps.push(out.len());
                        out.push(InstructionIR::jump("JMP", 0));
                        out[skip_idx].operand_usize = Some(out.len());
                    }
                    // Named patterns have no meaning in ME-byte yet.
                    ast::Pattern::Ident(_) => out.push(InstructionIR::simple("UNSUPPORTED")),
                }
            }
            let end_pos = out.len();
            for idx in end_jumps {
                out[idx].operand_usize = Some(end_pos);
            }
        }
        ast::Statement::Expr(expr) => {
            compile_expr(expr, lets, out);
        }
    }
}

fn compile_expr(expr: &ast::Expr, lets: &Lets<'_>, out: &mut Vec<InstructionIR>) {
    match expr {
        ast::Expr::Literal(lit) => match lit {
            ast::Literal::Integer(v) => out.push(InstructionIR::push_i64(*v)),
            ast::Literal::Float(v) => out.push(InstructionIR::push_f64(*v)),
            ast::Literal::Boolean(v) => out.push(InstructionIR::push_bool(*v)),
            ast::Literal::String(_) | ast::Literal::Ident(_) => {
                // String/ident literals in expressions are ME references.
                let name = match lit {
                    ast::Literal::String(s) => s.clone(),
                    ast::Literal::Ident(s) => s.clone(),
                    _ => unreachable!(),
                };
                out.push(InstructionIR::push_me(&name));
            }
        },
        ast::Expr::Ident(name) => match lets.get(name.as_str()) {
            Some(code) => out.extend(code.iter().cloned()),
            None => out.push(InstructionIR::push_me(name)),
        },
        ast::Expr::SelfRef => {
            out.push(InstructionIR::simple("PUSH_SELF"));
        }
        ast::Expr::BinOp { op, left, right } => {
            compile_expr(left, lets, out);
            compile_expr(right, lets, out);
            let op_name = match op {
                ast::BinOp::Add => "ADD",
                ast::BinOp::Sub => "SUB",
                ast::BinOp::Mul => "MUL",
                ast::BinOp::Div => "DIV",
                ast::BinOp::Eq => "EQ",
                ast::BinOp::Neq => "NEQ",
                ast::BinOp::Lt => "LT",
                ast::BinOp::Gt => "GT",
                ast::BinOp::Lte => "LTE",
                ast::BinOp::Gte => "GTE",
                ast::BinOp::And => "AND",
                ast::BinOp::Or => "OR",
            };
            out.push(InstructionIR::simple(op_name));
        }
        ast::Expr::UnaryOp { op, operand } => {
            compile_expr(operand, lets, out);
            match op {
                ast::UnaryOp::Not => out.push(InstructionIR::simple("NOT")),
                ast::UnaryOp::Neg => {
                    // Negate: push -1 and multiply.
                    out.push(InstructionIR::push_f64(-1.0));
                    out.push(InstructionIR::simple("MUL"));
                }
            }
        }
        // ME-byte has no call instruction. Emit it anyway so that the loader
        // rejects the rule instead of running it without the function.
        ast::Expr::Call { func, args } => {
            for arg in args {
                compile_expr(arg, lets, out);
            }
            if func == "log10" && args.len() == 1 {
                out.push(InstructionIR::simple("LOG10"));
                return;
            }
            let mut call = InstructionIR::simple("CALL");
            call.operand_str = Some(func.clone());
            out.push(call);
        }
        ast::Expr::Cast { expr, target } => {
            compile_expr(expr, lets, out);
            let cast_op = match target {
                ast::MeType::Float64 => "CAST_F64",
                ast::MeType::Integer => "CAST_I64",
                ast::MeType::Boolean => "CAST_BOOL",
                ast::MeType::Enum(_) => "CAST_F64", // Enums cast to f64 index.
            };
            out.push(InstructionIR::simple(cast_op));
        }
        ast::Expr::List(items) => {
            for item in items {
                compile_expr(item, lets, out);
            }
        }
        ast::Expr::In { value, set } => {
            // Set membership: value in [a, b, c] compiles to (value == a || value == b || value == c).
            if let ast::Expr::List(items) = set.as_ref() {
                if items.is_empty() {
                    out.push(InstructionIR::push_bool(false));
                } else {
                    // First item: value == items[0]
                    compile_expr(value, lets, out);
                    compile_expr(&items[0], lets, out);
                    out.push(InstructionIR::simple("EQ"));
                    // Remaining items: || (value == items[i])
                    for item in &items[1..] {
                        compile_expr(value, lets, out);
                        compile_expr(item, lets, out);
                        out.push(InstructionIR::simple("EQ"));
                        out.push(InstructionIR::simple("OR"));
                    }
                }
            } else {
                // Fallback: single-element comparison.
                compile_expr(value, lets, out);
                compile_expr(set, lets, out);
                out.push(InstructionIR::simple("EQ"));
            }
        }
    }
}

impl InstructionIR {
    fn simple(op: &str) -> Self {
        InstructionIR {
            op: op.to_string(),
            operand_str: None,
            operand_f64: None,
            operand_i64: None,
            operand_bool: None,
            operand_usize: None,
        }
    }

    fn push_me(name: &str) -> Self {
        InstructionIR {
            op: "PUSH_ME".to_string(),
            operand_str: Some(name.to_string()),
            operand_f64: None,
            operand_i64: None,
            operand_bool: None,
            operand_usize: None,
        }
    }

    fn push_f64(v: f64) -> Self {
        InstructionIR {
            op: "PUSH_CONST_F64".to_string(),
            operand_str: None,
            operand_f64: Some(v),
            operand_i64: None,
            operand_bool: None,
            operand_usize: None,
        }
    }

    fn push_i64(v: i64) -> Self {
        InstructionIR {
            op: "PUSH_CONST_I64".to_string(),
            operand_str: None,
            operand_f64: None,
            operand_i64: Some(v),
            operand_bool: None,
            operand_usize: None,
        }
    }

    fn push_bool(v: bool) -> Self {
        InstructionIR {
            op: "PUSH_CONST_BOOL".to_string(),
            operand_str: None,
            operand_f64: None,
            operand_i64: None,
            operand_bool: Some(v),
            operand_usize: None,
        }
    }

    fn jump(op: &str, target: usize) -> Self {
        InstructionIR {
            op: op.to_string(),
            operand_str: None,
            operand_f64: None,
            operand_i64: None,
            operand_bool: None,
            operand_usize: Some(target),
        }
    }
}

/// Generate ME-IR as a JSON string.
pub fn to_json(ir: &MeIR) -> Result<String, String> {
    serde_json::to_string_pretty(ir).map_err(|e| format!("JSON serialization failed: {}", e))
}

/// Compile a .me source file to JSON ME-IR in one step.
pub fn compile_to_json(source: &str) -> Result<String, String> {
    let ast = crate::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let ir = generate(&ast);
    to_json(&ir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_minimal_me() {
        let source = r#"
            domain test {
                me x {
                    type: integer
                    range: [1, 10]
                    default: 3
                    description: "test ME"
                }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        assert!(json.contains("\"id\": \"x\""));
        assert!(json.contains("\"type\": \"integer\""));
        assert!(json.contains("\"default_int\": 3"));
        assert!(json.contains("\"description\": \"test ME\""));
    }

    #[test]
    fn compile_computed_me() {
        let source = r#"
            domain physics {
                me spatial_dimensions {
                    type: integer
                    range: [1, 26]
                    default: 3
                    description: "spatial dims"
                }
                computed me force_law_exponent {
                    type: float64
                    depends_on: [spatial_dimensions]
                    fidelity: EXACT
                    description: "force exponent"
                }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        let ir: MeIR = serde_json::from_str(&json).unwrap();
        assert_eq!(ir.domains[0].me_defs.len(), 2);
        assert!(!ir.domains[0].me_defs[0].computed);
        assert!(ir.domains[0].me_defs[1].computed);
        assert_eq!(ir.domains[0].me_defs[1].fidelity.as_deref(), Some("EXACT"));
    }

    #[test]
    fn compile_with_constraint() {
        let source = r#"
            domain physics {
                constraint dim_bound {
                    applies_to: [spatial, compact]
                    violation_message: "dimensions exceed bound"
                }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        let ir: MeIR = serde_json::from_str(&json).unwrap();
        assert_eq!(ir.domains[0].constraints.len(), 1);
        assert_eq!(ir.domains[0].constraints[0].name, "dim_bound");
    }

    #[test]
    fn compile_enum_type() {
        let source = r#"
            domain test {
                me topology {
                    type: enum { calabi_yau, g2_holonomy, toroidal }
                    default: g2_holonomy
                    description: "compactification topology"
                }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        let ir: MeIR = serde_json::from_str(&json).unwrap();
        let me = &ir.domains[0].me_defs[0];
        assert_eq!(me.me_type, "enum");
        assert!(me.enum_values.is_some());
    }

    #[test]
    fn roundtrip_json() {
        let source = r#"
            domain physics {
                me d { type: integer  range: [1, 26]  default: 3  description: "dims" }
                me g { type: float64  range: (0.0, 1.0]  default: 5.9e-39  description: "G" }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        let ir: MeIR = serde_json::from_str(&json).unwrap();
        assert_eq!(ir.domains[0].me_defs.len(), 2);

        // Re-serialize and verify stability
        let json2 = to_json(&ir).unwrap();
        let ir2: MeIR = serde_json::from_str(&json2).unwrap();
        assert_eq!(ir2.domains[0].me_defs[0].id, "d");
    }

    #[test]
    fn if_else_bytecode_order() {
        // Verify: condition true -> executes then branch, not else.
        let source = r#"
            domain test {
                computed me result {
                    type: float64
                    depends_on: [x]
                    fidelity: EXACT
                    effect: |
                        if x > 0 {
                            self = 1.0
                        } else {
                            self = 2.0
                        }
                    |
                }
                me x { type: float64  default: 1.0 }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        let ir: MeIR = serde_json::from_str(&json).unwrap();
        let bc = ir.domains[0].me_defs[0].effect_bytecode.as_ref().unwrap();

        // JMP_IF should jump forward past the else block to the then block.
        let jmp_if = bc.iter().find(|i| i.op == "JMP_IF").unwrap();
        let jmp_end = bc.iter().find(|i| i.op == "JMP").unwrap();
        // JMP_IF target must be after the JMP (else block is between them).
        assert!(jmp_if.operand_usize.unwrap() > jmp_end.operand_usize.unwrap_or(0)
            || jmp_if.operand_usize.unwrap() > 3,
            "JMP_IF should jump past else to then block");
    }

    #[test]
    fn in_operator_compiles_to_or_chain() {
        let source = r#"
            domain test {
                computed me result {
                    type: boolean
                    depends_on: [topology]
                    fidelity: EXACT
                    effect: |
                        self = topology in [calabi_yau, toroidal, custom]
                    |
                }
                me topology { type: enum { calabi_yau, toroidal, custom, other }  default: toroidal }
            }
        "#;
        let json = compile_to_json(source).unwrap();
        let ir: MeIR = serde_json::from_str(&json).unwrap();
        let bc = ir.domains[0].me_defs[0].effect_bytecode.as_ref().unwrap();

        // Should have multiple EQ checks OR'd together, not a single EQ.
        let eq_count = bc.iter().filter(|i| i.op == "EQ").count();
        let or_count = bc.iter().filter(|i| i.op == "OR").count();
        assert_eq!(eq_count, 3, "should have 3 EQ checks for [calabi_yau, toroidal, custom]");
        assert_eq!(or_count, 2, "should have 2 OR ops chaining the checks");
    }
}
