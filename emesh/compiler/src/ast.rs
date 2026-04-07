//! # AST - Abstract Syntax Tree for Emesh .me files.
//!
//! The AST represents the parsed structure of a .me file before
//! type checking, dependency resolution, and codegen.

use serde::{Serialize, Deserialize};

/// A complete parsed .me file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    /// Top-level domain declarations.
    pub domains: Vec<Domain>,
}

/// A domain declaration containing ME and constraint definitions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    /// Domain name (e.g., "physics").
    pub name: String,
    /// ME definitions in this domain.
    pub me_defs: Vec<MeDef>,
    /// Constraint definitions in this domain.
    pub constraints: Vec<ConstraintDef>,
}

/// A single ME definition (regular or computed).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeDef {
    /// ME identifier name.
    pub name: String,
    /// Whether this is a computed ME (derived from dependencies).
    pub is_computed: bool,
    /// Type expression (integer, float64, boolean, or enum).
    pub me_type: Option<MeType>,
    /// Numeric range bounds.
    pub range: Option<Range>,
    /// Default value literal.
    pub default: Option<Literal>,
    /// IDs of ME this depends on.
    pub depends_on: Vec<String>,
    /// Inline constraint expression.
    pub constraint: Option<Expr>,
    /// Effect block (computation body for computed ME).
    pub effect: Option<EffectBlock>,
    /// Fidelity level for computed ME.
    pub fidelity: Option<Fidelity>,
    /// Human-readable description.
    pub description: Option<String>,
    /// Whether the ME is immutable after first set.
    pub immutable: bool,
    /// ID of ME this definition supersedes.
    pub supersedes: Option<String>,
    /// Migration effect block for schema evolution.
    pub migration: Option<EffectBlock>,
}

/// ME type expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MeType {
    /// Signed 64-bit integer.
    Integer,
    /// 64-bit floating point.
    Float64,
    /// Boolean (true/false).
    Boolean,
    /// Enumeration with named variants.
    Enum(Vec<String>),
}

/// Range bound expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Range {
    /// Lower bound value.
    pub min: f64,
    /// Upper bound value.
    pub max: f64,
    /// Whether the lower bound is inclusive.
    pub min_inclusive: bool,
    /// Whether the upper bound is inclusive.
    pub max_inclusive: bool,
}

/// A literal value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Literal {
    /// Integer literal.
    Integer(i64),
    /// Floating point literal.
    Float(f64),
    /// Boolean literal.
    Boolean(bool),
    /// String literal.
    String(String),
    /// Identifier used as a literal (e.g., enum variant name).
    Ident(String),
}

/// Fidelity level for computed ME.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fidelity {
    /// Analytically exact computation.
    Exact,
    /// Numerical approximation.
    Numerical,
    /// Scaling/dimensional analysis.
    Scaling,
    /// Surrogate model approximation.
    Surrogate,
}

/// An effect block (the code between | ... | delimiters).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectBlock {
    /// Statements within the effect block.
    pub statements: Vec<Statement>,
}

/// A statement within an effect block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Statement {
    /// Local binding: `let name = expr`.
    Let {
        /// Binding name.
        name: String,
        /// Bound expression.
        value: Expr,
    },
    /// Self-assignment: `self = expr`.
    Assign {
        /// Value expression to assign.
        value: Expr,
    },
    /// Conditional: `if cond { then } else { else_ }`.
    If {
        /// Condition expression.
        cond: Expr,
        /// Then-branch statements.
        then: Vec<Statement>,
        /// Optional else-branch statements.
        else_: Option<Vec<Statement>>,
    },
    /// Pattern matching: `match expr { arms }`.
    Match {
        /// Expression to match on.
        expr: Expr,
        /// Match arms.
        arms: Vec<MatchArm>,
    },
    /// Bare expression statement.
    Expr(Expr),
}

/// A match arm: pattern => expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchArm {
    /// The pattern to match against.
    pub pattern: Pattern,
    /// The body expression if the pattern matches.
    pub body: Expr,
}

/// A pattern in a match expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Pattern {
    /// Numeric literal pattern.
    Number(f64),
    /// Wildcard pattern (`_`).
    Wildcard,
    /// Named identifier pattern.
    Ident(String),
}

/// An expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Expr {
    /// Literal value.
    Literal(Literal),
    /// Identifier reference (ME name or local).
    Ident(String),
    /// Self-reference (`self`).
    SelfRef,
    /// Binary operation.
    BinOp {
        /// The operator.
        op: BinOp,
        /// Left operand.
        left: Box<Expr>,
        /// Right operand.
        right: Box<Expr>,
    },
    /// Unary operation.
    UnaryOp {
        /// The operator.
        op: UnaryOp,
        /// Operand expression.
        operand: Box<Expr>,
    },
    /// Function call.
    Call {
        /// Function name.
        func: String,
        /// Argument expressions.
        args: Vec<Expr>,
    },
    /// Type cast expression.
    Cast {
        /// Expression to cast.
        expr: Box<Expr>,
        /// Target type.
        target: MeType,
    },
    /// List literal.
    List(Vec<Expr>),
    /// Set membership test (`value in set`).
    In {
        /// Value to test.
        value: Box<Expr>,
        /// Set to test against.
        set: Box<Expr>,
    },
}

/// Binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinOp {
    /// Addition.
    Add,
    /// Subtraction.
    Sub,
    /// Multiplication.
    Mul,
    /// Division.
    Div,
    /// Equality.
    Eq,
    /// Inequality.
    Neq,
    /// Less than.
    Lt,
    /// Greater than.
    Gt,
    /// Less than or equal.
    Lte,
    /// Greater than or equal.
    Gte,
    /// Logical AND.
    And,
    /// Logical OR.
    Or,
}

/// Unary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnaryOp {
    /// Logical NOT.
    Not,
    /// Arithmetic negation.
    Neg,
}

/// A constraint declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintDef {
    /// Constraint name.
    pub name: String,
    /// ME IDs this constraint applies to.
    pub applies_to: Vec<String>,
    /// Invariant expression (must evaluate to true).
    pub invariant: Option<Expr>,
    /// Error message when the constraint is violated.
    pub violation_message: Option<String>,
}
