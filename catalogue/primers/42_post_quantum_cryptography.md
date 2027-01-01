# Primer 42: Post-Quantum Cryptography & Cryptographic Engineering — Lattices, Hashes, Codes & Migration

> Quantum-threat economics, hard problems, NIST PQC standards (ML-KEM, ML-DSA, SLH-DSA), hybrid protocols, constant-time Rust implementations, and crypto-agility.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Symmetric/hash/classical primitives and quantum basics | [Primer 27 — Cryptography & Security](27_cryptography_security.md), [Primer 30 — Physics & Simulation](30_physics_scientific_simulation.md) |
| 2 | Lattice, hash-based, code-based, multivariate and isogeny families | `ALG-83`, `ALG-84`, `ALG-88` |
| 3 | Standardized ML-KEM / ML-DSA / SLH-DSA and hybrid migration | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 4 | Side-channel/constant-time engineering and Rust ecosystem | [Primer 41 — Architecture & Performance](41_computer_architecture_performance.md) |

Shor's algorithm breaks integer factorization and discrete logarithms (RSA, finite-field DH, elliptic curves) in polynomial time on a sufficiently large fault-tolerant quantum computer. Symmetric crypto and hashes are affected by Grover's quadratic speedup, so double key lengths and prefer 256-bit security margins. **Implementations here are for learning; production PQC must use audited libraries and never roll your own protocol crypto.**

## Hard problems and families

**Lattice-based cryptography** relies on Learning With Errors (LWE), Ring-LWE, and Module-LWE/SIS: given noisy linear equations modulo q, recover secrets or find short vectors in high-dimensional lattices. LWE supports public-key encryption/KEM (ML-KEM, formerly Kyber), and lattice signatures (ML-DSA, formerly Dilithium) via Fiat-Shamir with aborts. Module-LWE balances security, key sizes, and performance; implementation challenges include rejection sampling, constant-time arithmetic, NTT correctness, and side-channel masking.

**Hash-based signatures** (SLH-DSA / SPHINCS+, plus stateful XMSS/LMS) derive security from hash preimage/collision resistance using Merkle trees with one-time signatures (WOTS+) and few-time signatures (FORS). They are conservative but have large signatures and slower verification/signing; stateful schemes must never reuse a one-time key.

**Code-based** (Classic McEliece, BIKE/HQC) relies on decoding random linear codes or quasi-cyclic codes; McEliece has long-standing security but large public keys. **Multivariate** schemes rely on solving systems of quadratic equations; **isogeny-based** schemes (e.g., SIKE) suffered devastating cryptanalysis and were withdrawn — a reminder that newer assumptions need sustained scrutiny.

```rust
// Educational Regev-style toy LWE (INSECURE parameters; see labs/pqc-lab).
// Public key: rows `a[i]` (length n) and b[i] = a[i]·s + e[i] mod q.
// Encrypt bit `message` with random small vector `r`:
//   u[j] = sum_i a[i][j] * r[i] mod q
//   v    = sum_i b[i] * r[i] + message * floor(q/2) mod q
pub fn lwe_encrypt(
    a: &[Vec<i64>],
    b: &[i64],
    message: i64,
    r: &[i64],
    q: i64,
) -> (Vec<i64>, i64) {
    let n = a.first().map_or(0, Vec::len);
    let mut u = vec![0i64; n];
    let mut v = 0i64;
    for (ai, &ri) in a.iter().zip(r) {
        for (uj, &aij) in u.iter_mut().zip(ai) {
            *uj = (*uj + aij * ri) % q;
        }
    }
    for (&bi, &ri) in b.iter().zip(r) { v = (v + bi * ri) % q; }
    for uj in &mut u { *uj = uj.rem_euclid(q); }
    v = (v + message * (q / 2)).rem_euclid(q);
    (u, v)
}

pub fn lwe_decrypt(u: &[i64], v: i64, s: &[i64], q: i64) -> i64 {
    let dot: i64 = u.iter().zip(s).map(|(&uj, &sj)| uj * sj).sum();
    let diff = (v - dot).rem_euclid(q);
    if diff > q / 2 { 1 } else { 0 }
}
```

The decryption phase `v − s·u` cancels the `a·s·r` term and leaves `message·⌊q/2⌋ + noise`, so rounding to the nearer multiple of `⌊q/2⌋` recovers the bit. Use `u128`/`i128` intermediates for larger toy parameters; real ML-KEM uses NTT arithmetic and centered binomial noise.

## NIST standards and migration

