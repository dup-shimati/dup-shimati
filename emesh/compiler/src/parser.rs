//! # Parser - PEG to AST Transformation
//!
//! Uses the pest-generated parser from `emesh.pest` to parse `.me`
//! files, then transforms the parse tree into typed AST nodes.
//!
//! ## Usage
//!
//! ```ignore
//! let source = std::fs::read_to_string("physics.me")?;
//! let ast = emesh_compiler::parser::parse(&source)?;
//! ```

use pest::Parser;
use pest_derive::Parser;

use crate::ast;

#[derive(Parser)]
#[grammar = "../../grammar/emesh.pest"]
struct EmeshParser;

/// Parse error type.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    /// PEG parsing failed.
    #[error("parse error: {0}")]
    Pest(String),
    /// Unexpected rule during AST construction.
    #[error("unexpected rule {rule} at {location}")]
    UnexpectedRule {
        /// The pest rule that was unexpected.
        rule: String,
        /// Location description.
        location: String,
    },
    /// Missing required field.
    #[error("missing required field: {field} in {context}")]
    MissingField {
        /// The field name.
        field: String,
        /// The context (e.g., ME name).
        context: String,
    },
}

impl From<pest::error::Error<Rule>> for ParseError {
    fn from(e: pest::error::Error<Rule>) -> Self {
        ParseError::Pest(e.to_string())
    }
}

/// Safely extract the next inner pair, returning ParseError on None.
fn next_inner<'a>(
    pairs: &mut pest::iterators::Pairs<'a, Rule>,
    context: &str,
) -> Result<pest::iterators::Pair<'a, Rule>, ParseError> {
    pairs.next().ok_or_else(|| ParseError::MissingField {
        field: "inner".into(),
        context: context.into(),
    })
}

/// Safely extract the next inner pair from a Pair.
fn first_inner<'a>(
    pair: pest::iterators::Pair<'a, Rule>,
    context: &str,
) -> Result<pest::iterators::Pair<'a, Rule>, ParseError> {
    pair.into_inner().next().ok_or_else(|| ParseError::MissingField {
        field: "child".into(),
        context: context.into(),
    })
}

/// Parse an Emesh `.me` source string into an AST.
pub fn parse(source: &str) -> Result<ast::File, ParseError> {
    let top = EmeshParser::parse(Rule::file, source)?;
    let mut domains = Vec::new();

    // pest returns a top-level `file` pair; descend into its children
    // to find domain_decl entries.
    for top_pair in top {
        let pairs = match top_pair.as_rule() {
            Rule::file => top_pair.into_inner(),
            _ => continue,
        };
        for pair in pairs {
            match pair.as_rule() {
                Rule::domain_decl => {
                    domains.push(parse_domain(pair)?);
                }
                Rule::EOI => {}
                _ => {}
            }
        }
    }

    Ok(ast::File { domains })
}

fn parse_domain(pair: pest::iterators::Pair<Rule>) -> Result<ast::Domain, ParseError> {
    let mut inner = pair.into_inner();
    let name = inner.next()
        .ok_or_else(|| ParseError::MissingField {
            field: "name".into(), context: "domain".into(),
        })?
        .as_str().to_string();

    let mut me_defs = Vec::new();
    let mut constraints = Vec::new();

    for item in inner {
        match item.as_rule() {
            Rule::me_decl => {
                me_defs.push(parse_me_decl(item, false)?);
            }
            Rule::computed_me_decl => {
                me_defs.push(parse_me_decl(item, true)?);
            }
            Rule::constraint_decl => {
                constraints.push(parse_constraint(item)?);
            }
            _ => {}
        }
    }

    Ok(ast::Domain { name, me_defs, constraints })
}

