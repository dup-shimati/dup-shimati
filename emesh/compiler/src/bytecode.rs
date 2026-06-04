//! # ME-byte - Stack-Based Bytecode for Effect Functions
//!
//! Effect functions in Emesh compile to ME-byte: a minimal stack-based
//! bytecode that the Go ME engine interprets at evaluation time.
//!
//! ## Design Constraints
//!
//! - No loops, no recursion: guarantees termination.
//! - No heap allocation: fixed-size stack.
//! - Pure computation: reads ME values, writes self.
//! - Deterministic: same inputs always produce same output.
//!
//! ## Instruction Set
//!
//! | Op    | Byte | Stack Effect       | Description              |
//! |-------|------|--------------------|--------------------------|
//! | PUSH_ME    | 0x01 | -> value      | Push ME value by ID      |
//! | PUSH_CONST | 0x02 | -> value      | Push literal constant    |
//! | PUSH_SELF  | 0x03 | -> value      | Push current self value  |
//! | ADD        | 0x10 | a b -> (a+b)  | Float64 addition         |
//! | SUB        | 0x11 | a b -> (a-b)  | Float64 subtraction      |
//! | MUL        | 0x12 | a b -> (a*b)  | Float64 multiplication   |
//! | DIV        | 0x13 | a b -> (a/b)  | Float64 division         |
//! | EQ         | 0x20 | a b -> bool   | Equality                 |
//! | NEQ        | 0x21 | a b -> bool   | Inequality               |
//! | LT         | 0x22 | a b -> bool   | Less than                |
//! | GT         | 0x23 | a b -> bool   | Greater than             |
//! | LTE        | 0x24 | a b -> bool   | Less or equal            |
//! | GTE        | 0x25 | a b -> bool   | Greater or equal         |
//! | AND        | 0x30 | a b -> bool   | Logical AND              |
//! | OR         | 0x31 | a b -> bool   | Logical OR               |
//! | NOT        | 0x32 | a -> bool     | Logical NOT              |
//! | CAST_F64   | 0x40 | a -> f64      | Cast to float64          |
//! | CAST_I64   | 0x41 | a -> i64      | Cast to integer          |
//! | CAST_BOOL  | 0x42 | a -> bool     | Cast to boolean          |
//! | STORE_SELF | 0x50 | a ->          | Pop and store as self    |
//! | JMP_IF     | 0x60 | cond ->       | Jump if true (offset)    |
//! | JMP        | 0x61 |               | Unconditional jump       |
//! | HALT       | 0xFF |               | Stop execution           |

use serde::{Serialize, Deserialize};

/// A single bytecode instruction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Instruction {
    /// Push the current value of a ME onto the stack.
    PushMe(String),
    /// Push a constant float64 onto the stack.
    PushConstF64(f64),
    /// Push a constant integer onto the stack.
    PushConstI64(i64),
    /// Push a constant boolean onto the stack.
    PushConstBool(bool),
    /// Push the current self value.
    PushSelf,

    /// Float64 addition.
    Add,
    /// Float64 subtraction.
    Sub,
    /// Float64 multiplication.
    Mul,
    /// Float64 division.
    Div,

    /// Equality comparison.
    Eq,
    /// Inequality comparison.
    Neq,
    /// Less-than comparison.
    Lt,
    /// Greater-than comparison.
    Gt,
    /// Less-than-or-equal comparison.
    Lte,
    /// Greater-than-or-equal comparison.
    Gte,

    /// Logical AND.
    And,
    /// Logical OR.
    Or,
    /// Logical NOT.
    Not,

    /// Cast to float64.
    CastF64,
    /// Cast to integer.
    CastI64,
    /// Cast to boolean.
    CastBool,

    /// Pop top of stack and store as this ME's value.
    StoreSelf,

    /// Conditional jump: pop bool, jump if true.
    JmpIf(usize),
    /// Unconditional jump.
    Jmp(usize),

    /// Stop execution.
    Halt,
}

/// A compiled effect function.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledEffect {
    /// The ME this effect computes.
    pub target_me: String,
    /// The bytecode instructions.
    pub instructions: Vec<Instruction>,
    /// ME IDs referenced by PushMe instructions (for dependency tracking).
    pub dependencies: Vec<String>,
}

/// Stack value in the ME-byte VM.
#[derive(Debug, Clone)]
pub enum StackValue {
    /// 64-bit floating point value.
    F64(f64),
    /// 64-bit signed integer value.
    I64(i64),
    /// Boolean value.
    Bool(bool),
}

