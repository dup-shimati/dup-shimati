//! # Emesh Compiler - The Language of the ME
//!
//! Emesh (Sumerian: "tongue/language") is a DSL for defining ME
//! parameters, constraints, dependencies, and effect functions.
//!
//! ## Pipeline
//!
//! .me file -> [Parser (pest PEG)] -> AST -> [Type Check] ->
//! [Dependency Resolve] -> [Bytecode Compile] -> ME-IR
//!
//! The ME-IR (intermediate representation) is consumed by the
//! Go ME engine to construct the runtime registry and evaluator.

#![warn(missing_docs)]

pub mod ast;
#[allow(missing_docs)]
pub mod parser;
pub mod codegen;

#[cfg(test)]
mod integration_tests {
    use crate::parser;
    use crate::codegen;

    const PHYSICS: &str = include_str!("../../stdlib/physics.me");

    /// A rule may read only what it declares. A `let` name that reaches
    /// PUSH_ME would be looked up as a value that does not exist.
    #[test]
    fn rules_read_only_their_declared_inputs() {
        let ir = codegen::generate(&parser::parse(PHYSICS).unwrap());
        for def in &ir.domains[0].me_defs {
            for i in def.effect_bytecode.iter().flatten().filter(|i| i.op == "PUSH_ME") {
                let name = i.operand_str.as_ref().unwrap();
                assert!(def.depends_on.contains(name), "{} reads undeclared {name}", def.id);
            }
        }
    }

    /// There is no call instruction in the engine, so a call must survive
    /// compilation for the loader to reject it.
    #[test]
    fn a_function_call_is_not_dropped() {
        let src = "domain d { computed me x { type: float64 effect: |\n self = log(2.0)\n | fidelity: EXACT } }";
        let ir = codegen::generate(&parser::parse(src).unwrap());
        let ops: Vec<_> = ir.domains[0].me_defs[0].effect_bytecode.iter().flatten().map(|i| i.op.as_str()).collect();
        assert!(ops.contains(&"CALL"), "{ops:?}");
    }

    fn ops_of(effect: &str) -> Vec<String> {
        let src = format!("domain d {{ computed me x {{ type: float64 depends_on: [a] effect: |\n{effect}\n | fidelity: EXACT }} }}");
        let ir = codegen::generate(&parser::parse(&src).unwrap());
        ir.domains[0].me_defs[0].effect_bytecode.iter().flatten().map(|i| i.op.clone()).collect()
    }

    #[test]
    fn log10_compiles_to_its_own_instruction() {
        assert_eq!(ops_of("self = log10(a)"), ["PUSH_ME", "LOG10", "STORE_SELF", "HALT"]);
    }

    /// Constructs the compiler cannot express must not turn into a wrong value.
    #[test]
    fn unsupported_constructs_are_left_for_the_loader_to_reject() {
        assert!(ops_of("match a { other => 1.0, _ => 2.0 }").contains(&"UNSUPPORTED".into()));
        assert!(ops_of("self = 1.0\n let b = self\n self = 2.0\n self = b").contains(&"UNSUPPORTED".into()));
    }

    /// A `_` arm written first must still end the match.
    #[test]
    fn an_early_wildcard_arm_does_not_fall_through() {
        let ops = ops_of("match a { _ => 1.0, 2 => 3.0 }");
        let second = ops.iter().position(|o| o == "STORE_SELF").unwrap() + 1;
        assert_eq!(ops[second], "JMP", "{ops:?}");
    }

    /// The Go engine embeds compiled rules. Regenerate them with
    /// `UPDATE_RULES=1 cargo test` after editing a source.
    #[test]
    fn compiled_rules_match_their_sources() {
        let engine = concat!(env!("CARGO_MANIFEST_DIR"), "/../../me-engine");
        let semantics = include_str!("../../../me-engine/internal/loader/testdata/semantics.me");
        for (source, json) in [
            (PHYSICS, "pkg/domain/physics/physics.json"),
            (semantics, "internal/loader/testdata/semantics.json"),
        ] {
            let path = format!("{engine}/{json}");
            let want = codegen::compile_to_json(source).unwrap() + "\n";
            if std::env::var_os("UPDATE_RULES").is_some() {
                std::fs::write(&path, &want).unwrap();
            }
            let have = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(have == want, "{json} is out of date: run UPDATE_RULES=1 cargo test");
        }
    }

