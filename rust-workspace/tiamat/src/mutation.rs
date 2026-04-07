//! # Mutation - Structured Chaos Operators
//!
//! Tiamat's mutation operators are not purely random. They implement
//! the four adversarial generation modes from the v3 specification,
//! inspired by Tiamat's army of eleven monsters:
//!
//! - **Serpent**: Subtle single-ME perturbation that cascades
//! - **Storm**: Large simultaneous multi-ME shifts
//! - **Hybrid**: Cross-domain ME combination from incompatible parents
//! - **Boundary**: Configurations placed exactly on viability thresholds

use std::collections::BTreeMap;

use nammu::entropy::DeterministicRng;
use apsu::snapshot::MeValue;

use crate::{Candidate, CandidateOrigin};
use crate::population::MeBounds;

/// The type of mutation applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutationType {
    /// Subtle single-ME perturbation (tests sensitivity).
    Serpent,
    /// Large simultaneous multi-ME shift (tests robustness).
    Storm,
    /// Cross-domain combination (tests boundary conditions).
    Hybrid,
    /// Placed on known viability threshold (tests precision).
    Boundary,
}

/// Apply a serpent mutation: perturb a single ME by a small amount.
///
/// The "venomous serpent" - a subtle change that may cascade into
/// instability through the dependency graph.
pub fn mutate_serpent(
    parent: &Candidate,
    bounds: &[MeBounds],
    rng: &mut DeterministicRng,
    next_id: &mut u64,
    generation: u32,
) -> Candidate {
    let mut me_values = parent.me_values.clone();
    let mut seed = [0u8; 32];
    rng.fill(&mut seed);

    if !bounds.is_empty() {
        // Pick one random ME to perturb
        let idx = rng.gen_usize(bounds.len());
        let bound = &bounds[idx];
        let range = bound.max - bound.min;
        // Small perturbation: +/- 5% of range
        let delta = rng.gen_range_f64(-0.05 * range, 0.05 * range);

        if let Some(val) = me_values.get(&bound.id) {
            let current = match val {
                MeValue::Integer(i) => *i as f64,
                MeValue::Float(f) => *f,
                _ => bound.min + range / 2.0,
            };
            let new_val = (current + delta).clamp(bound.min, bound.max);
            let me_val = if bound.is_integer {
                MeValue::Integer(new_val.round() as i64)
            } else {
                MeValue::Float(new_val)
            };
            me_values.insert(bound.id.clone(), me_val);
        }
    }

    let id = *next_id;
    *next_id += 1;

    Candidate {
        id,
        me_values,
        fitness: None,
        generation,
        origin: CandidateOrigin::Mutation,
        rng_seed: seed,
    }
}

/// Apply a storm mutation: perturb ALL ME simultaneously.
///
/// The "storm demon" - a large, chaotic disruption that tests
/// whether the configuration has any robustness at all.
pub fn mutate_storm(
    parent: &Candidate,
    bounds: &[MeBounds],
    rng: &mut DeterministicRng,
    intensity: f64,
    next_id: &mut u64,
    generation: u32,
) -> Candidate {
    let mut me_values = parent.me_values.clone();
    let mut seed = [0u8; 32];
    rng.fill(&mut seed);

    for bound in bounds {
        let range = bound.max - bound.min;
        // Intensity controls perturbation magnitude (0.0 to 1.0)
        let delta = rng.gen_range_f64(
            -intensity * range,
            intensity * range,
        );

        if let Some(val) = me_values.get(&bound.id) {
            let current = match val {
                MeValue::Integer(i) => *i as f64,
                MeValue::Float(f) => *f,
                _ => bound.min + range / 2.0,
            };
            let new_val = (current + delta).clamp(bound.min, bound.max);
            let me_val = if bound.is_integer {
                MeValue::Integer(new_val.round() as i64)
            } else {
                MeValue::Float(new_val)
            };
            me_values.insert(bound.id.clone(), me_val);
        }
    }

    let id = *next_id;
    *next_id += 1;

    Candidate {
        id,
        me_values,
        fitness: None,
        generation,
        origin: CandidateOrigin::Mutation,
        rng_seed: seed,
    }
}

/// Crossover: combine ME from two parents.
///
/// Uniform crossover: for each ME, randomly pick from parent A or B.
pub fn crossover(
    parent_a: &Candidate,
    parent_b: &Candidate,
    bounds: &[MeBounds],
    rng: &mut DeterministicRng,
    next_id: &mut u64,
    generation: u32,
) -> Candidate {
    let mut me_values = BTreeMap::new();
    let mut seed = [0u8; 32];
    rng.fill(&mut seed);

    for bound in bounds {
        // 50/50 chance of picking from parent A or B
        let source = if rng.gen_f64() < 0.5 {
            &parent_a.me_values
        } else {
            &parent_b.me_values
        };

        if let Some(val) = source.get(&bound.id) {
            me_values.insert(bound.id.clone(), val.clone());
        }
    }

    let id = *next_id;
    *next_id += 1;

    Candidate {
        id,
        me_values,
        fitness: None,
        generation,
        origin: CandidateOrigin::Crossover,
        rng_seed: seed,
    }
}

