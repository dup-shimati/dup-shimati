//! # Decree - The Atomic Unit of State Change
//!
//! A decree is a single, immutable, signed entry in the Abzu WAL.
//! Once written, a decree cannot be modified or deleted.
//! "The word cannot be reversed."
//!
//! ## Binary Format (Spec v1.0)
//!
//! ```text
//! +--------+----------+--------+---------+-------+--------+
//! | type   | spec_ver | length | payload | crc32 | blake3 |
//! | 1 byte | 4 bytes  | 4 bytes| N bytes | 4 bytes| 32 bytes|
//! +--------+----------+--------+---------+-------+--------+
//! ```
//!
//! Total overhead per decree: 45 bytes + payload size.
//!
//! ## Decree Types
//!
//! | Type Byte | Name            | Description                    |
//! |-----------|-----------------|--------------------------------|
//! | 0x01      | Standard        | Normal ME-modifying decree      |
//! | 0x02      | TiamatCandidate | Exploration candidate (Tiamat) |
//! | 0x03      | SnapshotMarker  | Snapshot reference point        |
//! | 0x04      | GateTransition  | Gate traversal record           |
//! | 0x05      | ForkPoint       | Turtle trap fork marker         |
//! | 0x06      | Crystal         | Metabolic cycle crystal (nam-shub)|
//! | 0x07      | NamTar          | Irreversible fate-cut decree    |
//! | 0x08      | CryptoMigration | Algorithm transition bridge     |
//! | 0x09      | Amendment       | Specification amendment         |
//! | 0xFE      | Interregnum     | Self-issued holder absence      |
//! | 0xFF      | Death           | Terminal decree (system dead)   |

use serde::{Serialize, Deserialize};
use nammu::hash::{self, Hash};
use nammu::sign::{VERIFYING_KEY_LEN, SIGNATURE_LEN};

/// Serde support for `[u8; 64]` (Ed25519 signature).
mod signature_serde {
    use serde::{self, Deserialize, Deserializer, Serializer};
    use super::SIGNATURE_LEN;

    pub fn serialize<S>(bytes: &[u8; SIGNATURE_LEN], serializer: S) -> Result<S::Ok, S::Error>
    where S: Serializer {
        serializer.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; SIGNATURE_LEN], D::Error>
    where D: Deserializer<'de> {
        let v: Vec<u8> = Deserialize::deserialize(deserializer)?;
        v.try_into().map_err(|_| serde::de::Error::custom("expected 64 bytes for signature"))
    }
}

/// Decree entry type identifiers (1 byte in WAL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum DecreeType {
    /// Normal decree (ME set/unset, authority ops, etc.)
    Standard = 0x01,
    /// Tiamat exploration candidate (may or may not be promoted)
    TiamatCandidate = 0x02,
    /// Snapshot marker (references a full state capture)
    SnapshotMarker = 0x03,
    /// Gate traversal record
    GateTransition = 0x04,
    /// Turtle trap fork point
    ForkPoint = 0x05,
    /// Metabolic cycle crystal (nam-shub)
    Crystal = 0x06,
    /// Irreversible fate-cut (cannot rollback past this)
    NamTar = 0x07,
    /// Cryptographic algorithm migration bridge
    CryptoMigration = 0x08,
    /// Specification amendment
    Amendment = 0x09,
    /// Self-issued interregnum marker (no holder present)
    Interregnum = 0xFE,
    /// Terminal decree - system is dead. Last entry ever.
    Death = 0xFF,
}

impl DecreeType {
    /// Whether this decree type creates a rollback barrier.
    /// Rollback cannot cross nam-tar, crystal, crypto migration,
    /// fork, or death decrees.
    pub fn is_rollback_barrier(&self) -> bool {
        matches!(
            self,
            Self::NamTar
            | Self::Crystal
            | Self::CryptoMigration
            | Self::ForkPoint
            | Self::Death
        )
    }

    /// Whether this decree type requires holder signature.
    /// Interregnum and Death are self-issued by the system.
    pub fn requires_holder_signature(&self) -> bool {
        !matches!(self, Self::Interregnum | Self::Death)
    }

    /// Convert from raw byte. Returns None for unrecognized types.
    pub fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x01 => Some(Self::Standard),
            0x02 => Some(Self::TiamatCandidate),
            0x03 => Some(Self::SnapshotMarker),
            0x04 => Some(Self::GateTransition),
            0x05 => Some(Self::ForkPoint),
            0x06 => Some(Self::Crystal),
            0x07 => Some(Self::NamTar),
            0x08 => Some(Self::CryptoMigration),
            0x09 => Some(Self::Amendment),
            0xFE => Some(Self::Interregnum),
            0xFF => Some(Self::Death),
            _ => None,
        }
    }
}

