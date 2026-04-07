//! # Index - In-Memory B-Tree for Decree Lookup
//!
//! Provides O(log n) lookup of decrees by sequence number.
//! The index is rebuilt from the WAL on cold start and maintained
//! incrementally during operation.
//!
//! The index maps: sequence_number -> (segment_number, byte_offset)
//!
//! This is a TRANSIENT structure - it is never persisted to disk.
//! If lost (crash, restart), it is rebuilt from the WAL in O(n) time.
//! For a WAL with 10M decrees, rebuild takes < 500ms on NVMe.
//!
//! After a nam-shub (metabolic cycle), the index is rebuilt from
//! the Crystal forward, making cold start proportional to post-Crystal
//! decree count, not total historical count.

use std::collections::BTreeMap;

/// A location reference pointing to a decree within the WAL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecreeLocation {
    /// Which segment file contains this decree.
    pub segment_number: u32,
    /// Byte offset within the segment file where this entry begins.
    /// Points to the type byte of the WAL entry.
    pub byte_offset: u64,
    /// Size of the complete WAL entry in bytes (for seeking past it).
    pub entry_size: u32,
}

/// In-memory index over the WAL decree chain.
///
/// Uses a BTreeMap for O(log n) lookup by sequence number.
/// BTreeMap is chosen over HashMap because:
/// - Sequence numbers are monotonic - range queries are useful
///   (e.g., "all decrees between seq 1000 and 2000")
/// - Iteration order matches insertion order (useful for audits)
/// - Memory layout is cache-friendly for sequential scans
pub struct Index {
    /// Primary index: sequence -> location.
    entries: BTreeMap<u64, DecreeLocation>,
    /// Highest indexed sequence number.
    max_sequence: Option<u64>,
    /// Sequence numbers of all rollback barriers (nam-tar, crystal, etc.)
    barriers: Vec<u64>,
}

impl Index {
    /// Create a new empty index.
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            max_sequence: None,
            barriers: Vec::new(),
        }
    }

    /// Insert a decree location into the index.
    ///
    /// Called during WAL recovery (bulk rebuild) and after each
    /// successful append (incremental update).
    pub fn insert(
        &mut self,
        sequence: u64,
        location: DecreeLocation,
        is_barrier: bool,
    ) {
        self.entries.insert(sequence, location);
        self.max_sequence = Some(
            self.max_sequence.map_or(sequence, |m| m.max(sequence))
        );
        if is_barrier {
            self.barriers.push(sequence);
        }
    }

    /// Look up a decree's location by sequence number.
    /// Returns None if the sequence is not indexed.
    pub fn get(&self, sequence: u64) -> Option<&DecreeLocation> {
        self.entries.get(&sequence)
    }

    /// Return all decree locations in a sequence range (inclusive).
    pub fn range(
        &self,
        start: u64,
        end: u64,
    ) -> impl Iterator<Item = (&u64, &DecreeLocation)> {
        self.entries.range(start..=end)
    }

    /// Returns the highest indexed sequence number, or None if empty.
    pub fn max_sequence(&self) -> Option<u64> {
        self.max_sequence
    }

    /// Returns the total number of indexed decrees.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns true if the index is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the latest rollback barrier sequence, if any.
    ///
    /// Rollback operations cannot target a sequence at or before
    /// the latest barrier.
    pub fn latest_barrier(&self) -> Option<u64> {
        self.barriers.last().copied()
    }

    /// Returns all barrier sequences.
    pub fn barriers(&self) -> &[u64] {
        &self.barriers
    }

    /// Find the nearest barrier AFTER a given sequence.
    ///
    /// Used to determine: "if I rollback to seq X, is there a
    /// barrier between X and the current head that blocks me?"
    pub fn next_barrier_after(&self, sequence: u64) -> Option<u64> {
        self.barriers.iter().copied().find(|&b| b > sequence)
    }

    /// Clear the entire index (used before a full rebuild).
    pub fn clear(&mut self) {
        self.entries.clear();
        self.max_sequence = None;
        self.barriers.clear();
    }

    /// Truncate the index to a given sequence number.
    ///
    /// Removes all entries with sequence > target.
    /// Used during rollback to reset the index to a prior state.
    /// Does NOT remove barriers (they are permanent).
    pub fn truncate_to(&mut self, target_sequence: u64) {
        // BTreeMap::split_off returns everything >= key
        let removed = self.entries.split_off(&(target_sequence + 1));
        drop(removed);
        self.max_sequence = self.entries.keys().last().copied();
    }

    /// Approximate memory usage in bytes.
    ///
    /// Each BTreeMap entry is ~(8 + 16 + overhead) bytes.
    /// Used by igi-gal for storage pressure monitoring.
    pub fn memory_usage_bytes(&self) -> usize {
        // BTreeMap node overhead is approximately 64 bytes per node,
        // with ~11 entries per node (B=6 in Rust's BTreeMap).
        // Per entry: key(8) + value(16) + pointer overhead(~8) = ~32 bytes
        // Plus node overhead amortized: ~6 bytes per entry
        self.entries.len() * 38 + self.barriers.len() * 8
    }
}

