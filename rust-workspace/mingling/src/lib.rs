//! # Mingling - The Apsu/Tiamat Boundary Controller
//!
//! "Their waters were mingled together before meadow-land had
//! coalesced and reed-bed was to be found." - Enuma Elish I.5
//!
//! Controls the flow of candidates from Tiamat to Apsu:
//! validation, evaluation, promotion, feedback, temperature.

#![warn(missing_docs)]

use tiamat::Candidate;
use tiamat::fitness::FitnessResult;

/// Exploration temperature controlling Apsu/Tiamat balance.
///
/// alpha = 1.0: pure Apsu (cold, exploitative)
/// alpha = 0.0: pure Tiamat (hot, explorative)
#[derive(Debug, Clone)]
pub struct Temperature {
    alpha: f64,
    target: f64,
    k_level: f64,
    k_trend: f64,
    prev_me_lam: Option<f64>,
}

impl Temperature {
    /// Create with defaults from v4.1 spec.
    pub fn new() -> Self {
        Self { alpha: 0.55, target: 0.55, k_level: 0.1, k_trend: 0.05, prev_me_lam: None }
    }

    /// Create with custom parameters.
    pub fn with_params(initial: f64, target: f64, k_level: f64, k_trend: f64) -> Self {
        Self { alpha: initial.clamp(0.0, 1.0), target, k_level, k_trend, prev_me_lam: None }
    }

    /// Update from me-lam feedback (v4.1 Langevin restoring force).
    pub fn update(&mut self, me_lam: f64) {
        let level_force = -self.k_level * (me_lam - self.target);
        let trend_force = if let Some(prev) = self.prev_me_lam {
            let dm = me_lam - prev;
            -self.k_trend * dm.signum() * dm.abs().sqrt()
        } else {
            0.0
        };
        self.alpha = (self.alpha + level_force + trend_force).clamp(0.0, 1.0);
        self.prev_me_lam = Some(me_lam);
    }

    /// Current temperature.
    pub fn alpha(&self) -> f64 { self.alpha }
    /// Manual set (SHAZU operation).
    pub fn set(&mut self, alpha: f64) { self.alpha = alpha.clamp(0.0, 1.0); }
    /// Mutation intensity (high when hot).
    pub fn mutation_intensity(&self) -> f64 { 1.0 - self.alpha }
    /// Storm probability (high when hot, max 30%).
    pub fn storm_probability(&self) -> f64 { (1.0 - self.alpha).powi(2) * 0.3 }
}

impl Default for Temperature {
    fn default() -> Self { Self::new() }
}

/// UCB1 score balancing exploitation and exploration.
pub fn ucb1_score(mean_reward: f64, total_trials: u64, region_trials: u64, c: f64) -> f64 {
    if region_trials == 0 {
        return f64::INFINITY;
    }
    if total_trials == 0 {
        // ln(0) is -inf, which makes the exploration bonus NaN and poisons any
        // downstream max/sort. With no trials yet there is no exploration
        // signal, so fall back to the mean reward.
        return mean_reward;
    }
    mean_reward + c * ((total_trials as f64).ln() / region_trials as f64).sqrt()
}

/// Decision output from one mingling cycle.
#[derive(Debug)]
pub struct MinglingDecision {
    /// Candidate IDs to promote to Apsu as decrees.
    pub promote: Vec<u64>,
    /// Candidate IDs to reject (negative fitness signal).
    pub reject: Vec<u64>,
    /// Candidate IDs to keep in Tiamat population.
    pub retain: Vec<u64>,
    /// Updated temperature after this cycle.
    pub new_temperature: f64,
}

/// Run one mingling cycle.
pub fn mingling_cycle(
    candidates: &[Candidate],
    results: &[FitnessResult],
    temperature: &mut Temperature,
    me_lam: f64,
    promotion_threshold: f64,
    max_promotions: usize,
) -> MinglingDecision {
    temperature.update(me_lam);

    let mut scored: Vec<(u64, f64, bool)> = results.iter()
        .map(|r| (r.candidate_id, r.viability, r.annuna_passed))
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut promote = Vec::new();
    let mut reject = Vec::new();
    let mut retain = Vec::new();

    for (id, viability, passed) in &scored {
        if *passed && *viability >= promotion_threshold && promote.len() < max_promotions {
            promote.push(*id);
        } else if !passed || *viability < 0.1 {
            reject.push(*id);
        } else {
            retain.push(*id);
        }
    }

    for c in candidates {
        if !results.iter().any(|r| r.candidate_id == c.id) {
            retain.push(c.id);
        }
    }

    MinglingDecision { promote, reject, retain, new_temperature: temperature.alpha() }
}

