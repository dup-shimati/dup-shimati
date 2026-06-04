//! # Population - Candidate Configuration Pool
//!
//! Manages Tiamat's population of candidate configurations.
//! Supports selection, replacement, diversity measurement, and
//! the hierarchical generation stages from the Enuma Elish.

use std::collections::BTreeMap;

use nammu::entropy::DeterministicRng;
use apsu::snapshot::MeValue;

use crate::{Candidate, CandidateOrigin};

/// The generation stage, following the Enuma Elish cosmogonic sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationStage {
    /// Coarse exploration - broad parameter ranges, low resolution.
    LahmuLahamu,
    /// Horizon identification - finding boundaries of viable regions.
    AnsharKishar,
    /// Crystallization - specific configurations within viable regions.
    Anu,
    /// Validation - full destiny computation on crystallized candidates.
    Ea,
}

/// ME parameter bounds for generation.
#[derive(Debug, Clone)]
pub struct MeBounds {
    /// ME identifier.
    pub id: String,
    /// Minimum value (inclusive).
    pub min: f64,
    /// Maximum value (inclusive).
    pub max: f64,
    /// Whether this ME is an integer type.
    pub is_integer: bool,
}

/// The population of candidate configurations.
pub struct Population {
    /// All current candidates.
    candidates: Vec<Candidate>,
    /// Maximum population size.
    max_size: usize,
    /// Current generation counter.
    generation: u32,
    /// Current generation stage.
    stage: GenerationStage,
    /// Next candidate ID.
    next_id: u64,
    /// The RNG for this population (deterministic from seed).
    rng: DeterministicRng,
}

impl Population {
    /// Create a new empty population.
    pub fn new(max_size: usize, seed: [u8; 32]) -> Self {
        Self {
            candidates: Vec::with_capacity(max_size),
            max_size,
            generation: 0,
            stage: GenerationStage::LahmuLahamu,
            next_id: 0,
            rng: DeterministicRng::from_seed(seed),
        }
    }

    /// Generate N random candidates within the given ME bounds.
    ///
    /// This is the Lahmu/Lahamu stage - coarse, broad exploration.
    pub fn generate_random(
        &mut self,
        n: usize,
        bounds: &[MeBounds],
    ) -> Vec<Candidate> {
        let mut candidates = Vec::with_capacity(n);
        for _ in 0..n {
            let mut me_values = BTreeMap::new();
            let mut candidate_seed = [0u8; 32];
            self.rng.fill(&mut candidate_seed);

            let mut local_rng = DeterministicRng::from_seed(candidate_seed);

            for bound in bounds {
                let val = local_rng.gen_range_f64(bound.min, bound.max);
                let me_val = if bound.is_integer {
                    MeValue::Integer(val.round() as i64)
                } else {
                    MeValue::Float(val)
                };
                me_values.insert(bound.id.clone(), me_val);
            }

            let candidate = Candidate {
                id: self.next_id,
                me_values,
                fitness: None,
                generation: self.generation,
                origin: CandidateOrigin::Random,
                rng_seed: candidate_seed,
            };
            self.next_id += 1;
            candidates.push(candidate);
        }

        candidates
    }

    /// Add candidates to the population, culling if over capacity.
    ///
    /// Selection pressure: when the population exceeds max_size,
    /// the weakest candidates (lowest fitness) are removed.
    /// Candidates without fitness scores are culled first.
    pub fn add(&mut self, mut new_candidates: Vec<Candidate>) {
        self.candidates.append(&mut new_candidates);
        self.cull();
    }