NIST finalized FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), and FIPS 205 (SLH-DSA) for general PQC; these define parameter sets, encodings, and security categories. Hybrid key exchange combines classical X25519/ECDH with ML-KEM (e.g., X25519MLKEM768 in TLS) so security holds if either survives; signatures may combine classical + PQC during transition. Plan **crypto-agility**: inventory algorithms, avoid hardcoded cipher choices, version wire formats, support algorithm identifiers, and test downgrade resistance.

Protocol concerns: transcript binding, domain separation, replay/reflection protection, key confirmation, and KDF binding of hybrid shared secrets. Signature sizes affect certificates, QUIC/TLS handshakes, DNSSEC, and firmware update formats; budget bandwidth and fragmentation carefully.

## Constant-time and side-channel engineering

Timing attacks learn secrets from data-dependent branches, memory indices, division/modulo latency, and variable-time bigint math. Techniques: fixed-time comparisons (`subtle`), masked arithmetic, conditional moves, constant-time bounds checks, avoiding secret-dependent memory access, and using hardware constant-time instructions when available. Statistical leakage tests (TVLA), formal verification, and fuzzing help, but masking/validation against fault attacks is specialized. Rejection sampling in ML-DSA must be constant-time to avoid leaking nonce/secret information.

Rust helps with memory safety, but optimizers can turn "branchless" code into branches; inspect assembly and use audited crates. Zeroize secrets (`zeroize`), avoid swapping/coredumps, limit secret lifetimes, and use secure RNGs (`getrandom`, `rand` with OS entropy). Never log secrets or compare tags with `==` early-exit loops.

## Rust ecosystem & crates

| Crate / project | Use |
|---|---|
| `pqcrypto` / `pqcrypto-kyber`, `pqcrypto-dilithium` | Bindings to reference PQClean implementations (check maintenance/active variants) |
| `ml-kem`, `ml-dsa` crates (verify maturity/source) | Pure-Rust FIPS 203/204 implementations; audit before production |
| `aws-lc-rs` / `rustls` | TLS stack with hybrid PQC support as versions advance |
| `ring` | Audited classical primitives (PQC support evolving) |
| `subtle` | Constant-time choice/equality primitives |
| `zeroize` | Secure secret memory clearing |
| `getrandom` | OS-backed CSPRNG |
| `proptest` / `cargo-fuzz` | Differential/property testing of encodings and arithmetic |

## Verification and deployment checklist

- Test known-answer vectors (KATs) from NIST submissions/standards, round trips, malformed ciphertexts, and boundary parameter sets.
- Differential-test optimized NTT/matrix arithmetic against a naive reference; use Miri for `unsafe`; check constant-time properties by inspection/leakage tests.
- Use randomized fuzzing for decoders (key/ciphertext/signature parsing was historically vulnerable).
- Keep classical + PQC hybrid during migration; benchmark handshake size/latency and certificate chain growth.
- Treat key compromise and quantum timeline as risk-management decisions; follow NIST/BSI/ANSSI transition guidance and your threat model.

## Hands-on exercises

1. Implement toy LWE encryption/decryption and show how noise growth causes decryption failure as parameters shrink.
2. Implement ML-KEM's NTT/matrix operations conceptually and compare against a schoolbook reference for small n.
3. Build a Merkle hash-based signature toy and demonstrate the one-time key reuse vulnerability.
4. Add `subtle`-based constant-time selection and compare generated assembly/branches.
5. Model a hybrid X25519 + ML-KEM handshake transcript in a toy protocol and test transcript binding.
6. Write a migration inventory tool that flags classical asymmetric algorithms and outdated RSA/DH key sizes in code/configs.

## Further reading

- [NIST Post-Quantum Cryptography project](https://csrc.nist.gov/projects/post-quantum-cryptography)
- [NIST FIPS 203 — ML-KEM](https://csrc.nist.gov/pubs/fips/203/final)
- [NIST FIPS 204 — ML-DSA](https://csrc.nist.gov/pubs/fips/204/final)
- [NIST FIPS 205 — SLH-DSA](https://csrc.nist.gov/pubs/fips/205/final)
- [PQ-Crystals Kyber/Dilithium](https://pq-crystals.org/)
- [Rust `subtle` documentation](https://docs.rs/subtle/latest/subtle/)
- [Rust `zeroize` documentation](https://docs.rs/zeroize/latest/zeroize/)
- [Rust `pqcrypto` documentation](https://docs.rs/pqcrypto/latest/pqcrypto/)
