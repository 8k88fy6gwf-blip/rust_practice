# Post-Quantum Cryptography & Cryptographic Engineering — Active Recall Q&A Bank

Companion to [Primer 42 — Post-Quantum Cryptography & Cryptographic Engineering](../catalogue/primers/42_post_quantum_cryptography.md). Covers quantum threats, PQC families, FIPS standards, hybrid migration, and constant-time Rust.

<details><summary>Why does Shor's algorithm threaten RSA and ECC?</summary>
Shor's algorithm uses quantum period-finding to solve integer factorization and discrete logarithm problems in polynomial time, breaking RSA, finite-field DH, and elliptic-curve cryptography on a sufficiently large fault-tolerant quantum computer.
</details>

<details><summary>How does Grover's algorithm affect symmetric keys and hashes?</summary>
Grover gives a quadratic speedup for unstructured search, effectively halving symmetric key security and reducing collision/preimage margins. Doubling key sizes (e.g., AES-256, SHA-256/384) preserves adequate margins.
</details>

<details><summary>What is Learning With Errors (LWE)?</summary>
Recovering a secret vector s from noisy linear equations b = A s + e mod q. The noise e makes the problem conjectured hard even for quantum computers and underpins ML-KEM and related lattice schemes.
</details>

<details><summary>What is Module-LWE and why is it used in ML-KEM?</summary>
A structured lattice variant over modules/polynomial rings that balances security, key sizes, and efficient NTT-based arithmetic. ML-KEM uses Module-LWE for practical KEM performance.
</details>

<details><summary>What are the NIST standardized PQC algorithms and their roles?</summary>
FIPS 203 ML-KEM (key encapsulation), FIPS 204 ML-DSA (lattice signatures), and FIPS 205 SLH-DSA (stateless hash-based signatures). ML-KEM is primarily for key exchange, not direct message encryption.
</details>

<details><summary>Why are hash-based signatures considered conservative?</summary>
Their security reduces to well-understood hash function properties (preimage/collision resistance) and has no algebraic hardness assumptions, though signatures are large and signing/verification can be slower.
</details>

<details><summary>Why must stateful hash-based signatures (XMSS/LMS) never reuse a one-time key?</summary>
Reusing a WOTS+ one-time key across two messages reveals enough information to forge signatures. Key state must be persisted atomically and backup/restore must never roll it back.
</details>

<details><summary>What is a hybrid key exchange and why deploy it now?</summary>
Combine classical (e.g., X25519) and PQC (e.g., ML-KEM) shared secrets via a KDF so the session is secure if either algorithm remains unbroken. It protects against both quantum and undiscovered classical weaknesses.
</details>

<details><summary>What is crypto-agility?</summary>
Designing protocols/software so algorithms and parameters can be negotiated or swapped without redesign: explicit algorithm IDs, versioned formats, stored metadata, and avoiding hardcoded cipher choices.
</details>

<details><summary>Why are ML-DSA rejection loops a side-channel risk?</summary>
Variable rejection counts or non-constant-time checks can leak information about secret nonces/keys. Implementations must use constant-time sampling and checks.
</details>

<details><summary>What is constant-time code and how is it achieved in Rust?</summary>
Code whose control flow and memory access patterns do not depend on secrets. Use `subtle` constant-time equality/selection, masked arithmetic, fixed loops, and inspect assembly to prevent compiler-introduced branches.
</details>

<details><summary>Why is early-exit byte comparison dangerous for MACs/signatures?</summary>
It leaks how many prefix bytes matched via timing, enabling tag forgery. Compare all bytes in constant time using `subtle::ConstantTimeEq` or library primitives.
</details>

<details><summary>Why are signature sizes a migration challenge?</summary>
PQC signatures and keys are much larger than ECDSA/Ed25519, increasing certificate chains, TLS/QUIC handshake bytes, DNSSEC records, and firmware/update sizes; protocols may need fragmentation and size limits revisited.
</details>

<details><summary>What happened with SIKE/isogeny-based cryptography?</summary>
A 2022 cryptanalysis broke the SIDH/SIKE parameter sets in classical polynomial time, leading NIST to remove it from consideration. It shows why new assumptions need years of scrutiny and conservative deployments.
</details>

<details><summary>What is key encapsulation (KEM) versus public-key encryption?</summary>
A KEM generates/encapsulates a fresh symmetric key using a public key and decapsulates it with the private key, avoiding arbitrary-length message decryption pitfalls and enabling hybrid KDF composition.
</details>

<details><summary>What is domain separation and why is it important in PQC protocols?</summary>
Hashing distinct protocol contexts with distinct prefixes/labels prevents cross-protocol attacks where a signature/hash from one context is reused in another.
</details>

<details><summary>How do you test a PQC implementation?</summary>
Known-answer vectors (KATs), round-trip/property tests, differential tests against reference implementations, fuzzing decoders, malformed input tests, Miri for unsafe, and side-channel leakage testing.
</details>

<details><summary>Why is decapsulation failure handling subtle in KEMs?</summary>
A failed decapsulation must return a pseudorandom shared secret (implicit rejection) rather than an error distinguishable to attackers, preventing chosen-ciphertext side channels (as in Kyber's Fujisaki-Okamoto transform).
</details>

<details><summary>Which Rust crates support PQC and side-channel-safe coding?</summary>
`pqcrypto` bindings (check maintenance), pure-Rust `ml-kem`/`ml-dsa` crates (audit maturity), `subtle` for constant-time ops, `zeroize` for secret wiping, `getrandom` for OS CSPRNG, and `rustls`/`aws-lc-rs` for TLS integration.
</details>

<details><summary>What should a PQC migration plan include?</summary>
Cryptographic inventory, data-lifetime analysis (harvest-now-decrypt-later), algorithm prioritization, hybrid deployment, protocol/size throughput testing, crypto-agility, key management updates, and vendor/standards tracking.
</details>