    /// Remove weakest candidates to maintain max_size.
    fn cull(&mut self) {
        if self.candidates.len() <= self.max_size {
            return;
        }

        // Sort: evaluated candidates first (by fitness desc),
        // then unevaluated candidates (culled first).
        self.candidates.sort_by(|a, b| {
            match (a.fitness, b.fitness) {
                (Some(fa), Some(fb)) => fb.partial_cmp(&fa).unwrap_or(std::cmp::Ordering::Equal),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
        });

        self.candidates.truncate(self.max_size);
    }

    /// Select the top-K candidates by fitness.
    pub fn top_k(&self, k: usize) -> Vec<&Candidate> {
        let mut sorted: Vec<&Candidate> = self.candidates.iter()
            .filter(|c| c.fitness.is_some())
            .collect();
        sorted.sort_by(|a, b| {
            let fa = a.fitness.unwrap_or(0.0);
            let fb = b.fitness.unwrap_or(0.0);
            fb.partial_cmp(&fa).unwrap_or(std::cmp::Ordering::Equal)
        });
        sorted.truncate(k);
        sorted
    }

    /// Select a random candidate (tournament selection).
    ///
    /// Picks `tournament_size` random candidates and returns the
    /// one with the highest fitness. This balances exploitation
    /// (favoring fit candidates) with exploration (giving weak
    /// candidates a chance).
    pub fn tournament_select(&mut self, tournament_size: usize) -> Option<&Candidate> {
        if self.candidates.is_empty() {
            return None;
        }
        let size = tournament_size.min(self.candidates.len());
        let mut best_idx = self.rng.gen_usize(self.candidates.len());
        let mut best_fitness = self.candidates[best_idx].fitness.unwrap_or(f64::NEG_INFINITY);

        for _ in 1..size {
            let idx = self.rng.gen_usize(self.candidates.len());
            let fitness = self.candidates[idx].fitness.unwrap_or(f64::NEG_INFINITY);
            if fitness > best_fitness {
                best_idx = idx;
                best_fitness = fitness;
            }
        }

        Some(&self.candidates[best_idx])
    }

    /// Compute Shannon entropy of the population (diversity measure).
    ///
    /// Higher entropy = more diverse population (healthy).
    /// Lower entropy = monoculture (dangerous - N component of me-lam).
    ///
    /// Computed by discretizing each ME's values into bins and measuring
    /// the joint entropy of the resulting distribution.
    pub fn diversity(&self, bounds: &[MeBounds], bins: usize) -> f64 {
        if self.candidates.is_empty() || bounds.is_empty() || bins == 0 {
            return 0.0;
        }

        // For simplicity, compute average per-ME entropy
        let mut total_entropy = 0.0;
        let mut counted = 0;

        for bound in bounds {
            let range = bound.max - bound.min;
            if range <= 0.0 {
                continue;
            }
            let bin_width = range / bins as f64;

            // Count candidates in each bin
            let mut bin_counts = vec![0usize; bins];
            let mut total = 0;

            for candidate in &self.candidates {
                if let Some(val) = candidate.me_values.get(&bound.id) {
                    let v = match val {
                        MeValue::Integer(i) => *i as f64,
                        MeValue::Float(f) => *f,
                        _ => continue,
                    };
                    // Clamp to the bound so an out-of-range value (e.g. from a
                    // bounds change or seeded import) lands in an edge bin
                    // instead of being mis-binned or saturating to 0.
                    let v = v.clamp(bound.min, bound.max);
                    let bin = ((v - bound.min) / bin_width).floor() as usize;
                    let bin = bin.min(bins - 1);
                    bin_counts[bin] += 1;
                    total += 1;
                }
            }

            if total == 0 {
                continue;
            }

            // Shannon entropy: -sum(p * log2(p))
            let mut entropy = 0.0;
            for count in &bin_counts {
                if *count > 0 {
                    let p = *count as f64 / total as f64;
                    entropy -= p * p.log2();
                }
            }

            total_entropy += entropy;
            counted += 1;
        }

        if counted > 0 {
            total_entropy / counted as f64
        } else {
            0.0
        }
    }

    /// Advance to the next generation.
    pub fn next_generation(&mut self) {
        self.generation += 1;
    }

    /// Advance to the next hierarchical stage.
    pub fn advance_stage(&mut self) {
        self.stage = match self.stage {
            GenerationStage::LahmuLahamu => GenerationStage::AnsharKishar,
            GenerationStage::AnsharKishar => GenerationStage::Anu,
            GenerationStage::Anu => GenerationStage::Ea,
            GenerationStage::Ea => GenerationStage::Ea, // Terminal
        };
    }

    /// Reset the population (SUHGURIM operation).
    pub fn reset(&mut self, new_seed: [u8; 32]) {
        self.candidates.clear();
        self.generation = 0;
        self.stage = GenerationStage::LahmuLahamu;
        self.next_id = 0;
        self.rng = DeterministicRng::from_seed(new_seed);
    }

    /// Returns the current population size.
    pub fn len(&self) -> usize {
        self.candidates.len()
    }

    /// Returns true if the population is empty.
    pub fn is_empty(&self) -> bool {
        self.candidates.is_empty()
    }

    /// Returns the current generation number.
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// Returns the current generation stage.
    pub fn stage(&self) -> GenerationStage {
        self.stage
    }

    /// Returns a mutable reference to candidates (for fitness updates).
    pub fn candidates_mut(&mut self) -> &mut Vec<Candidate> {
        &mut self.candidates
    }

    /// Returns a reference to all candidates.
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    /// Returns the population's RNG for sub-operations.
    pub fn rng_mut(&mut self) -> &mut DeterministicRng {
        &mut self.rng
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_bounds() -> Vec<MeBounds> {
        vec![
            MeBounds { id: "spatial_dimensions".into(), min: 1.0, max: 26.0, is_integer: true },
            MeBounds { id: "gravity_coupling".into(), min: 1e-45, max: 1.0, is_integer: false },
            MeBounds { id: "compact_dimensions".into(), min: 0.0, max: 22.0, is_integer: true },
        ]
    }

    #[test]
    fn generate_random_candidates() {
        let mut pop = Population::new(100, [42u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(10, &bounds);

        assert_eq!(candidates.len(), 10);
        for c in &candidates {
            assert_eq!(c.generation, 0);
            assert_eq!(c.origin, CandidateOrigin::Random);
            assert!(c.fitness.is_none());
            assert!(c.me_values.contains_key("spatial_dimensions"));
        }
    }

    #[test]
    fn population_culling() {
        let mut pop = Population::new(5, [1u8; 32]);
        let bounds = test_bounds();

        // Add 10 candidates to a pop with max_size 5
        let mut candidates = pop.generate_random(10, &bounds);
        // Give some fitness scores
        for (i, c) in candidates.iter_mut().enumerate() {
            c.fitness = Some(i as f64);
        }
        pop.add(candidates);

        // Should have been culled to 5, keeping the fittest
        assert_eq!(pop.len(), 5);
        for c in pop.candidates() {
            assert!(c.fitness.unwrap() >= 5.0);
        }
    }

    #[test]
    fn top_k_selection() {
        let mut pop = Population::new(100, [7u8; 32]);
        let bounds = test_bounds();
        let mut candidates = pop.generate_random(20, &bounds);
        for (i, c) in candidates.iter_mut().enumerate() {
            c.fitness = Some(i as f64 * 0.1);
        }
        pop.add(candidates);

        let top3 = pop.top_k(3);
        assert_eq!(top3.len(), 3);
        assert!(top3[0].fitness.unwrap() >= top3[1].fitness.unwrap());
        assert!(top3[1].fitness.unwrap() >= top3[2].fitness.unwrap());
    }

    #[test]
    fn diversity_measure() {
        let mut pop = Population::new(100, [13u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(50, &bounds);
        pop.add(candidates);

        let diversity = pop.diversity(&bounds, 10);
        // Random candidates should have reasonable diversity
        assert!(diversity > 0.0);
    }

    #[test]
    fn generation_stages() {
        let mut pop = Population::new(10, [0u8; 32]);
        assert_eq!(pop.stage(), GenerationStage::LahmuLahamu);
        pop.advance_stage();
        assert_eq!(pop.stage(), GenerationStage::AnsharKishar);
        pop.advance_stage();
        assert_eq!(pop.stage(), GenerationStage::Anu);
        pop.advance_stage();
        assert_eq!(pop.stage(), GenerationStage::Ea);
        pop.advance_stage();
        assert_eq!(pop.stage(), GenerationStage::Ea); // Terminal
    }

    #[test]
    fn reset_clears_population() {
        let mut pop = Population::new(100, [1u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(50, &bounds);
        pop.add(candidates);
        assert_eq!(pop.len(), 50);

        pop.reset([99u8; 32]);
        assert_eq!(pop.len(), 0);
        assert_eq!(pop.generation(), 0);
        assert_eq!(pop.stage(), GenerationStage::LahmuLahamu);
    }

    #[test]
    fn population_max_size_one() {
        let mut pop = Population::new(1, [7u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(5, &bounds);
        pop.add(candidates);
        assert_eq!(pop.len(), 1, "should cap at max_size=1");
    }

    #[test]
    fn population_diversity_single_candidate() {
        let mut pop = Population::new(100, [8u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(1, &bounds);
        pop.add(candidates);
        let d = pop.diversity(&bounds, 10);
        // Single candidate: diversity is 0 or very low
        assert!(d >= 0.0);
    }

    #[test]
    fn population_diversity_empty() {
        let pop = Population::new(100, [9u8; 32]);
        let bounds = test_bounds();
        let d = pop.diversity(&bounds, 10);
        assert_eq!(d, 0.0);
    }

    #[test]
    fn tournament_selection_from_small_population() {
        let mut pop = Population::new(100, [10u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(2, &bounds);
        pop.add(candidates);
        // Tournament size larger than population should still work
        let selected = pop.tournament_select(5);
        assert!(selected.is_some());
    }

    #[test]
    fn generate_zero_candidates() {
        let mut pop = Population::new(100, [11u8; 32]);
        let bounds = test_bounds();
        let candidates = pop.generate_random(0, &bounds);
        assert!(candidates.is_empty());
    }
}
