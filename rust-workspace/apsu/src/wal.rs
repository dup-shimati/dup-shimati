//! # WAL - Write-Ahead Log
//!
//! The heart of Apsu. An append-only, hash-chained, CRC-checked
//! log of all decrees ever issued to this Tablet.
//!
//! ## On-Disk Layout
//!
//! ```text
//! data_dir/
//!   segment_000000.wal   (first 64MB)
//!   segment_000001.wal   (next 64MB)
//!   ...
//! ```
//!
//! Each segment file:
//! ```text
//! [SegmentHeader: 28 bytes]
//! [Entry 0: type(1) + spec(4) + len(4) + payload(N) + crc(4) + hash(32)]
//! [Entry 1: ...]
//! ...
//! ```

use zeroize::Zeroizing;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write, Read, Seek, SeekFrom, BufWriter, BufReader};
use std::path::{Path, PathBuf};

use crate::decree::{Decree, DecreeType, SegmentHeader};
use crate::error::{ApsuError, ApsuResult};
use crate::SEGMENT_MAX_SIZE;
use nammu::hash;

/// The WAL (Write-Ahead Log) - Apsu's persistence engine.
///
/// Invariants maintained:
/// - INV-1: Hash chain integrity (every decree links to its parent)
/// - INV-2: Monotonic sequences (no gaps, no reversals)
/// - INV-4: Nam-tar barriers (rollback cannot cross)
///
/// ## Encryption at Rest (G1 fix)
///
/// When `seal_key` is set, payloads are encrypted with XChaCha20-Poly1305
/// BEFORE being written to disk. The encrypt-then-sign model:
///
/// 1. Serialize decree to MessagePack bytes
/// 2. Encrypt payload bytes with `nammu::seal::seal(key, plaintext)`
/// 3. CRC covers the CIPHERTEXT (for corruption detection)
/// 4. BLAKE3 hash covers the PLAINTEXT decree (for chain integrity)
/// 5. Write ciphertext to disk
///
/// On read, the reverse: read ciphertext, verify CRC, decrypt, verify chain.
pub struct Wal {
    /// Root directory for WAL segment files.
    data_dir: PathBuf,
    /// Current segment number.
    current_segment: u32,
    /// Current segment file (raw handle for fsync).
    file_handle: Option<File>,
    /// Current segment file writer (buffered, wraps a dup of file_handle).
    writer: Option<BufWriter<File>>,
    /// Current segment byte offset.
    segment_offset: u64,
    /// Next expected sequence number.
    next_sequence: u64,
    /// Hash of the most recent decree (for chain linking).
    last_hash: Option<hash::Hash>,
    /// Sequence numbers of all nam-tar barriers.
    barriers: Vec<u64>,
    /// Whether the Tablet is dead (DEATH decree issued).
    is_dead: bool,
    /// Maximum payload size in bytes (denial-of-service protection).
    max_payload_size: u32,
    /// Optional encryption key for at-rest encryption.
    /// When Some, all payloads are sealed with XChaCha20-Poly1305.
    seal_key: Option<Zeroizing<[u8; 32]>>,
    /// Set while a write is in flight and left set when it fails.
    write_failed: bool,
    /// When Some, recovery requires every decree to be signed by this holder
    /// and chained to its predecessor, and collects payloads for replay.
    author: Option<[u8; 32]>,
    /// Decree payloads collected during an authored recovery.
    pub(crate) replay: std::collections::VecDeque<Vec<u8>>,
}

impl Drop for Wal {
    fn drop(&mut self) {
        // Flush and sync on drop to prevent data loss.
        if let Some(ref mut w) = self.writer {
            let _ = w.flush();
        }
        if let Some(ref f) = self.file_handle {
            let _ = f.sync_all();
        }
    }
}

/// Maximum allowed payload size (16 MB). Protects against OOM from
/// corrupted length fields. Legitimate decrees are typically < 1 KB.
const DEFAULT_MAX_PAYLOAD_SIZE: u32 = 16 * 1024 * 1024;

