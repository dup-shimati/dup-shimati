//! # Batched Fsync - Write Group API
//!
//! The per-decree fsync target (75us) is physically unreachable on
//! commodity hardware (NVMe fsync alone: 50-200us). This module
//! provides batched fsync: accumulate N decrees, then flush+sync
//! the entire batch.
//!
//! ## Durability Trade-off
//!
//! Individual decrees are logically committed (hash chain computed)
//! but physically at risk until the batch is synced. On power failure,
//! the last batch (up to batch_size decrees or batch_timeout_ms) may
//! be lost. The WAL recovery will detect and discard any incomplete
//! batch via CRC/hash chain verification.
//!
//! ## Usage
//!
//! ```ignore
//! let mut batch = WriteBatch::new(&mut wal, BatchConfig::default());
//! batch.append(decree1)?;  // Buffered, no fsync
//! batch.append(decree2)?;  // Buffered, no fsync
//! batch.commit()?;         // Flush + fsync all at once
//! ```

use std::time::{Duration, Instant};

/// Configuration for batched fsync behavior.
#[derive(Debug, Clone)]
pub struct BatchConfig {
    /// Maximum decrees per batch before auto-commit.
    pub max_batch_size: usize,
    /// Maximum time before auto-commit (milliseconds).
    pub max_batch_timeout_ms: u64,
    /// Force per-decree fsync (paranoid mode).
    /// When true, every append is immediately fsynced.
    pub paranoid: bool,
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self {
            max_batch_size: 10,
            max_batch_timeout_ms: 10,
            paranoid: false,
        }
    }
}

impl BatchConfig {
    /// Create a paranoid config (per-decree fsync).
    pub fn paranoid() -> Self {
        Self {
            max_batch_size: 1,
            max_batch_timeout_ms: 0,
            paranoid: true,
        }
    }

    /// Create a high-throughput config.
    pub fn high_throughput() -> Self {
        Self {
            max_batch_size: 100,
            max_batch_timeout_ms: 50,
            paranoid: false,
        }
    }
}

/// Tracks the state of a pending write batch.
#[derive(Debug)]
pub struct BatchState {
    /// Number of decrees in the current uncommitted batch.
    pub pending_count: usize,
    /// When the current batch started.
    pub batch_start: Option<Instant>,
    /// Total batches committed in this session.
    pub total_batches: u64,
    /// Total decrees committed in this session.
    pub total_committed: u64,
    /// Configuration.
    pub config: BatchConfig,
}

impl BatchState {
    /// Create a new batch state.
    pub fn new(config: BatchConfig) -> Self {
        Self {
            pending_count: 0,
            batch_start: None,
            total_batches: 0,
            total_committed: 0,
            config,
        }
    }

    /// Record a decree write (before fsync).
    pub fn record_write(&mut self) {
        if self.batch_start.is_none() {
            self.batch_start = Some(Instant::now());
        }
        self.pending_count += 1;
    }

    /// Check if the batch should be committed now.
    pub fn should_commit(&self) -> bool {
        if self.config.paranoid {
            return self.pending_count > 0;
        }
        if self.pending_count >= self.config.max_batch_size {
            return true;
        }
        if let Some(start) = self.batch_start {
            let elapsed = start.elapsed();
            if elapsed >= Duration::from_millis(self.config.max_batch_timeout_ms) {
                return true;
            }
        }
        false
    }

    /// Record a successful commit (after fsync).
    pub fn record_commit(&mut self) {
        self.total_committed += self.pending_count as u64;
        self.total_batches += 1;
        self.pending_count = 0;
        self.batch_start = None;
    }

    /// Time remaining before timeout-triggered commit.
    pub fn time_until_timeout(&self) -> Option<Duration> {
        if self.config.paranoid || self.pending_count == 0 {
            return None;
        }
        self.batch_start.map(|start| {
            let timeout = Duration::from_millis(self.config.max_batch_timeout_ms);
            let elapsed = start.elapsed();
            if elapsed >= timeout {
                Duration::ZERO
            } else {
                timeout - elapsed
            }
        })
    }

    /// Average decrees per batch.
    pub fn avg_batch_size(&self) -> f64 {
        if self.total_batches == 0 {
            return 0.0;
        }
        self.total_committed as f64 / self.total_batches as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn default_config() {
        let cfg = BatchConfig::default();
        assert_eq!(cfg.max_batch_size, 10);
        assert_eq!(cfg.max_batch_timeout_ms, 10);
        assert!(!cfg.paranoid);
    }

    #[test]
    fn paranoid_commits_every_decree() {
        let mut state = BatchState::new(BatchConfig::paranoid());
        assert!(!state.should_commit()); // Nothing pending
        state.record_write();
        assert!(state.should_commit()); // Immediately
    }

    #[test]
    fn batch_commits_at_max_size() {
        let mut state = BatchState::new(BatchConfig {
            max_batch_size: 3,
            max_batch_timeout_ms: 10000,
            paranoid: false,
        });
        state.record_write();
        assert!(!state.should_commit());
        state.record_write();
        assert!(!state.should_commit());
        state.record_write();
        assert!(state.should_commit()); // Hit max_batch_size
    }

    #[test]
    fn batch_commits_at_timeout() {
        let mut state = BatchState::new(BatchConfig {
            max_batch_size: 1000,
            max_batch_timeout_ms: 5,
            paranoid: false,
        });
        state.record_write();
        assert!(!state.should_commit());
        sleep(Duration::from_millis(10));
        assert!(state.should_commit()); // Timeout expired
    }

    #[test]
    fn commit_resets_state() {
        let mut state = BatchState::new(BatchConfig::default());
        state.record_write();
        state.record_write();
        state.record_commit();
        assert_eq!(state.pending_count, 0);
        assert_eq!(state.total_committed, 2);
        assert_eq!(state.total_batches, 1);
        assert!(state.batch_start.is_none());
    }

    #[test]
    fn avg_batch_size_tracking() {
        let mut state = BatchState::new(BatchConfig::default());
        // Batch 1: 5 decrees
        for _ in 0..5 { state.record_write(); }
        state.record_commit();
        // Batch 2: 3 decrees
        for _ in 0..3 { state.record_write(); }
        state.record_commit();

        assert!((state.avg_batch_size() - 4.0).abs() < 0.01);
    }

    #[test]
    fn time_until_timeout() {
        let mut state = BatchState::new(BatchConfig {
            max_batch_size: 100,
            max_batch_timeout_ms: 100,
            paranoid: false,
        });
        assert!(state.time_until_timeout().is_none()); // No pending
        state.record_write();
        let remaining = state.time_until_timeout().unwrap();
        assert!(remaining > Duration::ZERO);
        assert!(remaining <= Duration::from_millis(100));
    }
}