fn parse_me_decl(
    pair: pest::iterators::Pair<Rule>,
    is_computed: bool,
) -> Result<ast::MeDef, ParseError> {
    let mut inner = pair.into_inner();
    let name = inner.next()
        .ok_or_else(|| ParseError::MissingField {
            field: "name".into(), context: "me".into(),
        })?
        .as_str().to_string();

    let mut def = ast::MeDef {
        name: name.clone(),
        is_computed,
        me_type: None,
        range: None,
        default: None,
        depends_on: Vec::new(),
        constraint: None,
        effect: None,
        fidelity: None,
        description: None,
        immutable: false,
        supersedes: None,
        migration: None,
    };

    for field in inner {
        match field.as_rule() {
            Rule::type_field => {
                let type_inner = first_inner(field, "type_field")?;
                def.me_type = Some(parse_type_expr(type_inner)?);
            }
            Rule::range_field => {
                let range_inner = first_inner(field, "range_field")?;
                def.range = Some(parse_range(range_inner)?);
            }
            Rule::default_field => {
                let lit_inner = first_inner(field, "default_field")?;
                def.default = Some(parse_literal(lit_inner));
            }
            Rule::depends_on_field => {
                for ident in field.into_inner() {
                    if ident.as_rule() == Rule::ident || ident.as_rule() == Rule::ident_list {
                        let ident_str = ident.as_str().to_string();
                        for id in ident.into_inner() {
                            def.depends_on.push(id.as_str().to_string());
                        }
                        if def.depends_on.is_empty() {
                            def.depends_on.push(ident_str);
                        }
                    }
                }
            }
            Rule::effect_field => {
                let block = first_inner(field, "effect_field")?;
                def.effect = Some(parse_effect_block(block)?);
            }
            Rule::fidelity_field => {
                let level = first_inner(field, "fidelity_field")?.as_str().to_string();
                def.fidelity = Some(match level.as_str() {
                    "EXACT" => ast::Fidelity::Exact,
                    "NUMERICAL" => ast::Fidelity::Numerical,
                    "SCALING" => ast::Fidelity::Scaling,
                    "SURROGATE" => ast::Fidelity::Surrogate,
                    _ => ast::Fidelity::Scaling,
                });
            }
            Rule::description_field => {
                let s = first_inner(field, "description_field")?.as_str().to_string();
                def.description = Some(s.trim_matches('"').to_string());
            }
            Rule::immutable_field => {
                let b = first_inner(field, "immutable_field")?.as_str().to_string();
                def.immutable = b == "true";
            }
            Rule::supersedes_field => {
                def.supersedes = Some(
                    first_inner(field, "supersedes_field")?.as_str().to_string()
                );
            }
            Rule::constraint_field => {
                def.constraint = Some(parse_expression(
                    first_inner(field, "constraint_field")?
                )?);
            }
            Rule::migration_field => {
                let block = first_inner(field, "migration_field")?;
                def.migration = Some(parse_effect_block(block)?);
            }
            _ => {}
        }
    }

    Ok(def)
}

fn parse_type_expr(pair: pest::iterators::Pair<Rule>) -> Result<ast::MeType, ParseError> {
    let text = pair.as_str().trim();
    if text.starts_with("enum") {
        let mut variants = Vec::new();
        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::ident_list || inner.as_rule() == Rule::ident {
                collect_idents(inner, &mut variants);
            }
        }
        Ok(ast::MeType::Enum(variants))
    } else {
        match text {
            "integer" => Ok(ast::MeType::Integer),
            "float64" => Ok(ast::MeType::Float64),
            "boolean" => Ok(ast::MeType::Boolean),
            _ => Ok(ast::MeType::Float64), // Fallback
        }
    }
}

fn collect_idents(pair: pest::iterators::Pair<Rule>, out: &mut Vec<String>) {
    match pair.as_rule() {
        Rule::ident => {
            out.push(pair.as_str().to_string());
        }
        Rule::ident_list => {
            for inner in pair.into_inner() {
                collect_idents(inner, out);
            }
        }
        _ => {
            for inner in pair.into_inner() {
                collect_idents(inner, out);
            }
        }
    }
}