impl Wal {
    /// Open or create a WAL in the given directory.
    ///
    /// If the directory contains existing segments, the WAL resumes
    /// from the last valid decree. If empty, a fresh WAL is created.
    pub fn open(data_dir: impl AsRef<Path>) -> ApsuResult<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&data_dir)?;

        let mut wal = Self {
            data_dir,
            current_segment: 0,
            file_handle: None,
            writer: None,
            segment_offset: 0,
            next_sequence: 0,
            last_hash: None,
            barriers: Vec::new(),
            is_dead: false,
            max_payload_size: DEFAULT_MAX_PAYLOAD_SIZE,
            seal_key: None,
            write_failed: false,
            author: None,
            replay: Default::default(),
        };

        // Scan existing segments to recover state
        wal.recover()?;

        Ok(wal)
    }

    /// Open or create an ENCRYPTED WAL.
    ///
    /// All decree payloads are sealed with XChaCha20-Poly1305 using
    /// the provided key. The key should be derived from a holder
    /// passphrase via `nammu::kdf`.
    ///
    /// Existing unencrypted segments can still be read (the recovery
    /// process detects whether each entry is encrypted by attempting
    /// decryption and falling back to plaintext).
    pub fn open_encrypted(data_dir: impl AsRef<Path>, key: [u8; 32]) -> ApsuResult<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&data_dir)?;

        let mut wal = Self {
            data_dir,
            current_segment: 0,
            file_handle: None,
            writer: None,
            segment_offset: 0,
            next_sequence: 0,
            last_hash: None,
            barriers: Vec::new(),
            is_dead: false,
            max_payload_size: DEFAULT_MAX_PAYLOAD_SIZE,
            seal_key: Some(Zeroizing::new(key)),
            write_failed: false,
            author: None,
            replay: Default::default(),
        };

        wal.recover()?;
        Ok(wal)
    }

    /// Open an encrypted WAL that only this holder may have written.
    ///
    /// Fails if any recovered decree has another signer, a bad signature or
    /// a broken chain link. Truncating whole trailing records stays undetected.
    pub fn open_authored(
        data_dir: impl AsRef<Path>,
        key: [u8; 32],
        author: [u8; 32],
    ) -> ApsuResult<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&data_dir)?;

        let mut wal = Self {
            data_dir,
            current_segment: 0,
            file_handle: None,
            writer: None,
            segment_offset: 0,
            next_sequence: 0,
            last_hash: None,
            barriers: Vec::new(),
            is_dead: false,
            max_payload_size: DEFAULT_MAX_PAYLOAD_SIZE,
            seal_key: Some(Zeroizing::new(key)),
            write_failed: false,
            author: Some(author),
            replay: Default::default(),
        };

        wal.recover()?;
        Ok(wal)
    }

    /// Sign and append a Standard ASARU decree holding `payload`.
    pub fn commit(&mut self, holder: &nammu::sign::Keypair, payload: Vec<u8>) -> ApsuResult<hash::Hash> {
        let timestamp_nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        let mut decree = Decree {
            sequence: self.next_sequence,
            timestamp_nanos,
            decree_type: DecreeType::Standard,
            spec_major: 1,
            spec_minor: 0,
            operation: Some(crate::decree::Operation::Asaru),
            parent_hash: self.last_hash,
            holder_key: holder.public_key(),
            payload,
            signature: [0; 64],
        };
        decree.signature = holder.sign(&decree.signable_bytes());
        self.append(&decree)
    }

    /// Check if the WAL is using encryption.
    pub fn is_encrypted(&self) -> bool {
        self.seal_key.is_some()
    }

    /// Append a decree to the WAL.
    ///
    /// Verifies:
    /// - Tablet is not dead
    /// - Sequence number matches expected
    /// - Signature is valid (if required by decree type)
    /// - Parent hash matches last decree's hash
    ///
    /// Returns the BLAKE3 hash of the appended decree.
    pub fn append(&mut self, decree: &Decree) -> ApsuResult<hash::Hash> {
        // Check death state
        if self.is_dead {
            return Err(ApsuError::TabletDead);
        }

        if self.write_failed {
            return Err(ApsuError::Io(std::io::Error::other(
                "an earlier write failed, reopen the log",
            )));
        }

        // Verify sequence
        if decree.sequence != self.next_sequence {
            return Err(ApsuError::SequenceViolation {
                expected: self.next_sequence,
                got: decree.sequence,
            });
        }

        // Verify chain link
        match (&decree.parent_hash, &self.last_hash) {
            (Some(parent), Some(last)) => {
                if parent != last {
                    return Err(ApsuError::ChainBreak {
                        sequence: decree.sequence,
                    });
                }
            }
            (None, None) => {
                // First decree - OK
            }
            (Some(_), None) => {
                return Err(ApsuError::ChainBreak {
                    sequence: decree.sequence,
                });
            }
            (None, Some(_)) => {
                return Err(ApsuError::ChainBreak {
                    sequence: decree.sequence,
                });
            }
        }

        // Verify signature (if required)
        if decree.decree_type.requires_holder_signature() && !decree.verify_signature() {
            return Err(ApsuError::Unauthorized {
                sequence: decree.sequence,
            });
        }

        // Serialize the decree
        let plaintext_bytes = rmp_serde::to_vec(decree)
            .map_err(|e| ApsuError::CodecError {
                reason: format!("serialization failed: {}", e),
            })?;

        // G1 FIX: Encrypt-then-sign. Seal the serialized payload before
        // writing to disk. The BLAKE3 hash covers the PLAINTEXT (for chain
        // integrity), while the CRC covers the CIPHERTEXT (for corruption).
        let payload_bytes = if let Some(ref key) = self.seal_key {
            nammu::seal::seal(key, &plaintext_bytes)
                .map_err(|e| crate::error::ApsuError::CryptoError { reason: e.to_string() })?
        } else {
            plaintext_bytes
        };

        // Recovery refuses anything larger, so writing it would strand the log.
        if payload_bytes.len() > self.max_payload_size as usize {
            return Err(ApsuError::CodecError {
                reason: format!(
                    "record of {} bytes exceeds the maximum {}",
                    payload_bytes.len(), self.max_payload_size
                ),
            });
        }

        // Build the entry prefix (type + spec version) for CRC coverage
        let type_byte = decree.decree_type as u8;
        let spec_bytes_major = decree.spec_major.to_le_bytes();
        let spec_bytes_minor = decree.spec_minor.to_le_bytes();

        // C-2 FIX: CRC covers type + spec + payload (entire entry content)
        let mut crc_hasher = crc32fast::Hasher::new();
        crc_hasher.update(&[type_byte]);
        crc_hasher.update(&spec_bytes_major);
        crc_hasher.update(&spec_bytes_minor);
        crc_hasher.update(&(payload_bytes.len() as u32).to_le_bytes());
        crc_hasher.update(&payload_bytes);
        let crc = crc_hasher.finalize();

        // Compute decree hash (this becomes the next parent_hash)
        let decree_hash = decree.hash();

        // Cleared only once the record is on disk.
        self.write_failed = true;

        // Check if we need a new segment
        let entry_size = 1 + 4 + 4 + payload_bytes.len() + 4 + 32;
        if self.segment_offset + entry_size as u64 > SEGMENT_MAX_SIZE || self.writer.is_none() {
            self.rotate_segment()?;
        }

        // Write the entry
        let writer = self.writer.as_mut()
            .ok_or_else(|| ApsuError::Io(
                std::io::Error::new(std::io::ErrorKind::NotConnected, "WAL writer not initialized")
            ))?;

        // type (1 byte)
        writer.write_all(&[type_byte])?;
        // spec version (4 bytes)
        writer.write_all(&spec_bytes_major)?;
        writer.write_all(&spec_bytes_minor)?;
        // payload length (4 bytes)
        writer.write_all(&(payload_bytes.len() as u32).to_le_bytes())?;
        // payload (N bytes)
        writer.write_all(&payload_bytes)?;
        // CRC32 (4 bytes) - covers type + spec + len + payload
        writer.write_all(&crc.to_le_bytes())?;
        // BLAKE3 hash (32 bytes)
        writer.write_all(&decree_hash)?;

        // Flush BufWriter to OS kernel buffer
        writer.flush()?;

        // C-4 FIX: fsync to force data to disk. The word cannot be reversed,
        // and it cannot be lost to a power failure. Use sync_all (not
        // sync_data) so the appended file length is durable too; fdatasync
        // may omit size metadata on some filesystems, risking loss of the
        // last entry on power failure.
        if let Some(ref f) = self.file_handle {
            f.sync_all()?;
        }

        self.write_failed = false;
        self.segment_offset += entry_size as u64;
        self.next_sequence += 1;
        self.last_hash = Some(decree_hash);

        // Track barriers
        if decree.decree_type.is_rollback_barrier() {
            self.barriers.push(decree.sequence);
        }

        // Track death
        if decree.decree_type == DecreeType::Death {
            self.is_dead = true;
        }

        Ok(decree_hash)
    }

    /// Read a decree by sequence number.
    ///
    /// This is a linear scan (O(n) in segment size).
    /// For production use, the index module provides O(log n) lookup.
    pub fn read(&self, target_sequence: u64) -> ApsuResult<Option<Decree>> {
        for segment_num in 0..=self.current_segment {
            let path = self.segment_path(segment_num);
            if !path.exists() {
                continue;
            }

            let file = File::open(&path)?;
            let mut reader = BufReader::new(file);

            // Skip segment header
            reader.seek(SeekFrom::Start(SegmentHeader::SIZE as u64))?;

            loop {
                // Read entry type
                let mut type_byte = [0u8; 1];
                match reader.read_exact(&mut type_byte) {
                    Ok(()) => {}
                    Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
                    Err(e) => return Err(e.into()),
                }

                // Read spec version (4 bytes)
                let mut spec_bytes = [0u8; 4];
                reader.read_exact(&mut spec_bytes)?;

                // Read payload length
                let mut len_bytes = [0u8; 4];
                reader.read_exact(&mut len_bytes)?;
                let payload_len = u32::from_le_bytes(len_bytes) as usize;

                // C-3 FIX: Reject oversized payloads
                if payload_len as u32 > self.max_payload_size {
                    return Err(ApsuError::CodecError {
                        reason: format!(
                            "payload size {} exceeds maximum {}",
                            payload_len, self.max_payload_size
                        ),
                    });
                }

                // Read payload
                let mut payload = vec![0u8; payload_len];
                reader.read_exact(&mut payload)?;

                // Read CRC32
                let mut crc_bytes = [0u8; 4];
                reader.read_exact(&mut crc_bytes)?;
                let stored_crc = u32::from_le_bytes(crc_bytes);

                // C-2 FIX: CRC covers type + spec + len + payload
                let mut crc_hasher = crc32fast::Hasher::new();
                crc_hasher.update(&type_byte);
                crc_hasher.update(&spec_bytes);
                crc_hasher.update(&len_bytes);
                crc_hasher.update(&payload);
                let computed_crc = crc_hasher.finalize();

                if stored_crc != computed_crc {
                    // H-1 FIX: Return error on CRC failure during read,
                    // not silent skip. Corrupted data must not be served.
                    return Err(ApsuError::CrcMismatch {
                        sequence: target_sequence,
                        expected: stored_crc,
                        actual: computed_crc,
                    });
                }

                // Read BLAKE3 hash (32 bytes)
                let mut stored_hash = [0u8; 32];
                reader.read_exact(&mut stored_hash)?;

                // G1 FIX: Decrypt payload if WAL is encrypted.
                // The CRC was verified against the ciphertext (corruption check).
                // Now decrypt to get the plaintext for deserialization.
                let plaintext = if let Some(ref key) = self.seal_key {
                    nammu::seal::open(key, &payload).map_err(|_| ApsuError::CryptoError {
                        reason: "decryption failed (wrong key or corrupted ciphertext)".into(),
                    })?
                } else {
                    payload
                };

                // Deserialize
                let decree: Decree = rmp_serde::from_slice(&plaintext)
                    .map_err(|e| ApsuError::CodecError {
                        reason: format!("deserialization failed: {}", e),
                    })?;

                // Verify the stored hash matches the recomputed decree hash,
                // mirroring recovery. CRC catches bit-rot in the ciphertext;
                // this catches a record whose hash field was rewritten to
                // match tampered content. Constant-time to avoid leaking
                // where a forged hash first diverges.
                let recomputed = decree.hash();
                if !nammu::security::ct_eq_32(&stored_hash, &recomputed) {
                    return Err(ApsuError::HashMismatch {
                        sequence: decree.sequence,
                    });
                }

                if decree.sequence == target_sequence {
                    return Ok(Some(decree));
                }

                // If we've passed the target, stop searching this segment
                if decree.sequence > target_sequence {
                    break;
                }
            }
        }

        Ok(None)
    }

    /// Returns the next expected sequence number.
    pub fn next_sequence(&self) -> u64 {
        self.next_sequence
    }

    /// Returns the hash of the most recent decree.
    pub fn last_hash(&self) -> Option<&hash::Hash> {
        self.last_hash.as_ref()
    }

    /// Returns whether the Tablet is dead.
    pub fn is_dead(&self) -> bool {
        self.is_dead
    }

    /// Returns the highest nam-tar barrier sequence, if any.
    pub fn latest_barrier(&self) -> Option<u64> {
        self.barriers.last().copied()
    }

    /// Returns the total number of decrees in the WAL.
    pub fn decree_count(&self) -> u64 {
        self.next_sequence
    }

    // --- Internal methods ---

    fn segment_path(&self, segment_num: u32) -> PathBuf {
        self.data_dir.join(format!("segment_{:06}.wal", segment_num))
    }

    /// Copy a segment to a new `.torn` file, never replacing an earlier one.
    fn backup_segment(&self, path: &Path) -> ApsuResult<PathBuf> {
        let mut n = 0u32;
        loop {
            let backup = path.with_extension(match n {
                0 => "wal.torn".to_string(),
                _ => format!("wal.torn.{n}"),
            });
            match OpenOptions::new().write(true).create_new(true).open(&backup) {
                Ok(mut file) => {
                    io::copy(&mut File::open(path)?, &mut file)?;
                    file.sync_all()?;
                    #[cfg(unix)]
                    File::open(&self.data_dir)?.sync_all()?;
                    return Ok(backup);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn rotate_segment(&mut self) -> ApsuResult<()> {
        // Flush and sync current writer
        if let Some(ref mut w) = self.writer {
            w.flush()?;
        }
        if let Some(ref f) = self.file_handle {
            f.sync_all()?;
        }
        self.writer = None;
        self.file_handle = None;

        // If this isn't the first segment, increment
        if self.next_sequence > 0 {
            self.current_segment += 1;
        }

        let path = self.segment_path(self.current_segment);
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;

        // Keep a clone of the file handle for fsync
        let sync_handle = file.try_clone()?;
        let mut writer = BufWriter::new(file);

        // Write segment header
        let header = SegmentHeader::new(self.current_segment, self.next_sequence);
        writer.write_all(&header.to_bytes())?;
        writer.flush()?;
        sync_handle.sync_all()?;

        self.segment_offset = SegmentHeader::SIZE as u64;
        self.writer = Some(writer);
        self.file_handle = Some(sync_handle);

        Ok(())
    }

    fn recover(&mut self) -> ApsuResult<()> {
        // Find existing segment files
        let mut segments: Vec<u32> = Vec::new();
        // A listing error must not pass for an empty log.
        for entry in fs::read_dir(&self.data_dir)? {
            let name = entry?.file_name();
            let name_str = name.to_string_lossy();
            // Parse "segment_NNNNNN.wal" without fixed byte-slicing, which
            // would panic on a shorter or non-ASCII filename.
            if let Some(num) = name_str
                .strip_prefix("segment_")
                .and_then(|s| s.strip_suffix(".wal"))
                .and_then(|s| s.parse::<u32>().ok())
            {
                segments.push(num);
            }
        }
        segments.sort();

        // H-3 FIX: Validate segment ordering (no gaps). This runs before any
        // segment is set aside, so that removal cannot close a gap.
        for i in 1..segments.len() {
            if segments[i] != segments[i - 1] + 1 {
                return Err(ApsuError::InvalidSegment {
                    reason: format!(
                        "segment gap: {} followed by {} (expected {})",
                        segments[i - 1], segments[i], segments[i - 1] + 1
                    ),
                });
            }
        }

        // A crash while creating a segment leaves a short header and no
        // records. A power cut can also leave it at full length but all zeros.
        // Nothing gets removed until the rest of the log has passed.
        let mut leftover = None;
        if let Some(&last) = segments.last() {
            let path = self.segment_path(last);
            let short = fs::metadata(&path)?.len() < SegmentHeader::SIZE as u64;
            let zeroed = !short && segments.len() > 1 && zero_from(&path, 0)?;
            if short || zeroed {
                segments.pop();
                leftover = Some((path, zeroed));
            }
        }

        if segments.is_empty() {
            self.current_segment = 0;
            if let Some((path, _)) = leftover {
                fs::remove_file(path)?;
            }
            return Ok(());
        }

        // Replay all segments to recover state. On a torn or corrupt record
        // we stop replaying entirely: a hash-chained append-only log cannot
        // trust anything past the first break. `corrupt_tail` then signals that
        // the active segment must be truncated to the last good offset before
        // we reopen it for appending, otherwise the next append interleaves new
        // bytes after the leftover garbage and later recoveries silently drop
        // every decree written after it.
        let mut corrupt_tail = false;
        // Set only for an incomplete record at the end of the last segment,
        // the one shape a crash during append leaves behind.
        let mut torn = false;
        'replay: for &seg_num in &segments {
            let path = self.segment_path(seg_num);
            let file = File::open(&path)?;
            let mut reader = BufReader::new(file);

            // Read and validate header
            let mut header_buf = [0u8; SegmentHeader::SIZE];
            reader.read_exact(&mut header_buf)?;
            let header = SegmentHeader::from_bytes(&header_buf);
            if !header.validate_magic() {
                return Err(ApsuError::InvalidSegment {
                    reason: format!("bad magic in segment {}", seg_num),
                });
            }

            self.current_segment = seg_num;
            self.segment_offset = SegmentHeader::SIZE as u64;

            // Read all entries. A clean EOF at an entry boundary ends this
            // segment; a partial read mid-entry is a torn tail (a crash during
            // append), which we treat as a truncatable corrupt tail rather than
            // a hard error.
            loop {
                let mut type_byte = [0u8; 1];
                match reader.read_exact(&mut type_byte) {
                    Ok(()) => {}
                    Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
                    Err(e) => return Err(e.into()),
                }

                // Read the rest of the entry; a mid-entry EOF is a torn tail.
                macro_rules! read_entry {
                    ($buf:expr) => {
                        match reader.read_exact($buf) {
                            Ok(()) => {}
                            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                                tracing::warn!(
                                    "torn record at tail of segment {} (offset {}), truncating",
                                    seg_num, self.segment_offset
                                );
                                corrupt_tail = true;
                                torn = Some(&seg_num) == segments.last();
                                break 'replay;
                            }
                            Err(e) => return Err(e.into()),
                        }
                    };
                }

                let mut spec_bytes = [0u8; 4];
                read_entry!(&mut spec_bytes);

                let mut len_bytes = [0u8; 4];
                read_entry!(&mut len_bytes);
                let payload_len = u32::from_le_bytes(len_bytes) as usize;

                // C-3 FIX: Reject oversized payloads during recovery
                if payload_len as u32 > self.max_payload_size {
                    tracing::error!(
                        "oversized payload ({} bytes) in segment {}, stopping recovery",
                        payload_len, seg_num
                    );
                    corrupt_tail = true;
                    break 'replay;
                }

                let mut payload = vec![0u8; payload_len];
                read_entry!(&mut payload);

                let mut crc_bytes = [0u8; 4];
                read_entry!(&mut crc_bytes);

                let mut stored_hash = [0u8; 32];
                read_entry!(&mut stored_hash);

                // C-2 FIX: CRC covers type + spec + len + payload
                let mut crc_hasher = crc32fast::Hasher::new();
                crc_hasher.update(&type_byte);
                crc_hasher.update(&spec_bytes);
                crc_hasher.update(&len_bytes);
                crc_hasher.update(&payload);
                let stored_crc = u32::from_le_bytes(crc_bytes);
                let computed_crc = crc_hasher.finalize();

                if stored_crc != computed_crc {
                    tracing::error!(
                        "CRC mismatch during recovery in segment {}",
                        seg_num
                    );
                    corrupt_tail = true;
                    break 'replay; // Stop at corruption point
                }

                // G1 FIX: Decrypt payload during recovery if encrypted.
                let plaintext = if let Some(ref key) = self.seal_key {
                    match nammu::seal::open(key, &payload) {
                        Ok(pt) => pt,
                        Err(_) => {
                            // If decryption fails, try as plaintext (mixed mode:
                            // pre-encryption segments in an encrypted WAL).
                            payload.clone()
                        }
                    }
                } else {
                    payload.clone()
                };

                // Deserialize decree
                // The CRC already matched, so this is not a torn write: a
                // wrong or missing key, or a newer format. Fail without
                // truncating.
                let decree: Decree = rmp_serde::from_slice(&plaintext).map_err(|_| {
                    ApsuError::CryptoError {
                        reason: format!(
                            "cannot read an intact record in segment {} (wrong or missing key?)",
                            seg_num
                        ),
                    }
                })?;

                // C-1 FIX: Verify the hash chain during recovery.
                // The stored hash must match the RECOMPUTED hash from
                // the decree content. This prevents an attacker from
                // modifying both the decree and its stored hash.
                let recomputed_hash = decree.hash();
                if !nammu::security::ct_eq_32(&stored_hash, &recomputed_hash) {
                    tracing::error!(
                        "hash mismatch during recovery at sequence {}: \
                         stored hash does not match decree content",
                        decree.sequence
                    );
                    corrupt_tail = true;
                    break 'replay;
                }

                // Also verify the parent chain link
                if let Some(ref parent) = decree.parent_hash {
                    if let Some(ref last) = self.last_hash {
                        if !nammu::security::ct_eq_32(parent, last) {
                            tracing::error!(
                                "chain break during recovery at sequence {}",
                                decree.sequence
                            );
                            corrupt_tail = true;
                            break 'replay;
                        }
                    }
                }

                if let Some(author) = self.author {
                    if decree.holder_key != author || !decree.verify_signature() {
                        return Err(ApsuError::Unauthorized { sequence: decree.sequence });
                    }
                    if decree.sequence != self.next_sequence || decree.parent_hash != self.last_hash {
                        return Err(ApsuError::ChainBreak { sequence: decree.sequence });
                    }
                    if decree.decree_type == DecreeType::Standard
                        && decree.operation == Some(crate::decree::Operation::Asaru)
                    {
                        self.replay.push_back(decree.payload.clone());
                    }
                }

                self.next_sequence = decree.sequence + 1;
                self.last_hash = Some(recomputed_hash);
                if decree.decree_type.is_rollback_barrier() {
                    self.barriers.push(decree.sequence);
                }
                if decree.decree_type == DecreeType::Death {
                    self.is_dead = true;
                }

                let entry_size = 1 + 4 + 4 + payload_len + 4 + 32;
                self.segment_offset += entry_size as u64;
            }
        }

        // Only the end of the last segment can be a torn append: either zeros,
        // or an incomplete record with no intact record behind it. A damaged
        // length field also reads as incomplete, but records follow it.
        if corrupt_tail && segments.last() == Some(&self.current_segment) {
            let path = self.segment_path(self.current_segment);
            torn = zero_from(&path, self.segment_offset)?
                || (torn && !record_follows(&path, self.segment_offset, self.max_payload_size)?);
        }

        // An authored WAL never discards anything but a torn append.
        if corrupt_tail && !torn && self.author.is_some() {
            return Err(ApsuError::InvalidSegment {
                reason: format!(
                    "damaged record in segment {} at offset {}",
                    self.current_segment, self.segment_offset
                ),
            });
        }

        if let Some((path, zeroed)) = leftover {
            // Keep a copy of a zeroed segment in case it is damage instead.
            if zeroed {
                let backup = self.backup_segment(&path)?;
                eprintln!("apsu: removed an empty segment, original saved to {}", backup.display());
            }
            fs::remove_file(&path)?;
        }

        // Open the current segment for appending. If the tail was torn or
        // corrupt, truncate it to the last good offset first so the next append
        // does not write after leftover bytes. `segment_offset` is reset per
        // segment above, so it is the correct truncation point for the active
        // segment.
        if !self.is_dead {
            let path = self.segment_path(self.current_segment);
            if path.exists() {
                if corrupt_tail {
                    // A damaged length field looks like a torn append, so
                    // keep a copy before cutting.
                    let backup = self.backup_segment(&path)?;
                    eprintln!(
                        "apsu: cut an incomplete record, original saved to {}",
                        backup.display()
                    );
                    let f = OpenOptions::new().read(true).write(true).open(&path)?;
                    f.set_len(self.segment_offset)?;
                    f.sync_all()?;
                }
                let file = OpenOptions::new().append(true).open(&path)?;
                let sync_handle = file.try_clone()?;
                self.writer = Some(BufWriter::new(file));
                self.file_handle = Some(sync_handle);
            }
        }

        tracing::info!(
            "WAL recovered: {} decrees, {} segments, {} barriers (hashes redacted)",
            self.next_sequence,
            segments.len(),
            self.barriers.len()
        );

        Ok(())
    }
}

fn read_from(path: &Path, offset: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut rest = Vec::new();
    file.read_to_end(&mut rest)?;
    Ok(rest)
}

fn zero_from(path: &Path, offset: u64) -> io::Result<bool> {
    Ok(read_from(path, offset)?.iter().all(|&b| b == 0))
}

/// Whether a whole record with a matching CRC starts anywhere past `offset`.
fn record_follows(path: &Path, offset: u64, max_payload: u32) -> io::Result<bool> {
    let rest = read_from(path, offset)?;
    // type, spec and length (9 bytes), payload, CRC (4), hash (32)
    Ok((1..rest.len()).any(|start| {
        let record = &rest[start..];
        let Some(len) = record.get(5..9) else { return false };
        let len = u32::from_le_bytes(len.try_into().expect("4 bytes"));
        let body = 9 + len as usize;
        len <= max_payload
            && record.len() >= body + 36
            && crc32fast::hash(&record[..body]).to_le_bytes() == record[body..body + 4]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // The log keeps its seal key for as long as it is open. Fails to compile if
    // that copy stops being wiped on drop.
    const _: fn(&Wal) = |wal| {
        let _: &Option<zeroize::Zeroizing<[u8; 32]>> = &wal.seal_key;
    };
    use crate::decree::{Operation};
    use tempfile::TempDir;

    fn create_test_decree(
        seq: u64,
        parent: Option<hash::Hash>,
    ) -> Decree {
        let kp = nammu::sign::Keypair::from_seed(&[1u8; 32]);
        let mut decree = Decree {
            sequence: seq,
            timestamp_nanos: 1_700_000_000_000_000_000 + seq,
            decree_type: DecreeType::Standard,
            spec_major: 1,
            spec_minor: 0,
            operation: Some(Operation::Asaru),
            parent_hash: parent,
            holder_key: kp.public_key(),
            payload: format!("payload-{}", seq).into_bytes(),
            signature: [0u8; 64],
        };
        let signable = decree.signable_bytes();
        decree.signature = kp.sign(&signable);
        decree
    }

    #[test]
    fn wal_open_empty_directory() {
        let tmp = TempDir::new().unwrap();
        let wal = Wal::open(tmp.path()).unwrap();
        assert_eq!(wal.next_sequence(), 0);
        assert!(wal.last_hash().is_none());
        assert!(!wal.is_dead());
    }

    #[test]
    fn wal_append_single_decree() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();

        let d0 = create_test_decree(0, None);
        let h0 = wal.append(&d0).unwrap();

        assert_eq!(wal.next_sequence(), 1);
        assert_eq!(wal.last_hash(), Some(&h0));
    }

    #[test]
    fn wal_append_chain() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();

        let d0 = create_test_decree(0, None);
        let h0 = wal.append(&d0).unwrap();

        let d1 = create_test_decree(1, Some(h0));
        let h1 = wal.append(&d1).unwrap();

        let d2 = create_test_decree(2, Some(h1));
        wal.append(&d2).unwrap();

        assert_eq!(wal.next_sequence(), 3);
    }

    #[test]
    fn wal_rejects_wrong_sequence() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();

        let d = create_test_decree(5, None); // Should be 0
        assert!(wal.append(&d).is_err());
    }

    #[test]
    fn wal_rejects_broken_chain() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();

        let d0 = create_test_decree(0, None);
        wal.append(&d0).unwrap();

        let d1 = create_test_decree(1, Some([0xAA; 32])); // Wrong parent
        assert!(wal.append(&d1).is_err());
    }

    #[test]
    fn wal_read_back_decree() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();

        let d0 = create_test_decree(0, None);
        let h0 = wal.append(&d0).unwrap();

        let d1 = create_test_decree(1, Some(h0));
        wal.append(&d1).unwrap();

        // Read back
        let read0 = wal.read(0).unwrap().unwrap();
        assert_eq!(read0.sequence, 0);
        assert_eq!(read0.payload, d0.payload);

        let read1 = wal.read(1).unwrap().unwrap();
        assert_eq!(read1.sequence, 1);
    }

    #[test]
    fn wal_recovery_after_reopen() {
        let tmp = TempDir::new().unwrap();

        // Write some decrees
        {
            let mut wal = Wal::open(tmp.path()).unwrap();
            let d0 = create_test_decree(0, None);
            let h0 = wal.append(&d0).unwrap();
            let d1 = create_test_decree(1, Some(h0));
            wal.append(&d1).unwrap();
        }

        // Reopen and verify recovery
        {
            let wal = Wal::open(tmp.path()).unwrap();
            assert_eq!(wal.next_sequence(), 2);
            assert!(wal.last_hash().is_some());
        }
    }

    #[test]
    fn wal_death_prevents_further_writes() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();

        // Write normal decree
        let d0 = create_test_decree(0, None);
        let h0 = wal.append(&d0).unwrap();

        // Write death decree
        let kp = nammu::sign::Keypair::from_seed(&[1u8; 32]);
        let mut death = Decree {
            sequence: 1,
            timestamp_nanos: 1_700_000_000_000_000_001,
            decree_type: DecreeType::Death,
            spec_major: 1,
            spec_minor: 0,
            operation: None,
            parent_hash: Some(h0),
            holder_key: kp.public_key(),
            payload: b"INV-1 violation: chain corrupted".to_vec(),
            signature: [0u8; 64],
        };
        // Death decrees don't require holder signature
        let signable = death.signable_bytes();
        death.signature = kp.sign(&signable);
        wal.append(&death).unwrap();

        assert!(wal.is_dead());

        // Attempt to write another decree - should fail
        let d2 = create_test_decree(2, None);
        assert!(matches!(wal.append(&d2), Err(ApsuError::TabletDead)));
    }

    #[test]
    fn wal_refuses_a_record_it_could_not_read_back() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();
        let mut d = create_test_decree(0, None);
        d.payload = vec![0; DEFAULT_MAX_PAYLOAD_SIZE as usize + 1];
        let kp = nammu::sign::Keypair::from_seed(&[1u8; 32]);
        d.signature = kp.sign(&d.signable_bytes());
        assert!(wal.append(&d).is_err());
        drop(wal);
        assert_eq!(Wal::open(tmp.path()).unwrap().next_sequence(), 0);
    }

    // A failed write can leave part of a record behind. Writing after it would
    // bury that part in the middle of the log.
    #[test]
    fn wal_stops_writing_after_a_failed_write() {
        let tmp = TempDir::new().unwrap();
        let mut wal = Wal::open(tmp.path()).unwrap();
        let d0 = create_test_decree(0, None);
        let h0 = wal.append(&d0).unwrap();
        let path = wal.segment_path(0);
        let read_only = BufWriter::new(File::open(&path).unwrap());
        let good = wal.writer.replace(read_only);
        let d1 = create_test_decree(1, Some(h0));
        assert!(wal.append(&d1).is_err());
        wal.writer = good;
        assert!(wal.append(&d1).is_err(), "wrote again after a failure");
    }
}