impl StackValue {
    /// Convert to f64 for arithmetic.
    pub fn as_f64(&self) -> f64 {
        match self {
            Self::F64(v) => *v,
            Self::I64(v) => *v as f64,
            Self::Bool(v) => if *v { 1.0 } else { 0.0 },
        }
    }

    /// Convert to i64.
    pub fn as_i64(&self) -> i64 {
        match self {
            Self::F64(v) => *v as i64,
            Self::I64(v) => *v,
            Self::Bool(v) => if *v { 1 } else { 0 },
        }
    }

    /// Convert to bool.
    pub fn as_bool(&self) -> bool {
        match self {
            Self::F64(v) => *v != 0.0,
            Self::I64(v) => *v != 0,
            Self::Bool(v) => *v,
        }
    }
}

/// Maximum stack depth (prevents runaway).
const MAX_STACK: usize = 256;
/// Maximum instruction count per execution (prevents infinite loops via JMP).
const MAX_INSTRUCTIONS: usize = 10_000;

/// VM execution error.
#[derive(Debug, thiserror::Error)]
pub enum VmError {
    /// Stack exceeded maximum depth.
    #[error("stack overflow (max {MAX_STACK})")]
    StackOverflow,
    /// Attempted to pop from empty stack.
    #[error("stack underflow")]
    StackUnderflow,
    /// Executed more instructions than the safety limit.
    #[error("instruction limit exceeded (max {MAX_INSTRUCTIONS})")]
    InstructionLimit,
    /// Attempted to divide by zero.
    #[error("division by zero")]
    DivisionByZero,
    /// Referenced a ME that does not exist.
    #[error("unknown ME: {0}")]
    UnknownMe(String),
    /// No STORE_SELF instruction was executed.
    #[error("no STORE_SELF executed")]
    NoResult,
    /// Jump target is beyond instruction bounds.
    #[error("invalid jump target: {0}")]
    InvalidJump(usize),
}

/// Result of executing a compiled effect.
pub struct ExecResult {
    /// The computed value.
    pub value: StackValue,
    /// Number of instructions executed.
    pub instructions_executed: usize,
}

/// Execute a compiled effect function.
///
/// `me_values` provides the current values of all ME that this
/// effect depends on. The result is the computed value for `self`.
pub fn execute(
    effect: &CompiledEffect,
    me_values: &std::collections::BTreeMap<String, StackValue>,
) -> Result<ExecResult, VmError> {
    let mut stack: Vec<StackValue> = Vec::with_capacity(32);
    let mut result: Option<StackValue> = None;
    let mut pc: usize = 0;
    let mut count: usize = 0;

    while pc < effect.instructions.len() {
        count += 1;
        if count > MAX_INSTRUCTIONS {
            return Err(VmError::InstructionLimit);
        }

        match &effect.instructions[pc] {
            Instruction::PushMe(id) => {
                let val = me_values.get(id)
                    .ok_or_else(|| VmError::UnknownMe(id.clone()))?;
                push(&mut stack, val.clone())?;
            }
            Instruction::PushConstF64(v) => push(&mut stack, StackValue::F64(*v))?,
            Instruction::PushConstI64(v) => push(&mut stack, StackValue::I64(*v))?,
            Instruction::PushConstBool(v) => push(&mut stack, StackValue::Bool(*v))?,
            Instruction::PushSelf => {
                let val = result.clone().unwrap_or(StackValue::F64(0.0));
                push(&mut stack, val)?;
            }

            Instruction::Add => bin_op(&mut stack, |a, b| StackValue::F64(a.as_f64() + b.as_f64()))?,
            Instruction::Sub => bin_op(&mut stack, |a, b| StackValue::F64(a.as_f64() - b.as_f64()))?,
            Instruction::Mul => bin_op(&mut stack, |a, b| StackValue::F64(a.as_f64() * b.as_f64()))?,
            Instruction::Div => {
                let b = pop(&mut stack)?;
                let a = pop(&mut stack)?;
                let bv = b.as_f64();
                if bv == 0.0 {
                    return Err(VmError::DivisionByZero);
                }
                push(&mut stack, StackValue::F64(a.as_f64() / bv))?;
            }

            Instruction::Eq => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_f64() == b.as_f64()))?,
            Instruction::Neq => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_f64() != b.as_f64()))?,
            Instruction::Lt => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_f64() < b.as_f64()))?,
            Instruction::Gt => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_f64() > b.as_f64()))?,
            Instruction::Lte => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_f64() <= b.as_f64()))?,
            Instruction::Gte => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_f64() >= b.as_f64()))?,

            Instruction::And => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_bool() && b.as_bool()))?,
            Instruction::Or => bin_op(&mut stack, |a, b| StackValue::Bool(a.as_bool() || b.as_bool()))?,
            Instruction::Not => {
                let a = pop(&mut stack)?;
                push(&mut stack, StackValue::Bool(!a.as_bool()))?;
            }

            Instruction::CastF64 => {
                let a = pop(&mut stack)?;
                push(&mut stack, StackValue::F64(a.as_f64()))?;
            }
            Instruction::CastI64 => {
                let a = pop(&mut stack)?;
                push(&mut stack, StackValue::I64(a.as_i64()))?;
            }
            Instruction::CastBool => {
                let a = pop(&mut stack)?;
                push(&mut stack, StackValue::Bool(a.as_bool()))?;
            }

            Instruction::StoreSelf => {
                result = Some(pop(&mut stack)?);
            }

            Instruction::JmpIf(target) => {
                let cond = pop(&mut stack)?;
                if cond.as_bool() {
                    if *target >= effect.instructions.len() {
                        return Err(VmError::InvalidJump(*target));
                    }
                    pc = *target;
                    continue; // Skip pc increment
                }
            }
            Instruction::Jmp(target) => {
                if *target >= effect.instructions.len() {
                    return Err(VmError::InvalidJump(*target));
                }
                pc = *target;
                continue;
            }

            Instruction::Halt => break,
        }

        pc += 1;
    }

    match result {
        Some(val) => Ok(ExecResult { value: val, instructions_executed: count }),
        None => Err(VmError::NoResult),
    }
}

