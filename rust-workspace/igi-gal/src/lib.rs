//! # Igi-gal - The Great Eye (Self-Observation)
//!
//! "ud-bi-a nam-lu2-ulu3 igi-gal2-la-am3"
//! "In those days, humanity possessed the great eye"
//!
//! The igi-gal module continuously observes the system's health
//! and computes the me-lam index - the equilibrium signal that
//! determines whether the system is balanced or drifting.
//!
//! ## Me-lam Computation (v4.1 Dual-Path Formula)
//!
//! M(t) = F(t)^(1/3) * H(t)^(2/3)
//!
//! Where:
//!   F(t) = min(E, D, N, C, I)  - floor signal (weakest link)
//!   H(t) = (E * D * N * C * I)^(1/5) - harmony signal (geometric mean)
//!
//! This ensures any single critically low component drags the
//! me-lam down, while overall health still matters.

#![warn(missing_docs)]

use serde::{Serialize, Deserialize};

/// The five component signals of the me-lam index.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MeLamComponents {
    /// Exploration efficiency: fraction of Tiamat candidates passing Annuna.
    pub exploration_efficiency: f64,
    /// Discovery rate: new viable configs per unit time, normalized.
    pub discovery_rate: f64,
    /// Novelty distribution: Shannon entropy of viable population.
    pub novelty_distribution: f64,
    /// Convergence signal: rate of change of best viability score.
    pub convergence_signal: f64,
    /// Integrity signal: fraction of gar-za checks passing.
    pub integrity_signal: f64,
}

impl MeLamComponents {
    /// Create components, clamping all to [0, 1].
    pub fn new(e: f64, d: f64, n: f64, c: f64, i: f64) -> Self {
        Self {
            exploration_efficiency: e.clamp(0.0, 1.0),
            discovery_rate: d.clamp(0.0, 1.0),
            novelty_distribution: n.clamp(0.0, 1.0),
            convergence_signal: c.clamp(0.0, 1.0),
            integrity_signal: i.clamp(0.0, 1.0),
        }
    }

    /// Returns all five components as an array.
    pub fn as_array(&self) -> [f64; 5] {
        [
            self.exploration_efficiency,
            self.discovery_rate,
            self.novelty_distribution,
            self.convergence_signal,
            self.integrity_signal,
        ]
    }

    /// Identify which component is the minimum (the floor).
    pub fn min_component(&self) -> (&'static str, f64) {
        let arr = self.as_array();
        let names = ["E (exploration)", "D (discovery)", "N (novelty)", "C (convergence)", "I (integrity)"];
        let min_idx = arr.iter()
            .enumerate()
            .min_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
            .unwrap_or(0);
        (names[min_idx], arr[min_idx])
    }
}

/// Compute the me-lam index from components (v4.1 dual-path formula).
///
/// M = F^(1/3) * H^(2/3)
/// where F = min(components), H = geometric_mean(components)
///
/// Properties:
/// - Single zero component -> M = 0.0 (dead system)
/// - Balanced [0.7, 0.7, 0.7, 0.7, 0.7] -> M = 0.70
/// - Monoculture [0.9, 0.9, 0.1, 0.1, 1.0] -> M = 0.22 (crisis)
pub fn compute_me_lam(components: &MeLamComponents) -> f64 {
    let arr = components.as_array();

    // Floor: minimum component
    let floor = arr.iter().cloned().fold(f64::INFINITY, f64::min);

    // Harmony: geometric mean
    let product: f64 = arr.iter().product();

    // Geometric mean = product^(1/5)
    // Handle zero: if any component is zero, product is zero
    let harmony = if product > 0.0 {
        product.powf(1.0 / 5.0)
    } else {
        0.0
    };

    // Combined: F^(1/3) * H^(2/3)
    if floor <= 0.0 || harmony <= 0.0 {
        return 0.0;
    }

    floor.powf(1.0 / 3.0) * harmony.powf(2.0 / 3.0)
}

/// Me-lam health status categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeLamStatus {
    /// M = 0.0: System is dead or has a zero component.
    Dead,
    /// M < 0.3: System is in crisis. Immediate intervention needed.
    Crisis,
    /// M in [0.3, 0.4): System is stressed. Automatic restoring active.
    Stressed,
    /// M in [0.4, 0.7]: System is healthy. Target range.
    Healthy,
    /// M in (0.7, 0.8]: System is overheated. Cooling recommended.
    Overheated,
    /// M > 0.8: System is in transient peak. Unsustainable.
    Peak,
}