impl Default for Index {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(seg: u32, offset: u64) -> DecreeLocation {
        DecreeLocation {
            segment_number: seg,
            byte_offset: offset,
            entry_size: 200,
        }
    }

    #[test]
    fn empty_index() {
        let idx = Index::new();
        assert!(idx.is_empty());
        assert_eq!(idx.len(), 0);
        assert_eq!(idx.max_sequence(), None);
        assert!(idx.get(0).is_none());
    }

    #[test]
    fn insert_and_lookup() {
        let mut idx = Index::new();
        idx.insert(0, loc(0, 28), false);
        idx.insert(1, loc(0, 300), false);
        idx.insert(2, loc(0, 600), true); // barrier

        assert_eq!(idx.len(), 3);
        assert_eq!(idx.max_sequence(), Some(2));
        assert_eq!(idx.get(0).unwrap().byte_offset, 28);
        assert_eq!(idx.get(1).unwrap().byte_offset, 300);
        assert!(idx.get(99).is_none());
    }

    #[test]
    fn range_query() {
        let mut idx = Index::new();
        for i in 0..100 {
            idx.insert(i, loc(0, i * 200 + 28), false);
        }
        let results: Vec<_> = idx.range(10, 15).collect();
        assert_eq!(results.len(), 6); // 10, 11, 12, 13, 14, 15
        assert_eq!(*results[0].0, 10);
        assert_eq!(*results[5].0, 15);
    }

    #[test]
    fn barrier_tracking() {
        let mut idx = Index::new();
        idx.insert(0, loc(0, 28), false);
        idx.insert(1, loc(0, 300), true);  // barrier
        idx.insert(2, loc(0, 600), false);
        idx.insert(3, loc(0, 900), true);  // barrier

        assert_eq!(idx.latest_barrier(), Some(3));
        assert_eq!(idx.barriers(), &[1, 3]);
        assert_eq!(idx.next_barrier_after(0), Some(1));
        assert_eq!(idx.next_barrier_after(1), Some(3));
        assert_eq!(idx.next_barrier_after(3), None);
    }

    #[test]
    fn truncate() {
        let mut idx = Index::new();
        for i in 0..10 {
            idx.insert(i, loc(0, i * 200 + 28), false);
        }
        assert_eq!(idx.len(), 10);

        idx.truncate_to(5);
        assert_eq!(idx.len(), 6); // 0..=5
        assert_eq!(idx.max_sequence(), Some(5));
        assert!(idx.get(6).is_none());
    }

    #[test]
    fn memory_usage_scales() {
        let mut idx = Index::new();
        let empty_usage = idx.memory_usage_bytes();
        for i in 0..1000 {
            idx.insert(i, loc(0, i * 200), false);
        }
        let full_usage = idx.memory_usage_bytes();
        assert!(full_usage > empty_usage);
        // Roughly 38 bytes per entry -> ~38,000 for 1000 entries
        assert!(full_usage > 30_000);
        assert!(full_usage < 50_000);
    }
}
