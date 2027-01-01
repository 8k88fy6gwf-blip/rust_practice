# Primer 27: Cryptography & Security — Building Blocks, Protocols, and Real-World Defenses

> Applied cryptography and security engineering from first principles: threat modeling, AEAD and hashes, key exchange and signatures, TLS 1.3 and PKI, misuse-resistant protocol design, constant-time implementation, web and supply-chain security, and the Rust crypto ecosystem.

---

## 0. Roadmap and how to use this primer

Cryptography is the study of communicating and computing under adversarial conditions. Security engineering is the broader practice of making systems fail safely when something goes wrong. This primer moves from primitives (use libraries, don't invent them) to protocols (where most real bugs live) to implementation pitfalls and operational defenses.

| Stage | Concept | You can explain… |
| :---: | :--- | :--- |
| 1 | Threat modeling | assets, adversaries, trust boundaries, attack trees |
| 2 | Symmetric encryption | AES-GCM, ChaCha20-Poly1305, nonce misuse, AEAD |
| 3 | Hashes, MACs, KDFs | collision vs preimage, HMAC, SHA-2/3, Argon2, HKDF |
| 4 | Public-key crypto | RSA, ECC, X25519, Ed25519, ECDSA, key exchange |
| 5 | Protocols & PKI | TLS 1.3, certificates, CT, Noise, OAuth/OIDC, JWT |
| 6 | Implementation safety | constant-time code, RNG, secrets, side channels, unsafe FFI |
| 7 | Web & application security | OWASP Top 10, authn/authz, injection, SSRF, CSRF |
| 8 | Supply chain & memory safety | dependencies, auditing, fuzzing, sandboxing, Rust guarantees |
| 9 | Detection & response | logging, secret scanning, incident response, key rotation |
| 10 | Frontier | post-quantum, FHE, ZK proofs, passkeys, confidential computing |

Companion reading in this repo: [Primer 07 — Crypto, Compression & Frontier](07_crypto_compression_and_frontier.md), [Primer 22 — Networking Crash Course](22_networking_crash_course.md), [Primer 28 — Testing, Fuzzing & Verification](28_testing_and_verification.md), and [Primer 14 — Unsafe Rust & FFI](14_rust_unsafe_ffi.md).

**Golden rule:** never design your own cryptographic algorithm or protocol from primitives when a vetted construction exists (libsodium/NaCl, age, TLS, Noise, RustCrypto's high-level AEAD APIs). The interesting engineering is choosing the right construction and using it without footguns.

---

## 1. Threat modeling and security mindset

Security starts with asking what can go wrong and who benefits.

- **Assets:** credentials, session tokens, user data, signing keys, availability, user trust.
- **Adversaries:** opportunistic attackers, malicious authenticated users, insiders, automated scanners, nation-state actors. Match defenses to the realistic threat model; "the attacker has your laptop unlocked" is a different problem from "the attacker controls the network".
- **Trust boundaries:** every place data crosses between components with different privilege levels (browser ↔ server, service ↔ service, tenant ↔ tenant, process ↔ kernel). Authenticate and authorize at each boundary; validate untrusted input at the boundary, then maintain invariants internally.
- **Attack trees / STRIDE:** enumerate Spoofing, Tampering, Repudiation, Information disclosure, Denial of service, Elevation of privilege. For each, ask what the cost of attack vs cost of defense is.
- **Principles:**
  - *Least privilege* — grant the minimum permissions (capabilities, scoped tokens, read-only mounts).
  - *Defense in depth* — independent layers (input validation, parameterized queries, least-privilege DB user, WAF).
  - *Secure defaults* — TLS on by default, deny-by-default authz, safe parsers.
  - *Fail closed* — an error in an auth check must deny, not allow.
  - *Complete mediation* — every access checked, not just the UI path.
  - *No security by obscurity* — assume the attacker knows the design; secrets are the only secret.
  - *Minimize attack surface* — fewer endpoints, fewer dependencies, fewer privileges.
- **Kerckhoffs's principle:** a cryptosystem should be secure even if everything about it except the key is public. This is why standard algorithms are safer than custom ones and why key management is the hard part.

---

## 2. Symmetric encryption and AEAD

Symmetric cryptography uses the same secret key for encryption and decryption; it is fast and used for all bulk data.

- **Block cipher (AES):** 128-bit blocks, 128/192/256-bit keys, SPN design (SubBytes, ShiftRows, MixColumns, AddRoundKey) with hardware acceleration (AES-NI/ARMv8 AES). Operates as a PRP; modes turn it into encryption.
- **Stream ciphers (ChaCha20):** add a 32-bit counter to a 96-bit nonce and key, produce a keystream, XOR with plaintext. No timing-sensitive table lookups, fast in software, used with Poly1305.
- **Modes:**
  - *ECB:* insecure (identical plaintext blocks → identical ciphertext).
  - *CBC:* needs random unpredictable IV and padding; vulnerable to padding oracles.
  - *CTR:* turns block cipher into stream; nonce reuse is catastrophic.
  - *GCM / ChaCha20-Poly1305:* **AEAD** (authenticated encryption with associated data) — provides confidentiality + integrity + authenticity in one construction. Always prefer AEAD.
- **AEAD properties and rules:**
  - A **nonce** must never repeat under the same key. With random 96-bit nonces, the safe message count per key is ~2^32 (birthday bound); use counter-based nonces where possible or rekey before limits (XChaCha20-Poly1305 has 192-bit nonces for random use).
  - **AAD** (associated data) is authenticated but not encrypted — use it for headers, version numbers, tenant IDs, and routing metadata to prevent context confusion.
  - **Decryption failure must be indistinguishable** and handled without revealing why (no padding oracle).
  - **Key commitment:** GCM/AES-GCM-SIV differences matter for multi-key attacks; for most applications use an established AEAD with key separation.
- **Key derivation:** never use a password or raw key directly. Derive per-purpose keys with **HKDF** (extract-then-expand) from a high-entropy master secret; derive password keys with a memory-hard KDF (**Argon2id**, scrypt, bcrypt) plus a random salt.
- **At rest vs in transit:** encrypt data at rest with envelope encryption (data key encrypts data, KMS/master key encrypts data key); rotate keys; keep keys out of logs and backups. Full-disk encryption protects against stolen disks, not a compromised running host.

```rust
// Shape of a misuse-resistant encrypt/decrypt API (e.g. using chacha20poly1305).
// The nonce is random per message; AAD binds the ciphertext to its context.
use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng, rand_core::RngCore},
    ChaCha20Poly1305, Key, Nonce,
};

fn seal(key: &Key, aad: &[u8], plaintext: &[u8]) -> (Vec<u8>, [u8; 12]) {
    let cipher = ChaCha20Poly1305::new(key);
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let mut payload = Vec::with_capacity(12 + plaintext.len());
    payload.extend_from_slice(&nonce);
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), chacha20poly1305::aead::Payload { msg: plaintext, aad })
        .expect("encryption failure");
    payload.extend_from_slice(&ct);
    (payload, nonce)
}
```

(Statements like "GCM nonce limit 2^32" are engineering rules of thumb; check current NIST/paper guidance for your exact key sizes and usage.)

---

## 3. Hashes, MACs, and key derivation

- **Cryptographic hash functions:** deterministic, preimage-resistant, second-preimage-resistant, collision-resistant, avalanche behavior. **SHA-256/SHA-512** (SHA-2), **SHA-3/Keccak**, **BLAKE2/BLAKE3** (fast, parallel-friendly). MD5 and SHA-1 are broken for collisions — never for signatures or integrity.
- **Collision vs preimage:** birthday attacks find collisions in ~2^(n/2) work for an n-bit hash (SHA-256 → 2^128, safe). Use 256-bit outputs for new designs.
- **Hash use cases:** content addressing (Git objects, Merkle trees, blockchain), fingerprints, deduplication, proof-of-work, and PRF building blocks. "Hashing" is not encryption and not password hashing.
- **MACs (message authentication codes):** **HMAC-SHA256** (safe construction from a hash + secret), KMAC, or AEAD. Verify with **constant-time comparison** (`subtle::ConstantTimeEq`); never `==` on secrets or tags.
- **Password storage:** use **Argon2id** (memory-hard, PHC winner) with tuned memory (e.g. ≥ 19 MiB, iterations 2) or scrypt/bcrypt where constrained; random per-user salt; store parameters alongside the hash; pepper in a KMS for extra defense. Never use raw SHA-256 for passwords.
- **KDFs:** HKDF for deriving multiple keys from one high-entropy secret; PBKDF2/Argon2 for passwords; domain separation strings for different purposes.
- **Randomness:** use the OS CSPRNG (`getrandom`, `OsRng`); never seed a PRNG from time/PID. `rand::thread_rng` is CSPRNG-backed in modern Rust. UUID v4 is for uniqueness, not secrets; use 128+ bits of randomness for tokens.
- **Merkle trees:** hash leaves pairwise up to a root; inclusion proofs are O(log n). Used in Git, Certificate Transparency, ZFS/Btrfs, blockchains, and anti-entropy sync.

---

## 4. Public-key cryptography and key exchange

Public-key (asymmetric) cryptography solves key distribution and signatures: two mathematically linked keys, one public, one private.

- **Diffie–Hellman / X25519:** both sides derive a shared secret from `(a, B)` and `(b, A)` with `A = aG`, `B = bG` on an elliptic curve (Curve25519). Use **X25519** for key agreement (ephemeral keys for forward secrecy). Validate peer public keys; reject low-order points (libraries do this).
- **Signatures:** prove possession of a private key over a message. **Ed25519** (EdDSA, deterministic nonces, compact 64-byte signatures, fast) is the default for new designs; **ECDSA P-256** is common in TLS/web PKI (requires a good per-signature nonce); **RSA-PSS** remains for legacy compatibility. Always hash/sign the full context, not just a bare message; domain-separate protocols.
- **Encryption with public keys:** RSA-OAEP or ECIES-style hybrid (ephemeral ECDH + HKDF + AEAD). In practice, hybrid encryption is universal: asymmetric keys establish a symmetric key, then AEAD encrypts data.
- **Forward secrecy:** compromise of long-term keys must not decrypt past sessions. Achieved by ephemeral key exchange (X25519) and deleting session keys (TLS 1.3 does this by default).
- **Key management:** private keys belong in HSMs/KMS/secure enclaves or OS keychains; sign with a key that never leaves the boundary; rotate and revoke; use key IDs to support rotation. Do not check keys into source control or logs.
- **Post-quantum:** NIST standardized **ML-KEM** (Kyber), **ML-DSA** (Dilithium), and **SLH-DSA** (SPHINCS+); hybrid key exchange (X25519 + ML-KEM-768) is being deployed in TLS/browsers. Migration is a key-management project as much as an algorithm swap.

---

## 5. Protocols, TLS, and PKI

Protocols compose primitives; they are where most real-world vulnerabilities appear.

### TLS 1.3 handshake (simplified)

1. Client sends `ClientHello`: supported cipher suites (AEAD + HKDF-based key schedule), supported groups (X25519, P-256, hybrid PQ), SNI, key shares.
2. Server responds `ServerHello` with chosen parameters and its key share; both sides compute the shared secret via ECDHE and derive handshake traffic keys (HKDF-Expand-Label).
3. Server sends `EncryptedExtensions`, `Certificate` (chain to a trusted root), `CertificateVerify` (signature over transcript), and `Finished` (MAC over transcript).
4. Client validates the certificate chain, hostname, validity dates, revocation (or OCSP stapling), and the signature; sends its `Finished`; both derive application traffic keys.
5. All application data is AEAD-encrypted; session resumption uses PSK tickets (forward-secret if combined with fresh ECDHE).

Properties: forward secrecy, 1-RTT handshake (0-RTT resumption has replay risks), encrypted metadata except SNI/IP, deprecated RSA key exchange/CBC/compression. Implementations: `rustls` (memory-safe, used in browsers/servers), OpenSSL, BoringSSL, *ring*.

### PKI and certificates

- **X.509 certificate:** binds a public key to identities (SAN DNS names), issuer, validity, key usage, extensions, signed by an issuer key. Chains must terminate in a trusted root; name constraints and critical extensions must be enforced.
- **Certificate Authorities & trust stores:** compromise or misissuance is mitigated by **Certificate Transparency** (public append-only logs with SCTs, checked by browsers). Let's Encrypt made TLS ubiquitous via ACME automation.
- **Validation checklist:** verify signature chain, hostname (SAN, not CN), validity window (clock skew), revocation/OCSP stapling, EKU, and avoid custom hostname matching. Pin keys only with a rotation plan (HPKP was removed for a reason).
- **Mutual TLS (mTLS):** both sides present certificates; common for service mesh and zero-trust internal APIs. Combine with short-lived certificates (SPIFFE/workload identity).

### Misuse-resistant protocol patterns

- **Use vetted protocols** (TLS, Noise, Signal/Double Ratchet, age, SSH, OAuth/OIDC libraries) rather than inventing handshakes.
- **Key separation:** distinct keys per direction/purpose (derive via HKDF labels). Derive keys with protocol + version + context.
- **Replay protection:** nonces, counters, timestamps with bounded windows, session IDs, unique request IDs.
- **Authenticate before decrypting/acting:** verify MAC/tag first; avoid padding oracles and error leaks.
- **Transcript binding:** include all handshake messages, identities, and parameters in the transcript hash/signature to prevent downgrade/mismatch attacks.
- **Downgrade protection:** versioned protocol negotiation, reject old versions, signed algorithm lists.
- **Noise protocol framework:** a compact set of handshake patterns (IK, XX, NN...) with well-defined security properties; great for custom p2p/app protocols when you need one. Used by WireGuard, Lightning, libp2p.
- **OAuth 2.0 / OIDC:** authorization code + PKCE for public clients, exact redirect URI matching, `state` parameter, short-lived access tokens, refresh-token rotation, validate issuer/audience/expiry; don't build your own login/session protocol.
- **JWT pitfalls:** JWT is a container, not a security policy — always verify signature, algorithm allowlist (reject `none`/confusion), issuer, audience, expiry, and don't put secrets in payloads (it's only base64url).

---

## 6. Implementation safety and side channels

Cryptographic code must be correct **and** leak-free in observable behavior.

- **Constant-time programming:** secret-dependent branches, memory accesses (table lookups), division, and error paths leak through timing/cache/power. Use constant-time comparisons, constant-time selection (`subtle::ConditionallySelectable`), bitsliced or hardware AES, and vetted crates. Assembly and compiler optimizations can reintroduce branches — audit generated code and prefer crates maintained by specialists.
- **Randomness:** use the OS CSPRNG; never reuse nonces; sample keys uniformly (rejection sampling for ranges); beware VM snapshot/fork cloning the same RNG state (e.g. duplicate nonces in ECDSA across cloned VMs — historically catastrophic). Modern deterministic ECDSA/EdDSA avoids RNG failures for signatures.
- **Memory hygiene:** zeroize secrets on drop (`zeroize`, `secrecy::SecretBox`), avoid swapping (mlock), avoid copying secrets into logs/panic messages/core dumps, limit lifetime. Rust's move/copy semantics can duplicate secrets on the stack; secret wrapper types help discipline.
- **Unsafe & FFI:** crypto often sits behind C libraries; `unsafe` boundary code must validate lengths, pointers, and error codes; fuzz the wrappers; run Miri/ASan where possible. Prefer pure-Rust `RustCrypto`, `ring`, `rustls`, `dalek` crates with audits.
- **Side channels in applications:** login timing (user existence), error message differences, cache attacks (Spectre-class), compression oracles (CRIME/BREACH — don't compress secrets alongside attacker-controlled data), length leaks in padded protocols.
- **Denial of service:** expensive KDFs on untrusted inputs need rate limits; parsing untrusted certificates/ASN.1/JSON needs strict size/depth limits.
- **Constant-time gotchas in Rust:** `==` on `[u8; N]` is not guaranteed constant-time; `subtle::ConstantTimeEq` returns a `Choice` designed to resist optimizer tricks. Beware indexing S-boxes with secrets and `panic!` paths that depend on secret data.

---

## 7. Web and application security

OWASP Top 10 themes remain the practical checklist for application code:

- **Broken access control (IDOR):** enforce authorization server-side for every object/tenant (row-level checks, policy engine), never trust client-supplied IDs or hidden UI. Test with two accounts.
- **Injection:** SQL injection (parameterized queries/prepared statements — `sqlx`/`diesel` bind params; never string-concatenate), command injection (avoid shells; use `execve`/`Command` args), template injection (escape by default), log injection. `LD_PRELOAD`/env concerns in subprocesses.
- **Authentication & session management:** MFA/passkeys, rate-limited login, Argon2id password hashing, session tokens from CSPRNG with `HttpOnly` + `Secure` + `SameSite` cookies, rotation on privilege change, logout invalidation, short-lived tokens, CSRF tokens or `SameSite` + origin checks for state-changing requests.
- **Cryptographic failures:** TLS everywhere (HSTS), no hardcoded keys, proper cert validation, AEAD, no weak hashes, secrets in a vault not env logs.
- **SSRF:** server-side requests to user-supplied URLs need allowlists, DNS resolution pinning, blocked link-local/metadata IPs (169.254.169.254), and redirect limits.
- **XSS:** context-aware output encoding (HTML/JS/URL/CSS), a strict Content-Security-Policy, avoid `innerHTML` with untrusted data (use DOMPurify or textContent). In this repo's web studio, `DOMPurify` sanitizes Markdown-rendered HTML.
- **Insecure deserialization:** prefer typed formats and validation; avoid native serialization formats on untrusted input; sign/verify tokens.
- **Security misconfiguration:** remove default credentials, disable directory listing, set security headers (CSP, HSTS, X-Content-Type-Options, Referrer-Policy, frame-ancestors), restrict CORS (no `*` with credentials), least-privilege IAM.
- **Vulnerable & outdated components:** track dependencies, update, SBOM.
- **Logging/monitoring failures:** log auth events, don't log secrets/PII, alert on anomalies, protect log integrity.
- **CSRF & CORS:** understand browser origin model; a permissive CORS policy undermines same-origin protections; CSRF tokens or strict `SameSite` + custom headers.

Defensive extras: security headers review, rate limiting at edge and per-user, CAPTCHA only as a last resort, file upload allowlists + content sniffing + serving from a different origin, password breach checks (k-anonymity HIBP), and privacy data minimization (GDPR-style).

---

## 8. Supply chain, memory safety, and Rust-specific security

- **Memory safety:** ~70% of severe vulnerabilities in large C/C++ codebases are memory-safety issues (buffer overflows, use-after-free). Rust eliminates those classes in safe code; `unsafe` blocks become the audit boundary. Don't treat `unsafe` as forbidden — do constrain it, document safety contracts, and run Miri/loom/fuzzing.
- **Dependency risks:** Supply-chain attacks target typosquatted crates, compromised maintainers, build scripts (`build.rs` runs arbitrary code at compile time), and proc macros. Mitigations:
  - Minimize dependency count; audit new crates (`cargo-tree`, `cargo-vet` for review records).
  - `cargo-deny` for licenses/advisories/bans/duplicates; `cargo-audit` against RustSec advisories; Dependabot/Renovate for updates.
  - Pin and commit `Cargo.lock` for binaries; verify checksums (Cargo does by default); avoid `git` dependencies from untrusted sources.
  - `cargo-auditable` embeds dependency metadata in binaries; SBOM generation (CycloneDX).
  - Review `build.rs` and proc macros; sandbox CI and restrict token permissions (least privilege for `GITHUB_TOKEN`).
- **Secrets management:** environment variables are not secret storage; use a KMS/vault, secret files with tight permissions, short-lived credentials (OIDC federation), and secret scanning (gitleaks, GitHub secret scanning). Never commit `.env` or private keys.
- **Fuzzing & property tests** are security tools: fuzz parsers, protocol decoders, certificate/ASN.1 handlers, and FFI boundaries (see Primer 28).
- **Sandboxing & isolation:** seccomp-bpf, namespaces, WebAssembly sandboxes, process-per-tenant, least-privilege capabilities, immutable infrastructure. Browser sandboxing and site isolation protect users from memory bugs.
- **Formal verification for critical code:** Kani/Prusti/Creusot/Verus for Rust, plus TLA+ for protocols; use for crypto/consensus/auth logic with high assurance needs.

---

## 9. Operations, detection, and incident response

- **Key & certificate lifecycle:** inventory keys/certs, automate renewal (ACME), set expiry alerts, plan rotation, revocation procedures, separate keys per environment/service.
- **Logging & monitoring:** centralize audit logs (who did what, when, from where), immutable log storage, alert on auth failures, permission changes, and unusual data access. Preserve evidence.
- **Vulnerability management:** dependency scanning, container image scanning, patch SLAs, coordinated disclosure (`security.txt`, security@ contact), bug bounty.
- **Incident response:** prepare playbooks (contain, eradicate, recover, postmortem), assume breach, preserve artifacts, communicate. A blameless postmortem should produce concrete fixes and regression tests.
- **Backups & recovery:** encrypted, tested restores, offline/immutable copies (ransomware!), RPO/RTO defined. Backups are part of security.
- **Privacy & compliance:** minimize collection, encrypt PII, retention/deletion workflows, access audits, data residency. Compliance frameworks (SOC 2, ISO 27001) map to controls, not magic.

---

## 10. Frontier

- **Post-quantum cryptography:** NIST PQC standards (ML-KEM, ML-DSA, SLH-DSA) and hybrid deployments; "harvest now, decrypt later" motivates migrating long-lived confidentiality now. Signature migration is harder due to larger keys/certs.
- **Passkeys/WebAuthn:** phishing-resistant public-key authentication replacing passwords; device-bound credentials synced via platform keychains.
- **Confidential computing:** AMD SEV-SNP, Intel TDX, ARM CCA, and enclaves; remote attestation; threat model includes the cloud operator.
- **Zero-knowledge proofs & MPC:** zk-SNARKs/STARKs (Groth16, PLONK, STARKs) for privacy and scaling; threshold signatures and MPC wallets remove single-key custody.
- **Fully homomorphic encryption:** still slow but improving for specific workloads (Palisade/SEAL/OpenFHE); hybrid with MPC.
- **Formal verification & verified crypto:** HACL*, EverCrypt, BoringSSL/fiat-crypto verified field arithmetic, `libcrux` (Rust/verified); increasing use of proof assistants for protocol models.
- **Memory-safe systems adoption:** Rust in Linux/Windows/Android, CISA secure-by-design guidance, and `unsafe` auditing tooling (Miri, Kani, cargo-geiger).
- **Identity & authorization:** OIDC/OAuth hardening, SPIFFE/SPIRE workload identity, macaroons/biscuit capability tokens, policy-as-code (OPA/Cedar).

---

## 11. Build-your-own project ladder

1. **Password vault format:** Argon2id KDF + XChaCha20-Poly1305 AEAD + authenticated header/AAD + versioned file format. Write round-trip and tamper-detection tests.
2. **Encrypted note app:** derive keys with HKDF, encrypt at rest, rotate password, verify associated data binding (wrong file/title fails to decrypt).
3. **Signed update manifest:** Ed25519 signatures over a canonical manifest (version, hash, URL); client verifies signature + hash and rejects rollback/downgrade.
4. **Mini TLS-style handshake (educational only):** X25519 + HKDF + transcript hash + AEAD records on top of TCP; test against tampering/replay; then compare with real TLS 1.3 via `rustls`.
5. **Web auth service:** Argon2id passwords, session cookies (`HttpOnly`, `Secure`, `SameSite`), CSRF protection, rate limiting, lockout, password reset tokens, audit logging, OIDC integration.
6. **JWT verification library wrapper:** algorithm allowlist, issuer/audience/exp validation, key rotation via JWKS cache; test known attack vectors (`alg: none`, HMAC/RSA confusion, `kid` injection).
7. **Fuzzing harness for a parser:** `cargo-fuzz` + `arbitrary` on a JSON/certificate/ASN.1/HTTP parser; fix crashes and add regressions.
8. **Dependency security pipeline:** `cargo-deny`, `cargo-audit`, `cargo-vet`, SBOM, secret scanning, and pinned CI permissions.
9. **Constant-time audit:** compare tag with `subtle`, write a benchmark checking timing variance across inputs, and inspect assembly.

---

## 12. Common pitfalls and glossary

- **Rolling your own crypto / mode:** almost always broken (custom XOR "encryption", ECB, fixed IV/nonce, homemade MAC-then-encrypt).
- **Nonce reuse:** breaks both confidentiality and authenticity for GCM and ChaCha20-Poly1305. Use XChaCha20-Poly1305 with random 192-bit nonces, AES-GCM-SIV, or strict counters/rekeying; 96-bit random-nonce modes have message-count limits.
- **Password hashing with fast hashes:** SHA-256/MD5 are not password KDFs; use Argon2id with per-user salt.
- **Comparing secrets with `==`:** timing leaks; use constant-time equality.
- **Trusting client-side checks:** authorization must be server-side; IDs must be checked against the authenticated principal.
- **Secrets in logs/config/git:** assume they will leak; use a secret manager and rotate.
- **Unverified JWT claims / permissive CORS / missing CSP:** classic web misconfigurations.
- **Ignoring certificate validation errors:** "just disable TLS verification" is how MitM happens.
- **Forgetting rotation and revocation:** keys and certs expire; backup and recovery procedures must be tested.

Glossary: **AEAD** (authenticated encryption with associated data), **AES-GCM** (AEAD block cipher mode), **Argon2id** (memory-hard password KDF), **CSPRNG** (cryptographically secure RNG), **ECDHE/X25519** (key agreement), **Ed25519** (signature scheme), **Forward secrecy** (past sessions safe after long-term key compromise), **HKDF** (KDF from high-entropy secret), **HMAC** (hash-based MAC), **KEM** (key encapsulation mechanism), **Merkle tree** (hash tree), **mTLS** (mutual TLS), **Nonce** (number used once), **PKI** (public key infrastructure), **PQC** (post-quantum cryptography), **PSK** (pre-shared key), **SCT** (signed certificate timestamp), **SSRF** (server-side request forgery), **TLS 1.3**, **Zero trust**.

Further reading: *Serious Cryptography* (Aumasson), *Real-World Cryptography* (Wong), *Cryptography Engineering* (Ferguson, Schneier, Kohno), the Cryptopals challenges, Latacora's "Cryptographic Right Answers", OWASP Top 10 & Cheat Sheet Series, *The Tangled Web* and OWASP ASVS, NIST FIPS/SP 800 series (AES, SHA, PQC), RFC 8446 (TLS 1.3), RFC 9180 (HPKE), and the RustCrypto / *ring* / rustls documentation. Direct links are in the curated [Reference Library](../../RUST_REFERENCES.md).
