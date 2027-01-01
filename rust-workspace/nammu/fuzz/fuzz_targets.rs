//! Fuzz test targets for Nammu and Apsu FFI boundaries.
//!
//! Run with: cargo +nightly fuzz run fuzz_emesh_parser
//!           cargo +nightly fuzz run fuzz_decree_deserialize
//!
//! These targets exercise the attack surface where untrusted input
//! enters the system: parser input and serialized decrees.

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
}
