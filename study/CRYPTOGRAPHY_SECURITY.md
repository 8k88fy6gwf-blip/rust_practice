# Cryptography & Security — Active Recall Q&A Bank

Threat modeling, AEAD, hashes/KDFs, public-key crypto, TLS/PKI, constant-time code, web security, supply chain, and PQC. Use with primer 27.

<details><summary>What is Kerckhoffs's principle, and how does threat modeling guide security work?</summary>
Kerckhoffs's principle says a cryptosystem must remain secure even if everything about its design is public; only the key is secret. Threat modeling identifies assets, adversaries, trust boundaries, and attack paths (e.g. STRIDE) to prioritize defenses. Core principles include least privilege, defense in depth, secure defaults, fail-closed authorization, complete mediation of every access, minimizing attack surface, and assuming the attacker knows the system. Match defenses to realistic threats and protect the key management lifetime as rigorously as the algorithm choice.
</details>

<details><summary>What is AEAD, what are nonce and AAD requirements, and why is nonce reuse catastrophic?</summary>
AEAD (authenticated encryption with associated data) provides confidentiality, integrity, and authenticity together, e.g. AES-GCM and ChaCha20-Poly1305. The nonce must be unique per key: reusing a nonce under the same key leaks plaintext XOR relations and, for GCM, enables forging authentication tags via keystream/polynomial attacks (in GCM a nonce reuse lets an attacker recover the authentication subkey H, breaking the scheme). AAD is authenticated but not encrypted, used for headers/context binding to prevent confusion attacks. Decryption failure must not reveal details (padding oracles).
</details>

<details><summary>Compare AES-GCM and ChaCha20-Poly1305 and describe safe nonce strategies.</summary>
AES-GCM is fast with hardware AES-NI but uses a 96-bit nonce and has tight usage limits per key (~2^32 random messages before birthday-bound risk, lower for some margins; rekey before). ChaCha20-Poly1305 is fast in software, avoids timing-sensitive tables, and also uses 96-bit nonces; XChaCha20-Poly1305 extends the nonce to 192 bits for safe random nonces. Safe strategies: counter-based nonces with a persistent per-key counter (careful across restarts), random 192-bit nonces where available, key derivation per message/session via HKDF, and rekeying before usage limits. Store nonce alongside ciphertext and bind version/tenant in AAD.
</details>