/// The 50 Named Operations (Names of Marduk).
///
/// Each standard decree carries one of these operation identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Operation {
    // Creation (1-5)
    /// Initialize new configuration.
    Marduk = 1,
    /// Clone configuration with mods.
    Marukka = 2,
    /// Merge two configurations.
    Marutukku = 3,
    /// Bind config to domain.
    Lugaldimmerankia = 4,
    /// Set as active baseline.
    Nari = 5,
    // State (6-10)
    /// Set single ME value.
    Asaru = 6,
    /// Set multiple ME values.
    Asarualim = 7,
    /// Conditional set (CAS).
    Asarualimnunna = 8,
    /// Read state at gate level.
    Namtillaku = 9,
    /// Query ME history.
    Namru = 10,
    // Traversal (11-15)
    /// Descend one gate.
    Asare = 11,
    /// Ascend one gate.
    Neberu = 12,
    /// Jump to gate level.
    Tutu = 13,
    /// View all gate levels.
    Ziukkinna = 14,
    /// Lock gate position.
    Ziku = 15,
    // Generative (16-20)
    /// Trigger Tiamat exploration.
    Agaku = 16,
    /// Adjust temperature.
    Shazu = 17,
    /// Promote candidate to decree.
    Zisi = 18,
    /// Reject candidate.
    Suhrim = 19,
    /// Reset Tiamat population.
    Suhgurim = 20,
    // Destiny (21-25)
    /// Compute destiny for current config.
    Zahrim = 21,
    /// Compute destiny for hypothetical.
    Zahgurim = 22,
    /// Compare two destinies.
    Enbilulu = 23,
    /// Sensitivity analysis.
    Epadun = 24,
    /// Stream destiny updates.
    Gugal = 25,
    // Authority (26-30)
    /// Claim the Tablet.
    Hegal = 26,
    /// Transfer authority.
    Sirsir = 27,
    /// Grant read permission.
    Gilma = 28,
    /// Revoke permission.
    Agilma = 29,
    /// Query authority state.
    Zulum = 30,
    // Integrity (31-35)
    /// Create snapshot.
    Mummu = 31,
    /// Rollback to snapshot.
    Gishnumunab = 32,
    /// Verify chain integrity.
    Lugalabdubur = 33,
    /// Export decree range.
    Pagalguenna = 34,
    /// Import decree range.
    Lugaldurmah = 35,
    // Defense (36-40)
    /// Activate turtle trap.
    Aranunna = 36,
    /// Deactivate turtle trap.
    Dumuduku = 37,
    /// Detect unauthorized access.
    Lugallanna = 38,
    /// Quarantine suspicious decree.
    Lugalugga = 39,
    /// Destroy sandboxed fork.
    Irkingu = 40,
    // Meta (41-45)
    /// Register new ME definition.
    Kinma = 41,
    /// Deregister ME definition.
    Esiskur = 42,
    /// Hot-reload ME engine.
    Gibil = 43,
    /// System health check.
    Addu = 44,
    /// Emit system event.
    Asharu = 45,
    // Transcendence (46-50)
    /// Cross-domain transfer.
    EnbilululEpadun = 46,
    /// Revive dead Tablet.
    Revival = 47,
    /// Enumerate all active ME.
    SirsirMe = 48,
    /// Seal config as immutable.
    Gil = 49,
    /// Full system state hash.
    Mesharu = 50,
}

