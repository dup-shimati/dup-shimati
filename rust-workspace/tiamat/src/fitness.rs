//! # Fitness - Destiny Feedback Interface
//!
//! Defines the interface through which the Destiny Processor
//! (Nam.tar layer) feeds viability scores back to Tiamat.
//! Tiamat uses these scores to guide exploration.
//!
//! The fitness function itself is NOT implemented here - it
//! lives in the Destiny Processor (Kotlin). This module defines
//! the feedback data structure and the interface trait.

use crate::Candidate;

/// Fitness evaluation result from the Destiny Processor.
#[derive(Debug, Clone)]
pub struct FitnessResult {
    /// Candidate ID that was evaluated.
    pub candidate_id: u64,
    /// Overall viability score [0.0, 1.0].
    pub viability: f64,
    /// Whether all seven Annuna judges passed.
    pub annuna_passed: bool,
    /// Per-judge results (7 booleans).
    pub annuna_verdicts: [bool; 7],
    /// Novelty score [0.0, 1.0] (distance from known configurations).
    pub novelty: f64,
    /// Fidelity of this evaluation.
    pub fidelity: Fidelity,
}

/// Evaluation fidelity tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fidelity {
    /// Exact analytical result (no approximation).
    Exact,
    /// Numerical solution with bounded error.
    Numerical,
    /// Scaling law with confidence interval.
    Scaling,
    /// ML surrogate estimate (MUMMU module, Phase 3).
    Surrogate,
}

/// Apply fitness results to a population.
///
/// Matches results to candidates by ID and updates their fitness.
pub fn apply_results(candidates: &mut [Candidate], results: &[FitnessResult]) {
    for result in results {
        if let Some(candidate) = candidates.iter_mut().find(|c| c.id == result.candidate_id) {
            // Composite fitness: viability weighted by novelty
            // Novelty bonus prevents convergence to a single solution
            let composite = result.viability * 0.7 + result.novelty * 0.3;
            candidate.fitness = Some(composite);
        }
    }
}

/// Compute the exploration efficiency metric (E component of me-lam).
///
/// E = fraction of evaluated candidates that passed Annuna validation.
/// High E means Tiamat is generating viable candidates efficiently.
pub fn exploration_efficiency(results: &[FitnessResult]) -> f64 {
    if results.is_empty() {
        return 0.0;
    }
    let passed = results.iter().filter(|r| r.annuna_passed).count();
    passed as f64 / results.len() as f64
}

/// Compute the discovery rate metric (D component of me-lam).
///
/// D = fraction of evaluated candidates with novelty above threshold.
/// High D means the system is finding genuinely new configurations.
pub fn discovery_rate(results: &[FitnessResult], novelty_threshold: f64) -> f64 {
    if results.is_empty() {
        return 0.0;
    }
    let novel = results.iter().filter(|r| r.novelty > novelty_threshold).count();
    novel as f64 / results.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use crate::CandidateOrigin;
    use apsu::snapshot::MeValue;

    fn make_candidate(id: u64) -> Candidate {
        Candidate {
            id,
            me_values: BTreeMap::new(),
            fitness: None,
            generation: 0,
            origin: CandidateOrigin::Random,
            rng_seed: [0u8; 32],
        }
    }

    #[test]
    fn apply_fitness_results() {
        let mut candidates = vec![make_candidate(0), make_candidate(1), make_candidate(2)];

        let results = vec![
            FitnessResult {
                candidate_id: 0,
                viability: 0.8,
                annuna_passed: true,
                annuna_verdicts: [true; 7],
                novelty: 0.5,
                fidelity: Fidelity::Exact,
            },
            FitnessResult {
                candidate_id: 2,
                viability: 0.3,
                annuna_passed: false,
                annuna_verdicts: [true, true, true, false, true, true, true],
                novelty: 0.9,
                fidelity: Fidelity::Scaling,
            },
        ];

        apply_results(&mut candidates, &results);

        assert!(candidates[0].fitness.is_some());
        assert!(candidates[1].fitness.is_none()); // Not evaluated
        assert!(candidates[2].fitness.is_some());
    }

    #[test]
    fn efficiency_metric() {
        let results = vec![
            FitnessResult {
                candidate_id: 0, viability: 0.8, annuna_passed: true,
                annuna_verdicts: [true; 7], novelty: 0.5, fidelity: Fidelity::Exact,
            },
            FitnessResult {
                candidate_id: 1, viability: 0.1, annuna_passed: false,
                annuna_verdicts: [false; 7], novelty: 0.2, fidelity: Fidelity::Scaling,
            },
        ];

        let e = exploration_efficiency(&results);
        assert!((e - 0.5).abs() < 0.001);
    }

    #[test]
    fn discovery_metric() {
        let results = vec![
            FitnessResult {
                candidate_id: 0, viability: 0.8, annuna_passed: true,
                annuna_verdicts: [true; 7], novelty: 0.9, fidelity: Fidelity::Exact,
            },
            FitnessResult {
                candidate_id: 1, viability: 0.5, annuna_passed: true,
                annuna_verdicts: [true; 7], novelty: 0.1, fidelity: Fidelity::Exact,
            },
        ];

        let d = discovery_rate(&results, 0.5);
        assert!((d - 0.5).abs() < 0.001);
    }
}