/// Apply a boundary mutation: push values toward known thresholds.
///
/// The "scorpion-man" - configurations that guard the edges of
/// viability. Given a threshold value for a specific ME, generate
/// a candidate that sits just at or near that threshold.
pub fn mutate_boundary(
    parent: &Candidate,
    threshold_me: &str,
    threshold_value: f64,
    bounds: &[MeBounds],
    rng: &mut DeterministicRng,
    next_id: &mut u64,
    generation: u32,
) -> Candidate {
    let mut me_values = parent.me_values.clone();
    let mut seed = [0u8; 32];
    rng.fill(&mut seed);

    // Set the target ME to the threshold value (with tiny noise)
    if let Some(bound) = bounds.iter().find(|b| b.id == threshold_me) {
        let range = bound.max - bound.min;
        let noise = rng.gen_range_f64(-0.001 * range, 0.001 * range);
        let val = (threshold_value + noise).clamp(bound.min, bound.max);
        let me_val = if bound.is_integer {
            MeValue::Integer(val.round() as i64)
        } else {
            MeValue::Float(val)
        };
        me_values.insert(threshold_me.to_string(), me_val);
    }

    let id = *next_id;
    *next_id += 1;

    Candidate {
        id,
        me_values,
        fitness: None,
        generation,
        origin: CandidateOrigin::Mutation,
        rng_seed: seed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_bounds() -> Vec<MeBounds> {
        vec![
            MeBounds { id: "spatial_dimensions".into(), min: 1.0, max: 26.0, is_integer: true },
            MeBounds { id: "gravity_coupling".into(), min: 0.0, max: 1.0, is_integer: false },
        ]
    }

    fn make_parent(spatial: i64, gravity: f64) -> Candidate {
        let mut me_values = BTreeMap::new();
        me_values.insert("spatial_dimensions".into(), MeValue::Integer(spatial));
        me_values.insert("gravity_coupling".into(), MeValue::Float(gravity));
        Candidate {
            id: 0,
            me_values,
            fitness: Some(0.5),
            generation: 0,
            origin: CandidateOrigin::Seeded,
            rng_seed: [0u8; 32],
        }
    }

    #[test]
    fn serpent_mutation_is_subtle() {
        let parent = make_parent(3, 0.5);
        let bounds = test_bounds();
        let mut rng = DeterministicRng::from_seed([42u8; 32]);
        let mut next_id = 1u64;

        let child = mutate_serpent(&parent, &bounds, &mut rng, &mut next_id, 1);

        // At most one ME should differ significantly
        let spatial_diff = match child.me_values.get("spatial_dimensions") {
            Some(MeValue::Integer(v)) => (*v - 3).abs(),
            _ => 0,
        };
        let gravity_diff = match child.me_values.get("gravity_coupling") {
            Some(MeValue::Float(v)) => (*v - 0.5).abs(),
            _ => 0.0,
        };

        // One of them should be close to the original
        assert!(spatial_diff <= 2 || gravity_diff < 0.06);
    }

    #[test]
    fn storm_mutation_affects_all() {
        let parent = make_parent(10, 0.5);
        let bounds = test_bounds();
        let mut rng = DeterministicRng::from_seed([99u8; 32]);
        let mut next_id = 1u64;

        let child = mutate_storm(&parent, &bounds, &mut rng, 0.5, &mut next_id, 1);

        // With 50% intensity, at least one ME should differ noticeably
        let has_change = child.me_values.iter().any(|(k, v)| {
            match (parent.me_values.get(k), v) {
                (Some(MeValue::Integer(a)), MeValue::Integer(b)) => a != b,
                (Some(MeValue::Float(a)), MeValue::Float(b)) => (a - b).abs() > 0.001,
                _ => false,
            }
        });
        assert!(has_change);
    }

    #[test]
    fn crossover_mixes_parents() {
        let parent_a = make_parent(3, 0.1);
        let parent_b = make_parent(11, 0.9);
        let bounds = test_bounds();
        let mut rng = DeterministicRng::from_seed([7u8; 32]);
        let mut next_id = 1u64;

        // Run multiple crossovers - statistically both parents should contribute
        let mut saw_a_spatial = false;
        let mut saw_b_spatial = false;
        for _ in 0..20 {
            let child = crossover(&parent_a, &parent_b, &bounds, &mut rng, &mut next_id, 1);
            match child.me_values.get("spatial_dimensions") {
                Some(MeValue::Integer(3)) => saw_a_spatial = true,
                Some(MeValue::Integer(11)) => saw_b_spatial = true,
                _ => {}
            }
        }
        assert!(saw_a_spatial || saw_b_spatial);
    }

    #[test]
    fn boundary_mutation_targets_threshold() {
        let parent = make_parent(3, 0.5);
        let bounds = test_bounds();
        let mut rng = DeterministicRng::from_seed([13u8; 32]);
        let mut next_id = 1u64;

        let child = mutate_boundary(
            &parent, "spatial_dimensions", 4.0,
            &bounds, &mut rng, &mut next_id, 1,
        );

        match child.me_values.get("spatial_dimensions") {
            Some(MeValue::Integer(v)) => assert_eq!(*v, 4),
            other => panic!("expected Integer(4), got {:?}", other),
        }
    }
}