impl std::fmt::Display for MeLamStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dead => write!(f, "DEAD"),
            Self::Crisis => write!(f, "CRISIS"),
            Self::Stressed => write!(f, "STRESSED"),
            Self::Healthy => write!(f, "HEALTHY"),
            Self::Overheated => write!(f, "OVERHEATED"),
            Self::Peak => write!(f, "PEAK"),
        }
    }
}

/// Classify a me-lam value into a health status.
pub fn classify_me_lam(me_lam: f64) -> MeLamStatus {
    if me_lam <= 0.0 {
        MeLamStatus::Dead
    } else if me_lam < 0.3 {
        MeLamStatus::Crisis
    } else if me_lam < 0.4 {
        MeLamStatus::Stressed
    } else if me_lam <= 0.7 {
        MeLamStatus::Healthy
    } else if me_lam <= 0.8 {
        MeLamStatus::Overheated
    } else {
        MeLamStatus::Peak
    }
}

/// Recommended restoring action based on the weakest component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoringAction {
    /// No action needed. System is healthy.
    None,
    /// Tighten mutation bounds (E is low - Tiamat generating garbage).
    TightenMutations,
    /// Increase temperature (D is low - not finding new things).
    HeatUp,
    /// Inject diversity (N is low - monoculture crisis).
    InjectDiversity,
    /// Decrease temperature (C is low - not converging).
    CoolDown,
    /// Halt exploration, run full audit (I is low - system degrading).
    HaltAndAudit,
    /// System is dead. No restoring action possible.
    Dead,
}

/// Determine the appropriate restoring action from v4.1 spec.
pub fn determine_restoring_action(
    components: &MeLamComponents,
    me_lam: f64,
) -> RestoringAction {
    let status = classify_me_lam(me_lam);

    match status {
        MeLamStatus::Dead => RestoringAction::Dead,
        MeLamStatus::Healthy => RestoringAction::None,
        _ => {
            // Identify weakest component and prescribe targeted fix
            let (name, _value) = components.min_component();
            match name {
                "E (exploration)" => RestoringAction::TightenMutations,
                "D (discovery)" => RestoringAction::HeatUp,
                "N (novelty)" => RestoringAction::InjectDiversity,
                "C (convergence)" => RestoringAction::CoolDown,
                "I (integrity)" => RestoringAction::HaltAndAudit,
                _ => RestoringAction::None,
            }
        }
    }
}

/// System maturity level (from v4.0 stability spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaturityLevel {
    /// < 1,000 decrees, < 30 days.
    Nascent,
    /// < 100K decrees, < 1 year.
    Growing,
    /// < 10M decrees, < 10 years.
    Mature,
    /// < 1B decrees, < 100 years.
    Ancient,
    /// No holder activity for > 1 year.
    Dormant,
}

/// Determine system maturity from decree count and age.
pub fn determine_maturity(decree_count: u64, age_days: u64, holder_absent_days: u64) -> MaturityLevel {
    if holder_absent_days > 365 {
        return MaturityLevel::Dormant;
    }
    if decree_count < 1_000 && age_days < 30 {
        MaturityLevel::Nascent
    } else if decree_count < 100_000 && age_days < 365 {
        MaturityLevel::Growing
    } else if decree_count < 10_000_000 && age_days < 3650 {
        MaturityLevel::Mature
    } else {
        MaturityLevel::Ancient
    }
}

/// Number of proof-of-understanding challenges based on maturity.
pub fn challenge_count(maturity: MaturityLevel) -> u32 {
    match maturity {
        MaturityLevel::Nascent => 3,
        MaturityLevel::Growing => 7,
        MaturityLevel::Mature => 15,
        MaturityLevel::Ancient => 30,
        MaturityLevel::Dormant => 20, // maturity-based + 5
    }
}

/// Crypto health assessment (from v4.1 spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CryptoHealth {
    /// Algorithm well within expected lifetime.
    Fresh,
    /// System age > 50% of expected lifetime.
    Aging,
    /// System age > 80% of expected lifetime.
    Deprecated,
    /// System age > 100% of expected lifetime.
    Vulnerable,
}

