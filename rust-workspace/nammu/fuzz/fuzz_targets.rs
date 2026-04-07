//! Fuzz test targets for Nammu and Apsu FFI boundaries.
//!
//! Run with: cargo +nightly fuzz run fuzz_emesh_parser
//!           cargo +nightly fuzz run fuzz_decree_deserialize
//!           cargo +nightly fuzz run fuzz_bytecode_execute
//!
//! These targets exercise the attack surface where untrusted input
//! enters the system: parser input, serialized decrees, and
//! bytecode instructions.

// NOTE: This file documents fuzz targets. Actual fuzz harnesses
// require cargo-fuzz and the #![no_main] attribute. The targets
// below are written as standard functions that can be called from
// either cargo-fuzz or proptest.

/// Fuzz target: Emesh parser with arbitrary .me file input.
///
/// The parser must never panic on any input. It should either
/// return Ok(ast) or Err(ParseError).
///
/// ```ignore
/// // cargo-fuzz target:
/// #![no_main]
/// use libfuzzer_sys::fuzz_target;
/// fuzz_target!(|data: &[u8]| {
///     if let Ok(s) = std::str::from_utf8(data) {
///         let _ = emesh_compiler::parser::parse(s);
///     }
/// });
/// ```
pub fn fuzz_emesh_parser(data: &[u8]) -> bool {
    if let Ok(s) = std::str::from_utf8(data) {
        // Must not panic
        let _ = emesh_compiler::parser::parse(s);
    }
    true
}

/// Fuzz target: Decree deserialization from arbitrary bytes.
///
/// The decoder must never panic. It should return Err for
/// malformed input.
///
/// ```ignore
/// #![no_main]
/// use libfuzzer_sys::fuzz_target;
/// fuzz_target!(|data: &[u8]| {
///     let _ = rmp_serde::from_slice::<apsu::decree::Decree>(data);
/// });
/// ```
pub fn fuzz_decree_deserialize(data: &[u8]) -> bool {
    let result: Result<apsu::decree::Decree, _> = rmp_serde::from_slice(data);
    // Must not panic regardless of input
    let _ = result;
    true
}

/// Fuzz target: ME-byte bytecode execution with arbitrary instructions.
///
/// The VM must never panic, must respect the instruction limit,
/// and must not overflow the stack.
///
/// ```ignore
/// #![no_main]
/// use libfuzzer_sys::fuzz_target;
/// use emesh_compiler::bytecode::*;
/// fuzz_target!(|data: &[u8]| {
///     // Interpret bytes as instruction indices
///     let instructions: Vec<Instruction> = data.iter().map(|b| match b {
///         0x01 => Instruction::PushConstF64(1.0),
///         0x02 => Instruction::PushConstI64(1),
///         0x03 => Instruction::PushConstBool(true),
///         0x10 => Instruction::Add,
///         0x11 => Instruction::Sub,
///         0x12 => Instruction::Mul,
///         0x13 => Instruction::Div,
///         0x20 => Instruction::Eq,
///         0x30 => Instruction::And,
///         0x32 => Instruction::Not,
///         0x40 => Instruction::CastF64,
///         0x50 => Instruction::StoreSelf,
///         0xFF => Instruction::Halt,
///         _ => Instruction::PushConstF64(0.0),
///     }).collect();
///
///     let effect = CompiledEffect {
///         target_me: "fuzz".into(),
///         instructions,
///         dependencies: vec![],
///     };
///     let _ = execute(&effect, &std::collections::BTreeMap::new());
/// });
/// ```
pub fn fuzz_bytecode_execute(data: &[u8]) -> bool {
    use emesh_compiler::bytecode::*;
    use std::collections::BTreeMap;

    let instructions: Vec<Instruction> = data.iter().map(|b| match b {
        0x01 => Instruction::PushConstF64(1.0),
        0x02 => Instruction::PushConstI64(1),
        0x03 => Instruction::PushConstBool(true),
        0x10 => Instruction::Add,
        0x11 => Instruction::Sub,
        0x12 => Instruction::Mul,
        0x13 => Instruction::Div,
        0x20 => Instruction::Eq,
        0x30 => Instruction::And,
        0x32 => Instruction::Not,
        0x40 => Instruction::CastF64,
        0x50 => Instruction::StoreSelf,
        0xFF => Instruction::Halt,
        _ => Instruction::PushConstF64(0.0),
    }).collect();

    let effect = CompiledEffect {
        target_me: "fuzz".into(),
        instructions,
        dependencies: vec![],
    };
    // Must not panic
    let _ = execute(&effect, &BTreeMap::new());
    true
}

/// Fuzz target: Snapshot deserialization.
pub fn fuzz_snapshot_deserialize(data: &[u8]) -> bool {
    let _ = apsu::snapshot::Snapshot::from_bytes(data);
    true
}

/// Fuzz target: Crystal deserialization.
pub fn fuzz_crystal_deserialize(data: &[u8]) -> bool {
    let _ = nam_shub::Crystal::from_bytes(data);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzz_parser_with_empty_input() {
        assert!(fuzz_emesh_parser(b""));
    }

    #[test]
    fn fuzz_parser_with_garbage() {
        assert!(fuzz_emesh_parser(b"\x00\xff\xfe\x80garbage{{{"));
    }

    #[test]
    fn fuzz_parser_with_partial_domain() {
        assert!(fuzz_emesh_parser(b"domain test {"));
    }

    #[test]
    fn fuzz_bytecode_with_empty() {
        assert!(fuzz_bytecode_execute(b""));
    }

    #[test]
    fn fuzz_bytecode_with_all_pushes() {
        // 300 pushes should hit stack overflow, not panic
        assert!(fuzz_bytecode_execute(&[0x01; 300]));
    }

    #[test]
    fn fuzz_bytecode_with_random() {
        assert!(fuzz_bytecode_execute(b"\x13\x13\x13\x50\xff"));
    }
}