fn parse_range(pair: pest::iterators::Pair<Rule>) -> Result<ast::Range, ParseError> {
    // If we received range_expr, descend to the specific range variant.
    let pair = if pair.as_rule() == Rule::range_expr {
        first_inner(pair, "range_expr")?
    } else {
        pair
    };
    let rule = pair.as_rule();
    let mut nums = pair.into_inner();
    let min_str = next_inner(&mut nums, "range_min")?.as_str().to_string();
    let max_str = next_inner(&mut nums, "range_max")?.as_str().to_string();
    let min: f64 = min_str.parse().map_err(|_| ParseError::MissingField {
        field: format!("range_min (invalid number: '{}')", min_str),
        context: "range".into(),
    })?;
    let max: f64 = max_str.parse().map_err(|_| ParseError::MissingField {
        field: format!("range_max (invalid number: '{}')", max_str),
        context: "range".into(),
    })?;

    let (min_inc, max_inc) = match rule {
        Rule::range_inclusive => (true, true),
        Rule::range_exclusive_min => (false, true),
        Rule::range_exclusive_max => (true, false),
        Rule::range_both_exclusive => (false, false),
        _ => (true, true),
    };

    Ok(ast::Range {
        min, max,
        min_inclusive: min_inc,
        max_inclusive: max_inc,
    })
}

fn parse_literal(pair: pest::iterators::Pair<Rule>) -> ast::Literal {
    let inner = match pair.into_inner().next() {
        Some(p) => p,
        None => return ast::Literal::String(String::new()),
    };
    let text = inner.as_str();
    match inner.as_rule() {
        Rule::number => {
            if text.contains('.') || text.contains('e') || text.contains('E') {
                ast::Literal::Float(text.parse().expect("grammar-validated float"))
            } else {
                ast::Literal::Integer(text.parse().expect("grammar-validated integer"))
            }
        }
        Rule::bool_lit => ast::Literal::Boolean(text == "true"),
        Rule::string_lit => ast::Literal::String(text.trim_matches('"').to_string()),
        Rule::ident => ast::Literal::Ident(text.to_string()),
        _ => ast::Literal::String(text.to_string()),
    }
}

fn parse_effect_block(
    pair: pest::iterators::Pair<Rule>,
) -> Result<ast::EffectBlock, ParseError> {
    let mut statements = Vec::new();
    for stmt in pair.into_inner() {
        if stmt.as_rule() == Rule::statement {
            statements.push(parse_statement(stmt)?);
        }
    }
    Ok(ast::EffectBlock { statements })
}

fn parse_statement(pair: pest::iterators::Pair<'_, Rule>) -> Result<ast::Statement, ParseError> {
    let inner = first_inner(pair, "statement")?;
    match inner.as_rule() {
        Rule::let_statement => {
            let mut parts = inner.into_inner();
            let name = next_inner(&mut parts, "let_name")?.as_str().to_string();
            let expr = parse_expression(next_inner(&mut parts, "let_expr")?)?;
            Ok(ast::Statement::Let { name, value: expr })
        }
        Rule::assignment => {
            let expr = parse_expression(first_inner(inner, "assignment")?)?;
            Ok(ast::Statement::Assign { value: expr })
        }
        Rule::if_statement => {
            let mut parts = inner.into_inner();
            let cond = parse_expression(next_inner(&mut parts, "if_cond")?)?;

            // Parse then_block.
            let then_block = next_inner(&mut parts, "then_block")?;
            let mut then_stmts = Vec::new();
            for stmt in then_block.into_inner() {
                if stmt.as_rule() == Rule::statement {
                    then_stmts.push(parse_statement(stmt)?);
                }
            }

            // Parse optional else_block.
            let else_stmts = if let Some(else_block) = parts.next() {
                let mut stmts = Vec::new();
                for stmt in else_block.into_inner() {
                    if stmt.as_rule() == Rule::statement {
                        stmts.push(parse_statement(stmt)?);
                    }
                }
                Some(stmts)
            } else {
                None
            };

            Ok(ast::Statement::If {
                cond,
                then: then_stmts,
                else_: else_stmts,
            })
        }
        Rule::match_statement => {
            let mut parts = inner.into_inner();
            let expr = parse_expression(next_inner(&mut parts, "match_expr")?)?;
            let mut arms = Vec::new();
            for arm_pair in parts {
                if arm_pair.as_rule() == Rule::match_arm {
                    let mut arm_inner = arm_pair.into_inner();
                    let pattern_pair = next_inner(&mut arm_inner, "pattern")?;
                    let pattern = parse_pattern(pattern_pair)?;
                    let body = parse_expression(next_inner(&mut arm_inner, "match_body")?)?;
                    arms.push(ast::MatchArm { pattern, body });
                }
            }
            Ok(ast::Statement::Match { expr, arms })
        }
        Rule::expression_stmt | Rule::expression => {
            let expr = parse_expression(inner)?;
            Ok(ast::Statement::Expr(expr))
        }
        _ => {
            // Fallback: treat as expression.
            let expr = parse_expression(inner)?;
            Ok(ast::Statement::Expr(expr))
        }
    }
}

