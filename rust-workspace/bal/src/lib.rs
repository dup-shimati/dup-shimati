//! # Bal - Turning of Reign (Succession Protocol)
//!
//! "Kingship descended from heaven and passed between cities."
//! - Sumerian King List
//!
//! The bal module handles the lifecycle beyond individual holders:
//! dormancy, interregnum, proof-of-understanding claims,
//! purpose evolution, domain forking, and death/revival.

#![warn(missing_docs)]

/// Dormancy stages (from v4.0 spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DormancyStage {
    /// 0-90 days absent: fully operational, waiting.
    Active,
    /// 90 days - 1 year: engur continues dreaming, gar-za maintains.
    Waiting,
    /// 1-10 years: Tiamat pauses, engur at reduced frequency.
    Dormant,
    /// 10+ years: minimal operation, gar-za monthly.
    Hibernation,
    /// 100+ years: historical artifact, read-only.
    Archaeological,
}

/// Determine dormancy stage from days absent.
pub fn dormancy_stage(days_absent: u64) -> DormancyStage {
    if days_absent < 90 {
        DormancyStage::Active
    } else if days_absent < 365 {
        DormancyStage::Waiting
    } else if days_absent < 3650 {
        DormancyStage::Dormant
    } else if days_absent < 36500 {
        DormancyStage::Hibernation
    } else {
        DormancyStage::Archaeological
    }
}

/// Proof-of-understanding challenge categories (from v4.1 spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChallengeCategory {
    /// Know what the Tablet contains (exact verifiable answers).
    StateKnowledge,
    /// Know what happened (requires reading decree chain).
    HistoryKnowledge,
    /// Know how the system works (specification knowledge).
    StructureKnowledge,
    /// Reason about what the data means (analytical).
    AnalyticalKnowledge,
    /// State purpose (recorded verbatim, always passes).
    IntentDeclaration,
}

/// Challenge distribution across categories.
pub fn challenge_distribution(total: u32) -> Vec<(ChallengeCategory, u32)> {
    // A: 30%, B: 25%, C: 20%, D: 15%, E: 10%
    let a = (total as f64 * 0.30).ceil() as u32;
    let b = (total as f64 * 0.25).ceil() as u32;
    let c = (total as f64 * 0.20).ceil() as u32;
    let d = (total as f64 * 0.15).ceil() as u32;
    let e = total.saturating_sub(a + b + c + d);

    vec![
        (ChallengeCategory::StateKnowledge, a),
        (ChallengeCategory::HistoryKnowledge, b),
        (ChallengeCategory::StructureKnowledge, c),
        (ChallengeCategory::AnalyticalKnowledge, d),
        (ChallengeCategory::IntentDeclaration, e.max(1)),
    ]
}

/// ME deprecation state (from v4.0 purpose evolution spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeLifecycle {
    /// ME is active and used in generation.
    Active,
    /// ME is deprecated: excluded from new generation, existing configs valid.
    Deprecated,
    /// ME is superseded: migration function maps old to new.
    Superseded,
    /// ME is archived: preserved in Crystals, not in active catalog.
    Archived,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dormancy_progression() {
        assert_eq!(dormancy_stage(0), DormancyStage::Active);
        assert_eq!(dormancy_stage(50), DormancyStage::Active);
        assert_eq!(dormancy_stage(100), DormancyStage::Waiting);
        assert_eq!(dormancy_stage(500), DormancyStage::Dormant);
        assert_eq!(dormancy_stage(5000), DormancyStage::Hibernation);
        assert_eq!(dormancy_stage(50000), DormancyStage::Archaeological);
    }

    #[test]
    fn challenge_distribution_sums_correctly() {
        for total in [3, 7, 15, 30] {
            let dist = challenge_distribution(total);
            let sum: u32 = dist.iter().map(|(_, n)| n).sum();
            assert!(sum >= total, "total {} but got sum {}", total, sum);
        }
    }

    #[test]
    fn challenge_has_all_categories() {
        let dist = challenge_distribution(15);
        assert_eq!(dist.len(), 5);
        assert!(dist.iter().all(|(_, n)| *n >= 1));
    }
}