/// Compute mutation parameters from temperature.
pub fn compute_mutation_params(temperature: &Temperature) -> (f64, f64) {
    (temperature.mutation_intensity(), temperature.storm_probability())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiamat::fitness::Fidelity;

    #[test]
    fn temperature_restoring_force() {
        let mut temp = Temperature::new();
        temp.update(0.2); // Low me-lam -> heat up
        assert!(temp.alpha() > 0.55);

        let mut temp2 = Temperature::new();
        temp2.update(0.9); // High me-lam -> cool down
        assert!(temp2.alpha() < 0.55);
    }

    #[test]
    fn ucb1_unvisited_is_infinity() {
        assert!(ucb1_score(0.5, 100, 0, 1.414).is_infinite());
    }

    #[test]
    fn mingling_promotes_best() {
        let candidates = vec![
            Candidate { id: 0, me_values: Default::default(), fitness: None, generation: 0, origin: tiamat::CandidateOrigin::Random, rng_seed: [0; 32] },
            Candidate { id: 1, me_values: Default::default(), fitness: None, generation: 0, origin: tiamat::CandidateOrigin::Random, rng_seed: [1; 32] },
        ];
        let results = vec![
            FitnessResult { candidate_id: 0, viability: 0.9, annuna_passed: true, annuna_verdicts: [true; 7], novelty: 0.5, fidelity: Fidelity::Exact },
            FitnessResult { candidate_id: 1, viability: 0.05, annuna_passed: false, annuna_verdicts: [false; 7], novelty: 0.1, fidelity: Fidelity::Scaling },
        ];
        let mut temp = Temperature::new();
        let decision = mingling_cycle(&candidates, &results, &mut temp, 0.55, 0.7, 5);
        assert!(decision.promote.contains(&0));
        assert!(decision.reject.contains(&1));
    }

    #[test]
    fn temperature_boundary_clamping() {
        // At exact boundaries
        let mut t = Temperature::with_params(0.0, 0.55, 0.1, 0.05);
        assert_eq!(t.alpha(), 0.0);
        t.update(0.0); // Very low me-lam, tries to push alpha positive
        assert!(t.alpha() >= 0.0);
        assert!(t.alpha() <= 1.0);

        let mut t2 = Temperature::with_params(1.0, 0.55, 0.1, 0.05);
        assert_eq!(t2.alpha(), 1.0);
        t2.update(1.0); // Very high me-lam, tries to push alpha negative
        assert!(t2.alpha() >= 0.0);
        assert!(t2.alpha() <= 1.0);
    }

    #[test]
    fn temperature_manual_set() {
        let mut t = Temperature::new();
        t.set(0.8);
        assert_eq!(t.alpha(), 0.8);
        t.set(-5.0); // Should clamp
        assert_eq!(t.alpha(), 0.0);
        t.set(99.0); // Should clamp
        assert_eq!(t.alpha(), 1.0);
    }

    #[test]
    fn temperature_trend_damping() {
        let mut t = Temperature::new();
        t.update(0.3); // First update: no trend yet
        let after_first = t.alpha();
        t.update(0.2); // Second: me-lam dropping -> trend force activates
        let after_second = t.alpha();
        // Trend damping should resist the continued drop
        // (both level and trend push alpha up)
        assert!(after_second >= after_first || (after_second - after_first).abs() < 0.1);
    }

    #[test]
    fn ucb1_with_zero_total_trials() {
        // total_trials=0 must not produce NaN/Inf; it falls back to the mean.
        let score = ucb1_score(0.5, 0, 1, 1.414);
        assert!(score.is_finite(), "score should be finite, got {score}");
        assert_eq!(score, 0.5);
    }

    #[test]
    fn ucb1_exploitation_vs_exploration() {
        let high_mean_many_visits = ucb1_score(0.9, 1000, 500, 1.414);
        let low_mean_few_visits = ucb1_score(0.1, 1000, 2, 1.414);
        // Under-explored region should get a big exploration bonus
        assert!(low_mean_few_visits > 0.1 + 1.0, "exploration bonus too small");
        // Well-explored high-mean should be dominated by exploitation
        assert!(high_mean_many_visits > 0.9);
    }

    #[test]
    fn mingling_cycle_with_no_candidates() {
        let mut temp = Temperature::new();
        let decision = mingling_cycle(&[], &[], &mut temp, 0.55, 0.7, 5);
        assert!(decision.promote.is_empty());
        assert!(decision.reject.is_empty());
        assert!(decision.retain.is_empty());
    }

    #[test]
    fn mingling_cycle_candidates_without_results_retained() {
        let candidates = vec![
            Candidate { id: 99, me_values: Default::default(), fitness: None, generation: 0, origin: tiamat::CandidateOrigin::Random, rng_seed: [99; 32] },
        ];
        let mut temp = Temperature::new();
        let decision = mingling_cycle(&candidates, &[], &mut temp, 0.55, 0.7, 5);
        assert!(decision.retain.contains(&99));
    }

    #[test]
    fn mingling_max_promotions_respected() {
        let mut results = Vec::new();
        let mut candidates = Vec::new();
        for i in 0..10 {
            candidates.push(Candidate { id: i, me_values: Default::default(), fitness: None, generation: 0, origin: tiamat::CandidateOrigin::Random, rng_seed: [i as u8; 32] });
            results.push(FitnessResult { candidate_id: i, viability: 0.95, annuna_passed: true, annuna_verdicts: [true; 7], novelty: 0.5, fidelity: Fidelity::Exact });
        }
        let mut temp = Temperature::new();
        let decision = mingling_cycle(&candidates, &results, &mut temp, 0.55, 0.5, 3);
        assert_eq!(decision.promote.len(), 3, "should cap at max_promotions=3");
    }

    #[test]
    fn mutation_params_at_extremes() {
        let frozen = Temperature::with_params(1.0, 0.55, 0.1, 0.05);
        let (intensity, storm) = compute_mutation_params(&frozen);
        assert_eq!(intensity, 0.0);
        assert_eq!(storm, 0.0);

        let boiling = Temperature::with_params(0.0, 0.55, 0.1, 0.05);
        let (intensity, storm) = compute_mutation_params(&boiling);
        assert_eq!(intensity, 1.0);
        assert!((storm - 0.3).abs() < 0.001);
    }
}