impl Operation {
    /// Convert from raw byte. Returns None for unrecognized values.
    pub fn from_byte(b: u8) -> Option<Self> {
        match b {
            1 => Some(Self::Marduk),
            2 => Some(Self::Marukka),
            3 => Some(Self::Marutukku),
            4 => Some(Self::Lugaldimmerankia),
            5 => Some(Self::Nari),
            6 => Some(Self::Asaru),
            7 => Some(Self::Asarualim),
            8 => Some(Self::Asarualimnunna),
            9 => Some(Self::Namtillaku),
            10 => Some(Self::Namru),
            11 => Some(Self::Asare),
            12 => Some(Self::Neberu),
            13 => Some(Self::Tutu),
            14 => Some(Self::Ziukkinna),
            15 => Some(Self::Ziku),
            16 => Some(Self::Agaku),
            17 => Some(Self::Shazu),
            18 => Some(Self::Zisi),
            19 => Some(Self::Suhrim),
            20 => Some(Self::Suhgurim),
            21 => Some(Self::Zahrim),
            22 => Some(Self::Zahgurim),
            23 => Some(Self::Enbilulu),
            24 => Some(Self::Epadun),
            25 => Some(Self::Gugal),
            26 => Some(Self::Hegal),
            27 => Some(Self::Sirsir),
            28 => Some(Self::Gilma),
            29 => Some(Self::Agilma),
            30 => Some(Self::Zulum),
            31 => Some(Self::Mummu),
            32 => Some(Self::Gishnumunab),
            33 => Some(Self::Lugalabdubur),
            34 => Some(Self::Pagalguenna),
            35 => Some(Self::Lugaldurmah),
            36 => Some(Self::Aranunna),
            37 => Some(Self::Dumuduku),
            38 => Some(Self::Lugallanna),
            39 => Some(Self::Lugalugga),
            40 => Some(Self::Irkingu),
            41 => Some(Self::Kinma),
            42 => Some(Self::Esiskur),
            43 => Some(Self::Gibil),
            44 => Some(Self::Addu),
            45 => Some(Self::Asharu),
            46 => Some(Self::EnbilululEpadun),
            47 => Some(Self::Revival),
            48 => Some(Self::SirsirMe),
            49 => Some(Self::Gil),
            50 => Some(Self::Mesharu),
            _ => None,
        }
    }

    /// Human-readable name for display and logging.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Marduk => "MARDUK",
            Self::Marukka => "MARUKKA",
            Self::Marutukku => "MARUTUKKU",
            Self::Lugaldimmerankia => "LUGALDIMMERANKIA",
            Self::Nari => "NARI",
            Self::Asaru => "ASARU",
            Self::Asarualim => "ASARUALIM",
            Self::Asarualimnunna => "ASARUALIMNUNNA",
            Self::Namtillaku => "NAMTILLAKU",
            Self::Namru => "NAMRU",
            Self::Asare => "ASARE",
            Self::Neberu => "NEBERU",
            Self::Tutu => "TUTU",
            Self::Ziukkinna => "ZIUKKINNA",
            Self::Ziku => "ZIKU",
            Self::Agaku => "AGAKU",
            Self::Shazu => "SHAZU",
            Self::Zisi => "ZISI",
            Self::Suhrim => "SUHRIM",
            Self::Suhgurim => "SUHGURIM",
            Self::Zahrim => "ZAHRIM",
            Self::Zahgurim => "ZAHGURIM",
            Self::Enbilulu => "ENBILULU",
            Self::Epadun => "EPADUN",
            Self::Gugal => "GUGAL",
            Self::Hegal => "HEGAL",
            Self::Sirsir => "SIRSIR",
            Self::Gilma => "GILMA",
            Self::Agilma => "AGILMA",
            Self::Zulum => "ZULUM",
            Self::Mummu => "MUMMU",
            Self::Gishnumunab => "GISHNUMUNAB",
            Self::Lugalabdubur => "LUGALABDUBUR",
            Self::Pagalguenna => "PAGALGUENNA",
            Self::Lugaldurmah => "LUGALDURMAH",
            Self::Aranunna => "ARANUNNA",
            Self::Dumuduku => "DUMUDUKU",
            Self::Lugallanna => "LUGALLANNA",
            Self::Lugalugga => "LUGALUGGA",
            Self::Irkingu => "IRKINGU",
            Self::Kinma => "KINMA",
            Self::Esiskur => "ESISKUR",
            Self::Gibil => "GIBIL",
            Self::Addu => "ADDU",
            Self::Asharu => "ASHARU",
            Self::EnbilululEpadun => "ENBILULU-EPADUN",
            Self::Revival => "REVIVAL",
            Self::SirsirMe => "SIRSIR-ME",
            Self::Gil => "GIL",
            Self::Mesharu => "MESHARU",
        }
    }
}