/// Assess crypto health based on system age and algorithm lifetime.
pub fn assess_crypto_health(system_age_years: f64, expected_lifetime_years: u32) -> CryptoHealth {
    if expected_lifetime_years == 0 {
        // No lifetime to measure against (division would be Inf/NaN); fail
        // closed and treat the algorithm as expired.
        return CryptoHealth::Vulnerable;
    }
    let ratio = system_age_years / expected_lifetime_years as f64;
    if ratio < 0.5 {
        CryptoHealth::Fresh
    } else if ratio < 0.8 {
        CryptoHealth::Aging
    } else if ratio < 1.0 {
        CryptoHealth::Deprecated
    } else {
        CryptoHealth::Vulnerable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_healthy_system() {
        let c = MeLamComponents::new(0.7, 0.7, 0.7, 0.7, 0.7);
        let m = compute_me_lam(&c);
        assert!((m - 0.7).abs() < 0.01, "expected ~0.70, got {}", m);
        assert_eq!(classify_me_lam(m), MeLamStatus::Healthy);
    }

    #[test]
    fn monoculture_crisis() {
        let c = MeLamComponents::new(0.9, 0.9, 0.1, 0.1, 1.0);
        let m = compute_me_lam(&c);
        assert!(m < 0.3, "expected < 0.30 (crisis), got {}", m);
        assert_eq!(classify_me_lam(m), MeLamStatus::Crisis);
    }

    #[test]
    fn single_zero_is_dead() {
        let c = MeLamComponents::new(0.8, 0.8, 0.8, 0.8, 0.0);
        let m = compute_me_lam(&c);
        assert_eq!(m, 0.0);
        assert_eq!(classify_me_lam(m), MeLamStatus::Dead);
    }

    #[test]
    fn exploration_heavy() {
        let c = MeLamComponents::new(0.3, 0.8, 0.9, 0.2, 0.95);
        let m = compute_me_lam(&c);
        assert!(m < 0.4, "expected stressed/crisis, got {}", m);
    }

    #[test]
    fn apsu_crystallization() {
        let c = MeLamComponents::new(0.95, 0.1, 0.1, 0.9, 0.95);
        let m = compute_me_lam(&c);
        assert!(m < 0.3, "expected crisis (stagnation), got {}", m);
    }

    #[test]
    fn restoring_action_targets_weakest() {
        let c = MeLamComponents::new(0.8, 0.8, 0.1, 0.8, 0.9);
        let m = compute_me_lam(&c);
        let action = determine_restoring_action(&c, m);
        assert_eq!(action, RestoringAction::InjectDiversity);
    }

    #[test]
    fn restoring_action_none_when_healthy() {
        let c = MeLamComponents::new(0.6, 0.6, 0.6, 0.6, 0.6);
        let m = compute_me_lam(&c);
        let action = determine_restoring_action(&c, m);
        assert_eq!(action, RestoringAction::None);
    }

    #[test]
    fn crypto_health_aging() {
        assert_eq!(assess_crypto_health(5.0, 30), CryptoHealth::Fresh);
        assert_eq!(assess_crypto_health(16.0, 30), CryptoHealth::Aging);
        assert_eq!(assess_crypto_health(25.0, 30), CryptoHealth::Deprecated);
        assert_eq!(assess_crypto_health(35.0, 30), CryptoHealth::Vulnerable);
    }

    #[test]
    fn maturity_levels() {
        assert_eq!(determine_maturity(100, 10, 0), MaturityLevel::Nascent);
        assert_eq!(determine_maturity(50_000, 200, 0), MaturityLevel::Growing);
        assert_eq!(determine_maturity(5_000_000, 2000, 0), MaturityLevel::Mature);
        assert_eq!(determine_maturity(500_000_000, 20000, 0), MaturityLevel::Ancient);
        assert_eq!(determine_maturity(100, 10, 400), MaturityLevel::Dormant);
    }

    #[test]
    fn challenge_counts() {
        assert_eq!(challenge_count(MaturityLevel::Nascent), 3);
        assert_eq!(challenge_count(MaturityLevel::Ancient), 30);
        assert_eq!(challenge_count(MaturityLevel::Dormant), 20);
    }
}