fn push(stack: &mut Vec<StackValue>, val: StackValue) -> Result<(), VmError> {
    if stack.len() >= MAX_STACK {
        return Err(VmError::StackOverflow);
    }
    stack.push(val);
    Ok(())
}

fn pop(stack: &mut Vec<StackValue>) -> Result<StackValue, VmError> {
    stack.pop().ok_or(VmError::StackUnderflow)
}

fn bin_op(
    stack: &mut Vec<StackValue>,
    op: impl FnOnce(StackValue, StackValue) -> StackValue,
) -> Result<(), VmError> {
    let b = pop(stack)?;
    let a = pop(stack)?;
    push(stack, op(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn simple_constant_assignment() {
        // self = 42.0
        let effect = CompiledEffect {
            target_me: "test".into(),
            instructions: vec![
                Instruction::PushConstF64(42.0),
                Instruction::StoreSelf,
                Instruction::Halt,
            ],
            dependencies: vec![],
        };
        let result = execute(&effect, &BTreeMap::new()).unwrap();
        assert_eq!(result.value.as_f64(), 42.0);
    }

    #[test]
    fn me_reference_and_arithmetic() {
        // self = spatial_dimensions - 1
        let effect = CompiledEffect {
            target_me: "force_law_exponent".into(),
            instructions: vec![
                Instruction::PushMe("spatial_dimensions".into()),
                Instruction::CastF64,
                Instruction::PushConstF64(1.0),
                Instruction::Sub,
                Instruction::StoreSelf,
                Instruction::Halt,
            ],
            dependencies: vec!["spatial_dimensions".into()],
        };

        let mut values = BTreeMap::new();
        values.insert("spatial_dimensions".into(), StackValue::I64(3));

        let result = execute(&effect, &values).unwrap();
        assert_eq!(result.value.as_f64(), 2.0);
    }

    #[test]
    fn boolean_comparison() {
        // self = spatial_dimensions <= 3
        let effect = CompiledEffect {
            target_me: "orbital_stability".into(),
            instructions: vec![
                Instruction::PushMe("spatial_dimensions".into()),
                Instruction::CastF64,
                Instruction::PushConstF64(3.0),
                Instruction::Lte,
                Instruction::StoreSelf,
                Instruction::Halt,
            ],
            dependencies: vec!["spatial_dimensions".into()],
        };

        let mut values = BTreeMap::new();
        values.insert("spatial_dimensions".into(), StackValue::I64(3));
        assert!(execute(&effect, &values).unwrap().value.as_bool());

        values.insert("spatial_dimensions".into(), StackValue::I64(5));
        assert!(!execute(&effect, &values).unwrap().value.as_bool());
    }

    #[test]
    fn division_by_zero() {
        let effect = CompiledEffect {
            target_me: "test".into(),
            instructions: vec![
                Instruction::PushConstF64(1.0),
                Instruction::PushConstF64(0.0),
                Instruction::Div,
                Instruction::StoreSelf,
                Instruction::Halt,
            ],
            dependencies: vec![],
        };
        assert!(execute(&effect, &BTreeMap::new()).is_err());
    }

    #[test]
    fn conditional_jump() {
        // if spatial_dimensions == 3 { self = 1.0 } else { self = 0.0 }
        let effect = CompiledEffect {
            target_me: "test".into(),
            instructions: vec![
                // 0: push spatial_dimensions
                Instruction::PushMe("spatial_dimensions".into()),
                // 1: push 3
                Instruction::PushConstI64(3),
                // 2: eq
                Instruction::Eq,
                // 3: jmp_if -> 6 (then branch)
                Instruction::JmpIf(6),
                // 4: else: push 0.0, store, halt
                Instruction::PushConstF64(0.0),
                Instruction::StoreSelf,
                // 6: skip to halt
                // 6: then: push 1.0, store
                Instruction::PushConstF64(1.0),
                Instruction::StoreSelf,
                Instruction::Halt,
            ],
            dependencies: vec!["spatial_dimensions".into()],
        };

        let mut values = BTreeMap::new();
        values.insert("spatial_dimensions".into(), StackValue::I64(3));
        let result = execute(&effect, &values).unwrap();
        assert_eq!(result.value.as_f64(), 1.0);
    }

    #[test]
    fn instruction_limit() {
        // Infinite loop via JMP (no stack growth)
        let effect = CompiledEffect {
            target_me: "test".into(),
            instructions: vec![
                Instruction::Jmp(0), // Loop forever without pushing
            ],
            dependencies: vec![],
        };
        assert!(matches!(
            execute(&effect, &BTreeMap::new()),
            Err(VmError::InstructionLimit)
        ));
    }

    #[test]
    fn stack_overflow() {
        let mut instructions = Vec::new();
        for _ in 0..300 {
            instructions.push(Instruction::PushConstF64(1.0));
        }
        let effect = CompiledEffect {
            target_me: "test".into(),
            instructions,
            dependencies: vec![],
        };
        assert!(matches!(
            execute(&effect, &BTreeMap::new()),
            Err(VmError::StackOverflow)
        ));
    }

    #[test]
    fn thermodynamic_cost_effect() {
        // self = (spatial_dimensions + compact_dimensions) as f64 / 10.0
        let effect = CompiledEffect {
            target_me: "thermodynamic_cost".into(),
            instructions: vec![
                Instruction::PushMe("spatial_dimensions".into()),
                Instruction::PushMe("compact_dimensions".into()),
                Instruction::Add,
                Instruction::CastF64,
                Instruction::PushConstF64(10.0),
                Instruction::Div,
                Instruction::StoreSelf,
                Instruction::Halt,
            ],
            dependencies: vec!["spatial_dimensions".into(), "compact_dimensions".into()],
        };

        let mut values = BTreeMap::new();
        values.insert("spatial_dimensions".into(), StackValue::I64(3));
        values.insert("compact_dimensions".into(), StackValue::I64(7));

        let result = execute(&effect, &values).unwrap();
        assert!((result.value.as_f64() - 1.0).abs() < 0.001);
    }
}

/// End-to-end tests: parse .me source, run it through codegen, convert the IR
/// bytecode to VM instructions, execute, and assert the computed value. These
/// exercise the full pipeline for the effect-block features that the parser and
/// codegen fixes touch (else-if, unary !/-, wildcard and multi-arm match, and
/// operator precedence), which the IR-only tests cannot verify.
#[cfg(test)]
mod roundtrip {
    use super::*;
    use crate::{codegen, parser};
    use std::collections::BTreeMap;

    fn ir_to_instr(i: &codegen::InstructionIR) -> Instruction {
        match i.op.as_str() {
            "PUSH_ME" => Instruction::PushMe(i.operand_str.clone().unwrap()),
            "PUSH_CONST_F64" => Instruction::PushConstF64(i.operand_f64.unwrap()),
            "PUSH_CONST_I64" => Instruction::PushConstI64(i.operand_i64.unwrap()),
            "PUSH_CONST_BOOL" => Instruction::PushConstBool(i.operand_bool.unwrap()),
            "PUSH_SELF" => Instruction::PushSelf,
            "ADD" => Instruction::Add,
            "SUB" => Instruction::Sub,
            "MUL" => Instruction::Mul,
            "DIV" => Instruction::Div,
            "EQ" => Instruction::Eq,
            "NEQ" => Instruction::Neq,
            "LT" => Instruction::Lt,
            "GT" => Instruction::Gt,
            "LTE" => Instruction::Lte,
            "GTE" => Instruction::Gte,
            "AND" => Instruction::And,
            "OR" => Instruction::Or,
            "NOT" => Instruction::Not,
            "CAST_F64" => Instruction::CastF64,
            "CAST_I64" => Instruction::CastI64,
            "CAST_BOOL" => Instruction::CastBool,
            "STORE_SELF" => Instruction::StoreSelf,
            "JMP_IF" => Instruction::JmpIf(i.operand_usize.unwrap()),
            "JMP" => Instruction::Jmp(i.operand_usize.unwrap()),
            "HALT" => Instruction::Halt,
            other => panic!("unknown op {other}"),
        }
    }

    /// Compile `src`, execute the computed ME `me` with `values`, return the result.
    fn run(src: &str, me: &str, values: &[(&str, StackValue)]) -> StackValue {
        let ast = parser::parse(src).expect("parse");
        let ir = codegen::generate(&ast);
        let bc = ir.domains.iter()
            .flat_map(|d| &d.me_defs)
            .find(|m| m.id == me)
            .and_then(|m| m.effect_bytecode.as_ref())
            .expect("effect bytecode");
        let effect = CompiledEffect {
            target_me: me.into(),
            instructions: bc.iter().map(ir_to_instr).collect(),
            dependencies: vec![],
        };
        let mut map = BTreeMap::new();
        for (k, v) in values {
            map.insert((*k).to_string(), v.clone());
        }
        execute(&effect, &map).expect("execute").value
    }

    const ELSE_IF: &str = r#"
        domain t {
            computed me r {
                type: float64
                depends_on: [x]
                fidelity: EXACT
                effect: |
                    if x > 2 { self = 1.0 }
                    else if x > 1 { self = 2.0 }
                    else { self = 3.0 }
                |
            }
            me x { type: float64  default: 0.0 }
        }
    "#;

    #[test]
    fn else_if_chain() {
        assert_eq!(run(ELSE_IF, "r", &[("x", StackValue::F64(3.0))]).as_f64(), 1.0);
        assert_eq!(run(ELSE_IF, "r", &[("x", StackValue::F64(2.0))]).as_f64(), 2.0);
        assert_eq!(run(ELSE_IF, "r", &[("x", StackValue::F64(0.0))]).as_f64(), 3.0);
    }

    #[test]
    fn unary_not() {
        let src = r#"
            domain t {
                computed me r {
                    type: boolean  depends_on: [flag]  fidelity: EXACT
                    effect: | self = !flag |
                }
                me flag { type: boolean  default: false }
            }
        "#;
        assert!(!run(src, "r", &[("flag", StackValue::Bool(true))]).as_bool());
        assert!(run(src, "r", &[("flag", StackValue::Bool(false))]).as_bool());
    }

    #[test]
    fn unary_neg() {
        let src = r#"
            domain t {
                computed me r {
                    type: float64  depends_on: [x]  fidelity: EXACT
                    effect: | self = -x |
                }
                me x { type: float64  default: 0.0 }
            }
        "#;
        assert_eq!(run(src, "r", &[("x", StackValue::F64(5.0))]).as_f64(), -5.0);
    }

    const MATCH: &str = r#"
        domain t {
            computed me r {
                type: float64
                depends_on: [d]
                fidelity: EXACT
                effect: |
                    match d {
                        3 => 1.0,
                        4 => 2.0,
                        _ => 9.0,
                    }
                |
            }
            me d { type: integer  default: 3 }
        }
    "#;

    #[test]
    fn multi_arm_match_and_wildcard() {
        // The second numeric arm previously underflowed the stack.
        assert_eq!(run(MATCH, "r", &[("d", StackValue::I64(3))]).as_f64(), 1.0);
        assert_eq!(run(MATCH, "r", &[("d", StackValue::I64(4))]).as_f64(), 2.0);
        assert_eq!(run(MATCH, "r", &[("d", StackValue::I64(7))]).as_f64(), 9.0);
    }

    const MIXED_PREC: &str = r#"
        domain t {
            computed me r {
                type: float64
                depends_on: [a, b]
                fidelity: EXACT
                effect: |
                    if a == 1 && b == 2 { self = 1.0 } else { self = 0.0 }
                |
            }
            me a { type: integer  default: 0 }
            me b { type: integer  default: 0 }
        }
    "#;

    #[test]
    fn mixed_equality_and_logical_precedence() {
        // Must parse as (a == 1) && (b == 2), not ((a == 1) && b) == 2.
        assert_eq!(
            run(MIXED_PREC, "r", &[("a", StackValue::I64(1)), ("b", StackValue::I64(2))]).as_f64(),
            1.0
        );
        assert_eq!(
            run(MIXED_PREC, "r", &[("a", StackValue::I64(1)), ("b", StackValue::I64(3))]).as_f64(),
            0.0
        );
    }
}