<details><summary>What security properties define a cryptographic hash, and why are MD5/SHA-1 unsuitable for signatures?</summary>
Cryptographic hashes must be deterministic, fast, preimage-resistant (given h, hard to find m), second-preimage-resistant (given m, hard to find m'), and collision-resistant (hard to find any pair with equal hashes). Collision resistance needs output length n to resist 2^(n/2) birthday attacks. MD5 and SHA-1 have practical chosen-prefix collisions, so signatures/certificates using them can be forged; use SHA-256/SHA-3/BLAKE2/BLAKE3. Hashes are not encryption, and plain hashes are not password KDFs.
</details>

<details><summary>What is HMAC and why must authentication tags be compared in constant time?</summary>
HMAC constructs a MAC from a hash and a secret key (ipad/opad), safe under standard assumptions; KMAC/Blake2 provide keyed MACs directly. Tags must be verified with constant-time comparison (e.g. `subtle::ConstantTimeEq`) because a byte-by-byte `==` returns early and leaks how many prefix bytes matched through timing, allowing tag forgery. Never reuse a MAC as an encryption nonce or mix purposes; use HKDF for domain separation.
</details>

<details><summary>How should passwords be stored and verified?</summary>
Store a memory-hard, salted password hash using Argon2id (or scrypt/bcrypt where constrained), with per-user random salt and tuned work factors (memory, iterations, parallelism) stored alongside the hash; verify with the same parameters and rehash on parameter upgrades or login. Never use fast hashes (SHA-256/MD5) or unsalted hashes. Add rate limiting, account lockout, and optionally a server-side pepper stored in a KMS. Passwords should also be checked against breached-password lists and never logged.
</details>

<details><summary>What is HKDF and how do you derive multiple keys safely?</summary>
HKDF is a key derivation function for high-entropy input: Extract uses HMAC with a salt to produce a pseudorandom key (PRK), and Expand generates arbitrary-length output using HMAC with an info/context string. Use distinct info strings/labels per purpose (e.g. "encryption", "authentication", protocol name, version) so keys are cryptographically independent even if one leaks or is used in a different context. For passwords use Argon2id/PBKDF2 instead; HKDF is not a password hash.
</details>

<details><summary>Why is randomness critical, and what are common RNG mistakes in production?</summary>
Keys, nonces, salts, session tokens, and IVs must come from a CSPRNG seeded by the OS (`getrandom`, `OsRng`, `rand::rngs::OsRng`). Mistakes: seeding a weak PRNG with time/PID, using non-cryptographic PRNGs for secrets, insufficient entropy (e.g. 32-bit tokens), UUID v4 for auth tokens (128 bits but not intended as secret; use ≥128 random bits), and VM snapshot/fork cloning the same RNG state (causing duplicate ECDSA nonces). Deterministic Ed25519 avoids RNG failures in signatures, and libraries should handle key generation.
</details>

<details><summary>How do X25519 key agreement and forward secrecy work?</summary>
Diffie–Hellman over Curve25519: each side generates an ephemeral private scalar a/b, computes public A=aG/B=bG, exchanges them, and derives shared secret abG; use HKDF to derive session keys. X25519 is fast, constant-time, and widely deployed. Ephemeral keys give forward secrecy: a later compromise of long-term keys cannot decrypt past sessions, since the ephemeral private keys were deleted. Validate/use library implementations that reject low-order points; combine with authentication (signatures or PSK) to prevent active MITM.
</details>

<details><summary>Compare Ed25519, ECDSA, and RSA signatures, and cover hybrid public-key encryption.</summary>
Ed25519 (EdDSA) uses the Edwards curve Curve25519, deterministic nonces derived from the key+message, 64-byte signatures, fast verification, and no parameter choices. ECDSA (P-256) is widely used in TLS/web PKI but requires a strong per-message nonce (reuse leaks the private key) and is more fragile. RSA-PSS remains for compatibility but needs large keys (≥2048/3072) and careful padding. Public-key encryption of bulk data is almost always hybrid: ephemeral ECDH + HKDF derive a symmetric key, then AEAD encrypts the data (HPKE/RFC 9180); RSA-OAEP is used for legacy key wrapping. Envelope encryption protects data keys with a KMS/master key and enables rotation.
</details>

<details><summary>Walk through the TLS 1.3 handshake and its key security properties.</summary>
ClientHello carries supported ciphers, key shares (X25519/hybrid PQ), SNI. ServerHello selects parameters and returns its key share; both sides compute ECDHE shared secret and derive handshake keys with HKDF. The server sends EncryptedExtensions, Certificate (chain to a trusted root), CertificateVerify (signature over the handshake transcript), and Finished (MAC over transcript). The client validates chain/hostname/validity/revocation/signature, sends its Finished, and both derive application traffic keys. Properties: forward secrecy (ephemeral ECDHE), 1-RTT (0-RTT resumption has replay risk), encrypted application data and most handshake, removal of RSA key exchange/CBC/compression. `rustls` is a memory-safe implementation.
</details>

<details><summary>How do you validate a certificate chain, and what role do Certificate Transparency and revocation play?</summary>
Verify the signature chain up to a trusted root, check hostname against SAN DNS names (not CN), validity period (clock skew), key usage/extended key usage, basic constraints (is CA), name constraints, and rejection of revoked/misissued certs. Certificate Transparency publishes certs in append-only Merkle logs with signed timestamps (SCTs) so misissuance is detectable; browsers require SCTs. Revocation uses CRLs and OCSP (often Must-Staple or short-lived certs); OCSP stapling avoids leaking client queries. Avoid custom hostname matching and pin only with a rotation/backup plan.
</details>

<details><summary>What makes a handshake/protocol design misuse-resistant? Mention replay, transcripts, downgrade protection, and Noise.</summary>
Use vetted protocols (TLS, Noise, Signal, age) and libraries. Bind all handshake messages, identities, versions, and algorithm choices into a transcript hash that gets signed/MACed to prevent downgrade and parameter-confusion attacks. Include unique nonces/session IDs/counters and bounded timestamp windows for replay protection. Separate keys per direction/purpose with HKDF labels. The Noise protocol framework provides well-analyzed handshake patterns (IK, XX, NN) for custom p2p protocols and is used by WireGuard and libp2p; still prefer existing protocols unless you have a specific need.
</details>

<details><summary>What are common OAuth 2.0/OIDC and JWT security pitfalls?</summary>
For public clients use authorization code + PKCE; enforce exact redirect URI matching; use `state` (and `nonce` for OIDC) against CSRF/replay; keep client secrets out of browsers/mobile apps. For JWTs: verify the signature with an algorithm allowlist (reject `alg: none` and algorithm-confusion attacks), validate issuer, audience, expiry, and key ID, don't trust unverified claims (especially `kid` path traversal), keep tokens short-lived, rotate refresh tokens, and don't store secrets in the base64 payload (JWTs are signed, not encrypted). Prefer established auth servers/libraries over hand-rolled login.
</details>

<details><summary>What is constant-time code, and where do side channels leak in Rust crypto?</summary>
Constant-time code's control flow and memory access patterns do not depend on secret data, preventing timing and cache side channels. Leaks come from secret-dependent branches, indexing tables with secrets (AES T-tables), division/early-exit error paths, `==` on tags/secrets, and panics. Use hardware AES or bitsliced constant-time implementations, `subtle`'s constant-time traits, `zeroize`/`secrecy` for wiping secrets, and audit crate internals. Memory hygiene also matters: secrets copied around on the stack, included in logs/core dumps, or swapped to disk; limit lifetimes and avoid panic messages containing secrets.
</details>

<details><summary>List the OWASP-style web vulnerabilities and their primary defenses.</summary>
Broken access control/IDOR → server-side authorization on every object/tenant. Injection (SQL/command/template) → parameterized queries, typed APIs, avoid shells, output encoding. Authentication failures → MFA/passkeys, rate limiting, Argon2id, secure session cookies (HttpOnly/Secure/SameSite). Cryptographic failures → TLS/HSTS, AEAD, no hardcoded secrets. SSRF → allowlists, block metadata/link-local IPs, pin DNS. XSS → output encoding, CSP, sanitize untrusted HTML (DOMPurify). CSRF → SameSite cookies + tokens/origin checks. Insecure deserialization → typed formats/signing. Misconfiguration → security headers, least-privilege IAM, restricted CORS. Vulnerable components → dependency updates/audits. Logging failures → audit logs without secrets/PII.
</details>

<details><summary>Which Rust supply-chain and memory-safety controls reduce risk?</summary>
Safe Rust eliminates memory-safety bugs (buffer overflow, use-after-free, data races) in safe code; constrain and document `unsafe`, run Miri/loom/fuzzing. For dependencies: minimize crates, review `build.rs` and proc macros (they execute code at compile time), pin `Cargo.lock` for binaries, use `cargo-deny` (licenses/advisories/bans/duplicates), `cargo-audit` (RustSec), `cargo-vet` (audited review records), `cargo-auditable`/SBOMs, and least-privilege CI tokens. Rotate leaked secrets, use `rustls`/RustCrypto/ring, and sandbox tenants with seccomp/namespaces/Wasm. Never commit secrets; use KMS/vault and secret scanning.
</details>

<details><summary>What are the key post-quantum, passkey, and privacy-preserving technologies to watch?</summary>
NIST standardized ML-KEM (Kyber), ML-DSA (Dilithium), and SLH-DSA (SPHINCS+) for post-quantum key exchange/signatures; hybrid X25519+ML-KEM is deployed in TLS to protect against "harvest now, decrypt later". Passkeys/WebAuthn provide phishing-resistant public-key authentication synced by platform keychains. Confidential computing (SEV-SNP, TDX, enclaves with remote attestation) protects data in use from the host operator. Zero-knowledge proofs (SNARKs/STARKs) and MPC enable privacy and scaling; fully homomorphic encryption remains niche but advancing. Verified crypto (HACL*, fiat-crypto, libcrux) and memory-safe languages (Rust) are becoming the baseline for cryptographic implementations.
</details>

<details><summary>What is a Merkle tree, and how is it used in Certificate Transparency and anti-entropy?</summary>
A Merkle tree hashes data leaves pairwise up the tree to a single root hash. Any change alters the root, and a leaf's inclusion can be proven with an O(log n) audit path (sibling hashes), while consistency proofs show an append-only log only grew. Certificate Transparency publishes certificates in append-only Merkle logs and gives clients signed certificate timestamps (SCTs), so a misissued certificate is publicly detectable and browsers can demand proof of logging. Distributed systems use Merkle trees for anti-entropy (compare roots, descend only differing subtrees), Git object integrity, and ZFS/Btrfs checksums.
</details>

<details><summary>How should secrets, keys, and certificates be managed through their lifecycle?</summary>
Generate keys in a CSPRNG or HSM/KMS, never in application source or logs; give each key a single purpose and identity; encrypt data keys with a master key (envelope encryption) so rotation only re-wraps data keys; store secrets in a secret manager injected at runtime with short-lived, least-privilege credentials (OIDC federation over static tokens); automate certificate issuance/renewal (ACME) and alert on expiry; keep offline backups and test restores; define revocation and rotation runbooks, and destroy old keys when no longer needed for decryption. Limit access with audit logging and separate environments so a leak is contained and traceable.
</details>