/// A complete decree - the immutable atom of the Abzu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decree {
    /// Monotonically increasing sequence number.
    pub sequence: u64,

    /// Unix timestamp in nanoseconds.
    pub timestamp_nanos: u64,

    /// Decree type (determines WAL entry byte and rollback behavior).
    pub decree_type: DecreeType,

    /// Specification version at time of creation.
    pub spec_major: u16,
    /// Minor part of the specification version.
    pub spec_minor: u16,

    /// The named operation (for Standard decrees).
    /// None for system-issued decrees (Interregnum, Death).
    pub operation: Option<Operation>,

    /// BLAKE3 hash of the previous decree (chain link).
    /// None for the very first decree (sequence 0).
    pub parent_hash: Option<Hash>,

    /// The holder's public key at time of issuance.
    pub holder_key: [u8; VERIFYING_KEY_LEN],

    /// The decree payload (operation-specific data).
    /// Encrypted at rest (Nammu seal). This field holds the
    /// CIPHERTEXT when read from the WAL.
    pub payload: Vec<u8>,

    /// Ed25519 signature over the canonical serialization of all
    /// fields above (encrypt-then-sign: signs the ciphertext).
    #[serde(with = "signature_serde")]
    pub signature: [u8; SIGNATURE_LEN],
}

impl Decree {
    /// Compute the canonical bytes that are signed.
    ///
    /// This includes everything except the signature itself.
    /// Used for both signing (when creating) and verification.
    pub fn signable_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(128 + self.payload.len());

        buf.extend_from_slice(&self.sequence.to_le_bytes());
        buf.extend_from_slice(&self.timestamp_nanos.to_le_bytes());
        buf.push(self.decree_type as u8);
        buf.extend_from_slice(&self.spec_major.to_le_bytes());
        buf.extend_from_slice(&self.spec_minor.to_le_bytes());

        match &self.operation {
            Some(op) => {
                buf.push(1); // has operation
                buf.push(*op as u8);
            }
            None => {
                buf.push(0); // no operation
            }
        }

        match &self.parent_hash {
            Some(h) => {
                buf.push(1);
                buf.extend_from_slice(h);
            }
            None => {
                buf.push(0);
            }
        }

        buf.extend_from_slice(&self.holder_key);
        buf.extend_from_slice(&(self.payload.len() as u32).to_le_bytes());
        buf.extend_from_slice(&self.payload);

        buf
    }

    /// Compute the BLAKE3 hash of this decree (used as the parent
    /// hash for the next decree in the chain).
    pub fn hash(&self) -> Hash {
        let mut data = self.signable_bytes();
        data.extend_from_slice(&self.signature);
        hash::hash(&data)
    }

    /// Verify the decree's signature against its holder key.
    pub fn verify_signature(&self) -> bool {
        let signable = self.signable_bytes();
        nammu::sign::verify_bool(&signable, &self.holder_key, &self.signature)
    }

    /// Verify the chain link: this decree's parent_hash matches
    /// the provided previous decree's hash.
    ///
    /// Uses constant-time comparison to prevent timing oracle attacks
    /// on hash values (NIST SP 800-53 SC-13).
    pub fn verify_chain(&self, prev: &Decree) -> bool {
        match &self.parent_hash {
            Some(expected) => {
                let prev_hash = prev.hash();
                nammu::security::ct_eq_32(expected, &prev_hash)
            }
            None => self.sequence == 0, // First decree has no parent
        }
    }
}

/// WAL segment file header.
///
/// Written at the start of each 64MB segment file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentHeader {
    /// Magic bytes: "ABZU" (0x41, 0x42, 0x5A, 0x55)
    pub magic: [u8; 4],
    /// Specification version
    pub spec_major: u16,
    /// Minor part of the specification version.
    pub spec_minor: u16,
    /// Segment sequence number (0-indexed)
    pub segment_number: u32,
    /// Timestamp of segment creation (unix nanos)
    pub created_at: u64,
    /// First decree sequence number in this segment
    pub first_sequence: u64,
}

impl SegmentHeader {
    /// The magic bytes identifying an Abzu WAL segment.
    pub const MAGIC: [u8; 4] = [0x41, 0x42, 0x5A, 0x55]; // "ABZU"

    /// Size of the header in bytes when serialized.
    pub const SIZE: usize = 4 + 2 + 2 + 4 + 8 + 8; // 28 bytes

    /// Create a new segment header.
    pub fn new(segment_number: u32, first_sequence: u64) -> Self {
        Self {
            magic: Self::MAGIC,
            spec_major: nammu::SPEC_MAJOR,
            spec_minor: nammu::SPEC_MINOR,
            segment_number,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
            first_sequence,
        }
    }

    /// Validate the header's magic bytes.
    pub fn validate_magic(&self) -> bool {
        self.magic == Self::MAGIC
    }