fn parse_expression(pair: pest::iterators::Pair<Rule>) -> Result<ast::Expr, ParseError> {
    // Walk into the expression hierarchy.
    match pair.as_rule() {
        Rule::expression | Rule::comparison | Rule::addition
        | Rule::multiplication => {
            let mut inner: Vec<_> = pair.into_inner().collect();
            if inner.len() == 1 {
                return parse_expression(inner.remove(0));
            }
            // Binary operation chain: operand op operand op operand...
            if inner.len() >= 3 {
                let mut result = parse_expression(inner.remove(0))?;
                while inner.len() >= 2 {
                    let op_pair = inner.remove(0);
                    let right = parse_expression(inner.remove(0))?;
                    if op_pair.as_str() == "in" {
                        result = ast::Expr::In {
                            value: Box::new(result),
                            set: Box::new(right),
                        };
                    } else {
                        let op = parse_binop(op_pair.as_str());
                        result = ast::Expr::BinOp {
                            op,
                            left: Box::new(result),
                            right: Box::new(right),
                        };
                    }
                }
                return Ok(result);
            }
            // Should not happen for non-unary rules, but handle gracefully.
            if inner.len() == 2 {
                let op_pair = inner.remove(0);
                let right = parse_expression(inner.remove(0))?;
                let op = parse_binop(op_pair.as_str());
                return Ok(ast::Expr::BinOp {
                    op,
                    left: Box::new(ast::Expr::Literal(ast::Literal::Integer(0))),
                    right: Box::new(right),
                });
            }
            Err(ParseError::UnexpectedRule {
                rule: "expression".into(),
                location: "empty inner".into(),
            })
        }
        Rule::unary => {
            let mut inner: Vec<_> = pair.into_inner().collect();
            if inner.len() == 1 {
                let first = inner.remove(0);
                // Check if the sole child is primary with a cast postfix.
                return parse_expression(first);
            }
            // Check for cast postfix: primary ~ type_name
            if inner.len() == 2 && inner[1].as_rule() == Rule::type_name {
                let expr = parse_expression(inner.remove(0))?;
                let target_str = inner[0].as_str();
                let target = match target_str {
                    "integer" => ast::MeType::Integer,
                    "float64" => ast::MeType::Float64,
                    "boolean" => ast::MeType::Boolean,
                    _ => ast::MeType::Float64,
                };
                return Ok(ast::Expr::Cast {
                    expr: Box::new(expr),
                    target,
                });
            }
            // Unary operator: op operand
            if inner.len() == 2 {
                let op_str = inner[0].as_str();
                let operand = parse_expression(inner.remove(1))?;
                let op = if op_str == "!" {
                    ast::UnaryOp::Not
                } else {
                    ast::UnaryOp::Neg
                };
                return Ok(ast::Expr::UnaryOp {
                    op,
                    operand: Box::new(operand),
                });
            }
            Err(ParseError::UnexpectedRule {
                rule: "unary".into(),
                location: "unexpected inner count".into(),
            })
        }
        Rule::primary => {
            match pair.into_inner().next() {
                Some(inner) => {
                    if inner.as_rule() == Rule::ident_list {
                        // List literal: [a, b, c] parsed as ident_list inside primary.
                        let mut items = Vec::new();
                        collect_idents(inner, &mut items);
                        Ok(ast::Expr::List(items.into_iter().map(|s| ast::Expr::Ident(s)).collect()))
                    } else {
                        parse_expression(inner)
                    }
                }
                None => {
                    // Bare primary with no children (e.g., "self" keyword).
                    Ok(ast::Expr::SelfRef)
                }
            }
        }
        Rule::number => {
            let text = pair.as_str();
            if text.contains('.') || text.contains('e') || text.contains('E') {
                Ok(ast::Expr::Literal(ast::Literal::Float(
                    text.parse().unwrap_or(0.0),
                )))
            } else {
                Ok(ast::Expr::Literal(ast::Literal::Integer(
                    text.parse().unwrap_or(0),
                )))
            }
        }
        Rule::bool_lit => {
            Ok(ast::Expr::Literal(ast::Literal::Boolean(pair.as_str() == "true")))
        }
        Rule::string_lit => {
            let s = pair.as_str().trim_matches('"');
            Ok(ast::Expr::Literal(ast::Literal::String(s.to_string())))
        }
        Rule::func_call => {
            let mut parts = pair.into_inner();
            let func = next_inner(&mut parts, "func_name")?.as_str().to_string();
            let mut args = Vec::new();
            // Remaining pairs are the arg_list expressions.
            for arg in parts {
                match arg.as_rule() {
                    Rule::expression | Rule::comparison | Rule::addition
                    | Rule::multiplication | Rule::unary | Rule::primary
                    | Rule::number | Rule::bool_lit | Rule::string_lit | Rule::ident => {
                        args.push(parse_expression(arg)?);
                    }
                    Rule::arg_list => {
                        for inner_arg in arg.into_inner() {
                            args.push(parse_expression(inner_arg)?);
                        }
                    }
                    _ => {}
                }
            }
            Ok(ast::Expr::Call { func, args })
        }
        Rule::type_name => {
            // This shouldn't appear standalone, handled as postfix in unary.
            Ok(ast::Expr::Literal(ast::Literal::String(pair.as_str().to_string())))
        }
        Rule::ident => {
            let name = pair.as_str().to_string();
            if name == "self" {
                Ok(ast::Expr::SelfRef)
            } else {
                Ok(ast::Expr::Ident(name))
            }
        }
        _ => {
            // Generic fallback: try to read as identifier.
            Ok(ast::Expr::Literal(ast::Literal::String(
                pair.as_str().to_string(),
            )))
        }
    }
}

