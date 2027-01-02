# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | Yes       |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it responsibly.

**Preferred**: [private vulnerability report](https://github.com/dup-shimati/dup-shimati/security/advisories/new)

**Email**: pzverkov@protonmail.com

**Do NOT**:
- Open a public GitHub issue for security vulnerabilities
- Post details on social media or public forums

**Response timeline**:
- **48 hours**: Acknowledgment of your report
- **7 days**: Initial assessment and severity classification
- **30 days**: Fix developed and tested (for confirmed vulnerabilities)
- **90 days**: Public disclosure (coordinated with reporter)

## Cryptographic Components

This project uses the following cryptographic primitives:

| Component | Algorithm | Library | Purpose |
|-----------|-----------|---------|---------|
| Hashing | BLAKE3 | blake3 (Rust) | Decree chain integrity, content addressing |
| Signatures | Ed25519 | ed25519-dalek | Holder authentication, decree signing |
| Encryption | XChaCha20-Poly1305 | chacha20poly1305 | WAL encryption at rest |
| Key Derivation | Argon2id | argon2 | Passphrase to key derivation |
| Random numbers | OS CSPRNG | getrandom | Keys, salts, nonces |

### Design Goals

The codebase aims for the following properties. These are design goals, not guarantees. This software has not been independently audited, formally verified, or penetration tested.

1. **Constant-time comparisons** on cryptographic material (chain hashes here, signatures and MACs in the libraries)
2. **Zeroization** of the private key and derived keys on drop (`zeroize` crate). Copies that the compiler, Go or the process environment make are not covered
3. **No timing oracles** in signature verification or decryption paths
4. **Append-only WAL** with cryptographic hash chain (tampering detection)
5. **Log redaction** in the engine when `redact_sensitive = true`. It matches field names such as `passphrase` or `hash`, not field contents

### Known Limitations

- The FFI boundary (Rust to Go via CGo) passes raw pointers. Buffer sizes are validated but the interface is inherently `unsafe`.
- The API socket has no authentication beyond file permissions. While the engine holds the unlocked holder key, any program running as your user can write signed decrees through it.
- The turtle trap is a library that no program runs. Nothing detects or logs unauthorized access.
- Argon2id parameters (128MB, 3 iterations) are tuned for 2024-era hardware. These may need adjustment for your threat model and deployment environment.
- The cryptographic implementations depend on third-party Rust crates. Their correctness and security are inherited, not independently verified by this project.

## Compliance-Related Mechanisms

This project implements technical mechanisms that may be relevant to certain compliance frameworks. **This does not constitute compliance.** Compliance is an organizational responsibility that depends on your specific deployment, jurisdiction, data handling practices, and legal obligations.

Mechanisms present in the codebase:

- **Data minimization**: The decree chain is append-only and has no erasure mechanism. Each decree records the holder's public key, which is pseudonymous personal data. Do not put other personal data in decree payloads.
- **Cryptographic controls**: Algorithm selection informed by NIST SP 800-53 guidelines
- **Audit logging**: Structured, append-only decree log with integrity chain
- **Input validation**: ME values have a type and an inclusive range. Rules that relate two ME are not enforced

This software does not make you compliant with any regulation. No representation is made regarding fitness for any regulated use. Consult qualified legal and security professionals for your compliance requirements.

## Disclaimer

This software is provided "as-is" without warranty of any kind, express or implied. The authors and copyright holders accept no liability for damages, data loss, security incidents, or regulatory consequences arising from the use or misuse of this software. By downloading, building, running, modifying, or deploying this software you accept full responsibility for evaluating its fitness for your use case. Nothing in this repository constitutes security, legal, compliance, or professional advice.