    /// Serialize to bytes.
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        let mut buf = [0u8; Self::SIZE];
        buf[0..4].copy_from_slice(&self.magic);
        buf[4..6].copy_from_slice(&self.spec_major.to_le_bytes());
        buf[6..8].copy_from_slice(&self.spec_minor.to_le_bytes());
        buf[8..12].copy_from_slice(&self.segment_number.to_le_bytes());
        buf[12..20].copy_from_slice(&self.created_at.to_le_bytes());
        buf[20..28].copy_from_slice(&self.first_sequence.to_le_bytes());
        buf
    }

    /// Deserialize from bytes.
    pub fn from_bytes(buf: &[u8; Self::SIZE]) -> Self {
        Self {
            magic: [buf[0], buf[1], buf[2], buf[3]],
            spec_major: u16::from_le_bytes([buf[4], buf[5]]),
            spec_minor: u16::from_le_bytes([buf[6], buf[7]]),
            segment_number: u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]),
            created_at: u64::from_le_bytes([
                buf[12], buf[13], buf[14], buf[15],
                buf[16], buf[17], buf[18], buf[19],
            ]),
            first_sequence: u64::from_le_bytes([
                buf[20], buf[21], buf[22], buf[23],
                buf[24], buf[25], buf[26], buf[27],
            ]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nammu::hash::HASH_LEN;

    fn make_test_decree(seq: u64, parent: Option<Hash>) -> Decree {
        // M-4 FIX: Use hash of sequence as seed to avoid wrap at 256
        let seed = nammu::hash::hash(&seq.to_le_bytes());
        let kp = nammu::sign::Keypair::from_seed(&seed);
        let mut decree = Decree {
            sequence: seq,
            timestamp_nanos: 1_700_000_000_000_000_000 + seq,
            decree_type: DecreeType::Standard,
            spec_major: 1,
            spec_minor: 0,
            operation: Some(Operation::Asaru),
            parent_hash: parent,
            holder_key: kp.public_key(),
            payload: format!("test payload {}", seq).into_bytes(),
            signature: [0u8; SIGNATURE_LEN],
        };
        let signable = decree.signable_bytes();
        decree.signature = kp.sign(&signable);
        decree
    }

    #[test]
    fn decree_signature_roundtrip() {
        let d = make_test_decree(0, None);
        assert!(d.verify_signature());
    }

    #[test]
    fn tampered_decree_fails_verification() {
        let mut d = make_test_decree(0, None);
        d.payload = b"tampered".to_vec();
        assert!(!d.verify_signature());
    }

    #[test]
    fn decree_chain_verification() {
        let d0 = make_test_decree(0, None);
        let d1 = make_test_decree(1, Some(d0.hash()));
        assert!(d1.verify_chain(&d0));
    }

    #[test]
    fn broken_chain_detected() {
        let d0 = make_test_decree(0, None);
        let d1 = make_test_decree(1, Some([0xAA; HASH_LEN])); // wrong parent
        assert!(!d1.verify_chain(&d0));
    }

    #[test]
    fn decree_hash_is_deterministic() {
        let d = make_test_decree(42, None);
        assert_eq!(d.hash(), d.hash());
    }

    #[test]
    fn different_decrees_have_different_hashes() {
        let d1 = make_test_decree(1, None);
        let d2 = make_test_decree(2, None);
        assert_ne!(d1.hash(), d2.hash());
    }

    #[test]
    fn rollback_barriers() {
        assert!(DecreeType::NamTar.is_rollback_barrier());
        assert!(DecreeType::Crystal.is_rollback_barrier());
        assert!(DecreeType::Death.is_rollback_barrier());
        assert!(!DecreeType::Standard.is_rollback_barrier());
        assert!(!DecreeType::TiamatCandidate.is_rollback_barrier());
    }

    #[test]
    fn segment_header_roundtrip() {
        let h = SegmentHeader::new(7, 14000);
        let bytes = h.to_bytes();
        let h2 = SegmentHeader::from_bytes(&bytes);
        assert!(h2.validate_magic());
        assert_eq!(h.segment_number, h2.segment_number);
        assert_eq!(h.first_sequence, h2.first_sequence);
        assert_eq!(h.spec_major, h2.spec_major);
    }

    #[test]
    fn decree_type_from_byte() {
        assert_eq!(DecreeType::from_byte(0x01), Some(DecreeType::Standard));
        assert_eq!(DecreeType::from_byte(0xFF), Some(DecreeType::Death));
        assert_eq!(DecreeType::from_byte(0x42), None);
    }
}