fn parse_pattern(pair: pest::iterators::Pair<Rule>) -> Result<ast::Pattern, ParseError> {
    let inner = first_inner(pair, "pattern")?;
    match inner.as_rule() {
        Rule::number => {
            let v: f64 = inner.as_str().parse().unwrap_or(0.0);
            Ok(ast::Pattern::Number(v))
        }
        Rule::ident => {
            let s = inner.as_str();
            if s == "_" {
                Ok(ast::Pattern::Wildcard)
            } else {
                Ok(ast::Pattern::Ident(s.to_string()))
            }
        }
        _ => {
            let s = inner.as_str();
            if s == "_" {
                Ok(ast::Pattern::Wildcard)
            } else {
                Ok(ast::Pattern::Ident(s.to_string()))
            }
        }
    }
}

fn parse_binop(op: &str) -> ast::BinOp {
    match op {
        "+" => ast::BinOp::Add,
        "-" => ast::BinOp::Sub,
        "*" => ast::BinOp::Mul,
        "/" => ast::BinOp::Div,
        "==" => ast::BinOp::Eq,
        "!=" => ast::BinOp::Neq,
        "<" => ast::BinOp::Lt,
        ">" => ast::BinOp::Gt,
        "<=" => ast::BinOp::Lte,
        ">=" => ast::BinOp::Gte,
        "&&" => ast::BinOp::And,
        "||" => ast::BinOp::Or,
        _ => ast::BinOp::Eq, // Fallback
    }
}