    /// Load the physics.me stdlib, parse it, generate IR, and verify
    /// the output contains the expected domains, ME definitions, and constraints.
    #[test]
    fn compile_physics_stdlib() {
        let source = include_str!("../../stdlib/physics.me");

        // --- Parse phase ---
        let ast = parser::parse(source).expect("physics.me should parse without errors");

        assert_eq!(ast.domains.len(), 1, "physics.me should contain exactly one domain");
        assert_eq!(ast.domains[0].name, "physics");

        let me_defs = &ast.domains[0].me_defs;
        let constraints = &ast.domains[0].constraints;

        // The stdlib defines a known set of ME. Verify minimum count
        // and the presence of key definitions.
        assert!(
            me_defs.len() >= 20,
            "expected at least 20 ME definitions, got {}",
            me_defs.len()
        );

        // Verify fundamental structure ME (Group 1).
        let spatial = me_defs.iter().find(|m| m.name == "spatial_dimensions")
            .expect("spatial_dimensions should exist");
        assert!(!spatial.is_computed);
        assert!(
            matches!(spatial.me_type, Some(crate::ast::MeType::Integer)),
            "spatial_dimensions should be integer type, got {:?}", spatial.me_type
        );
        assert!(
            matches!(spatial.default, Some(crate::ast::Literal::Integer(3))),
            "spatial_dimensions should default to 3, got {:?}", spatial.default
        );
        let range = spatial.range.as_ref().expect("spatial_dimensions should have a range");
        assert_eq!(range.min, 1.0);
        assert_eq!(range.max, 26.0);
        assert!(range.min_inclusive);
        assert!(range.max_inclusive);

        let temporal = me_defs.iter().find(|m| m.name == "temporal_dimensions")
            .expect("temporal_dimensions should exist");
        assert!(!temporal.is_computed);

        let compact = me_defs.iter().find(|m| m.name == "compact_dimensions")
            .expect("compact_dimensions should exist");
        assert!(!compact.is_computed);
        assert!(!compact.depends_on.is_empty(), "compact_dimensions should have dependencies");

        let total = me_defs.iter().find(|m| m.name == "total_dimensions")
            .expect("total_dimensions should exist");
        assert!(total.effect.is_some(), "total_dimensions should have an effect block");

        // Verify computed ME (Group 2-3).
        let force = me_defs.iter().find(|m| m.name == "force_law_exponent")
            .expect("force_law_exponent should exist");
        assert!(force.is_computed);
        assert_eq!(force.fidelity, Some(crate::ast::Fidelity::Exact));
        assert!(force.depends_on.contains(&"spatial_dimensions".to_string()));

        let orbital = me_defs.iter().find(|m| m.name == "orbital_stability")
            .expect("orbital_stability should exist");
        assert!(orbital.is_computed);
        assert!(
            matches!(orbital.me_type, Some(crate::ast::MeType::Boolean)),
            "orbital_stability should be boolean type, got {:?}", orbital.me_type
        );

        let atomic = me_defs.iter().find(|m| m.name == "atomic_binding")
            .expect("atomic_binding should exist");
        assert!(atomic.is_computed);

        let stellar = me_defs.iter().find(|m| m.name == "stellar_formation")
            .expect("stellar_formation should exist");
        assert!(stellar.is_computed);

        let molecular = me_defs.iter().find(|m| m.name == "molecular_chemistry")
            .expect("molecular_chemistry should exist");
        assert!(molecular.is_computed);

        // Verify enum ME.
        let topology = me_defs.iter().find(|m| m.name == "compact_topology")
            .expect("compact_topology should exist");
        match &topology.me_type {
            Some(crate::ast::MeType::Enum(variants)) => {
                assert!(
                    variants.len() >= 4,
                    "compact_topology should have at least 4 variants, got {}",
                    variants.len()
                );
                assert!(variants.contains(&"g2_holonomy".to_string()));
                assert!(variants.contains(&"toroidal".to_string()));
                assert!(variants.contains(&"calabi_yau_3".to_string()));
            }
            other => panic!("expected Enum type for compact_topology, got {:?}", other),
        }

        // Verify biological viability ME (Group 6).
        let bio = me_defs.iter().find(|m| m.name == "biological_viability")
            .expect("biological_viability should exist");
        assert!(bio.is_computed);
        assert!(bio.depends_on.len() >= 3,
            "biological_viability should depend on at least 3 ME");

        let lifespan = me_defs.iter().find(|m| m.name == "lifespan_scaling")
            .expect("lifespan_scaling should exist");
        assert!(lifespan.is_computed);

        // Verify constraints.
        assert!(
            constraints.len() >= 3,
            "expected at least 3 constraints, got {}",
            constraints.len()
        );

        let total_dim = constraints.iter().find(|c| c.name == "total_dimensionality_positive")
            .expect("total_dimensionality_positive constraint should exist");
        assert!(!total_dim.applies_to.is_empty());
        assert!(total_dim.violation_message.is_some());

        let bosonic = constraints.iter().find(|c| c.name == "bosonic_string_bound")
            .expect("bosonic_string_bound constraint should exist");
        assert!(bosonic.applies_to.contains(&"spatial_dimensions".to_string()));

        let m_theory = constraints.iter().find(|c| c.name == "m_theory_topology")
            .expect("m_theory_topology constraint should exist");
        assert!(m_theory.applies_to.contains(&"compact_dimensions".to_string()));
        assert!(m_theory.applies_to.contains(&"compact_topology".to_string()));

        // --- Codegen phase ---
        let ir = codegen::generate(&ast);

        assert_eq!(ir.domains.len(), 1);
        assert_eq!(ir.domains[0].name, "physics");
        assert_eq!(ir.domains[0].me_defs.len(), me_defs.len());
        assert_eq!(ir.domains[0].constraints.len(), constraints.len());

        // Verify IR structural integrity for key definitions.
        let ir_spatial = ir.domains[0].me_defs.iter()
            .find(|m| m.id == "spatial_dimensions")
            .expect("spatial_dimensions should exist in IR");
        assert_eq!(ir_spatial.me_type, "integer");
        assert_eq!(ir_spatial.min, Some(1.0));
        assert_eq!(ir_spatial.max, Some(26.0));
        assert_eq!(ir_spatial.default_int, Some(3));
        assert!(!ir_spatial.computed);

        let ir_force = ir.domains[0].me_defs.iter()
            .find(|m| m.id == "force_law_exponent")
            .expect("force_law_exponent should exist in IR");
        assert_eq!(ir_force.me_type, "float64");
        assert!(ir_force.computed);
        assert_eq!(ir_force.fidelity.as_deref(), Some("EXACT"));
        assert!(ir_force.depends_on.contains(&"spatial_dimensions".to_string()));
        // Computed ME with effect blocks should have bytecode.
        assert!(ir_force.effect_bytecode.is_some(),
            "force_law_exponent should have compiled bytecode");

        let ir_topology = ir.domains[0].me_defs.iter()
            .find(|m| m.id == "compact_topology")
            .expect("compact_topology should exist in IR");
        assert_eq!(ir_topology.me_type, "enum");
        assert!(ir_topology.enum_values.is_some());

        // Verify constraint IR.
        let ir_bosonic = ir.domains[0].constraints.iter()
            .find(|c| c.name == "bosonic_string_bound")
            .expect("bosonic_string_bound should exist in IR");
        assert!(ir_bosonic.violation_message.is_some());

        // --- JSON round-trip ---
        let json = codegen::to_json(&ir).expect("IR should serialize to JSON");
        let roundtrip: codegen::MeIR =
            serde_json::from_str(&json).expect("JSON should deserialize back to IR");
        assert_eq!(roundtrip.domains.len(), 1);
        assert_eq!(roundtrip.domains[0].me_defs.len(), ir.domains[0].me_defs.len());
        assert_eq!(
            roundtrip.domains[0].constraints.len(),
            ir.domains[0].constraints.len()
        );
    }
}