fn parse_constraint(
    pair: pest::iterators::Pair<Rule>,
) -> Result<ast::ConstraintDef, ParseError> {
    let mut inner = pair.into_inner();
    let name = next_inner(&mut inner, "constraint_name")?.as_str().to_string();

    let mut def = ast::ConstraintDef {
        name,
        applies_to: Vec::new(),
        invariant: None,
        violation_message: None,
    };

    for field in inner {
        match field.as_rule() {
            Rule::applies_to_field => {
                for ident in field.into_inner() {
                    collect_idents(ident, &mut def.applies_to);
                }
            }
            Rule::invariant_field => {
                def.invariant = Some(parse_expression(
                    first_inner(field, "invariant")?,
                )?);
            }
            Rule::violation_msg_field => {
                let s = first_inner(field, "violation_msg")?.as_str().to_string();
                def.violation_message = Some(s.trim_matches('"').to_string());
            }
            _ => {}
        }
    }

    Ok(def)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_domain() {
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
        let file = parse(source).unwrap();
        assert_eq!(file.domains.len(), 1);
        assert_eq!(file.domains[0].name, "test");
        assert_eq!(file.domains[0].me_defs.len(), 1);
        assert_eq!(file.domains[0].me_defs[0].name, "x");
        assert!(!file.domains[0].me_defs[0].is_computed);
    }

    #[test]
    fn parse_computed_me() {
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
        let file = parse(source).unwrap();
        let defs = &file.domains[0].me_defs;
        assert_eq!(defs.len(), 2);
        assert!(!defs[0].is_computed);
        assert!(defs[1].is_computed);
        assert_eq!(defs[1].fidelity, Some(ast::Fidelity::Exact));
    }

    #[test]
    fn parse_constraint() {
        let source = r#"
            domain physics {
                constraint bound {
                    applies_to: [a, b]
                    invariant: a + b <= 26
                    violation_message: "exceeds bound"
                }
            }
        "#;
        let file = parse(source).unwrap();
        assert_eq!(file.domains[0].constraints.len(), 1);
        let c = &file.domains[0].constraints[0];
        assert_eq!(c.name, "bound");
        assert!(c.violation_message.as_deref() == Some("exceeds bound"));
    }

    #[test]
    fn parse_enum_type() {
        let source = r#"
            domain test {
                me topology {
                    type: enum { calabi_yau, g2_holonomy, toroidal }
                    default: g2_holonomy
                    description: "topology"
                }
            }
        "#;
        let file = parse(source).unwrap();
        let me = &file.domains[0].me_defs[0];
        match &me.me_type {
            Some(ast::MeType::Enum(variants)) => {
                assert!(variants.len() >= 2);
            }
            other => panic!("expected Enum type, got {:?}", other),
        }
    }

    #[test]
    fn parse_range_variants() {
        // Inclusive
        let source = r#"
            domain t {
                me a { type: integer  range: [1, 26]  default: 3  description: "a" }
            }
        "#;
        let file = parse(source).unwrap();
        let r = file.domains[0].me_defs[0].range.as_ref().unwrap();
        assert!(r.min_inclusive);
        assert!(r.max_inclusive);
        assert_eq!(r.min, 1.0);
        assert_eq!(r.max, 26.0);
    }

    #[test]
    fn parse_float_default() {
        let source = r#"
            domain t {
                me g { type: float64  range: (0.0, 1.0]  default: 5.9e-39  description: "g" }
            }
        "#;
        let file = parse(source).unwrap();
        let def = &file.domains[0].me_defs[0];
        match &def.default {
            Some(ast::Literal::Float(v)) => {
                assert!(*v < 1e-30);
            }
            other => panic!("expected Float, got {:?}", other),
        }
    }
}
