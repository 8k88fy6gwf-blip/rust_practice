# Primer 07: Cryptography, Compression, AI Kernels & Frontier CS

> Side-channel-safe crypto, post-quantum lattices, `GF(2^8)` error correction, fractional-bit ANS entropy coding, FlashAttention, e-graphs, ZK proofs, and formal verification.

---

## 1. Cryptography Foundations & Side Channels

Always start with a **threat model**: Who is the adversary — passive eavesdropper, active man-in-the-middle, chosen-ciphertext attacker, or co-located process measuring CPU caches/power? Follow **Kerckhoffs' principle**: security relies solely on the secrecy of the key, never obscurity of the algorithm.

### Constant-Time Discipline

A mathematically unbreakable cipher leaks its entire secret key in milliseconds if execution time or memory access patterns depend on secrets:

1. **No secret-dependent branches:** `if secret_bit == 1 { ... }` leaks via branch prediction & timing.
2. **No secret-dependent table lookups:** `SBOX[secret_byte]` leaks the cache line index (Flush+Reload / Prime+Probe).
3. **No variable-time arithmetic:** Integer `div`/`rem` (`/` and `%`) take variable cycles on most CPUs.

```rust
// Using `subtle` (constant-time ops) + `zeroize` (volatile wipe resisting DCE):
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq};
use zeroize::Zeroize;

fn ct_verify_and_select(mac_a: &[u8; 32], mac_b: &[u8; 32], fallback: u64, ok: u64) -> u64 {
    let eq: Choice = mac_a.ct_eq(mac_b);           // XOR-accumulate all bytes, no early exit
    u64::conditional_select(&fallback, &ok, eq)    // bitwise mask select: (a & !m) | (b & m)
}
// Call `key.zeroize();` on Drop so LLVM cannot optimize away zeroing dead buffers.
```

### Nonce-Reuse Catastrophes (Never Violate Uniqueness)

| Scheme | Catastrophe on Single Nonce / `k` Reuse |
| :--- | :--- |
| **AES-GCM** | Ciphertexts XOR to $P_1 \oplus P_2$ AND GHASH polynomial subtraction recovers the authentication subkey $H$ — attacker can **forge arbitrary tags**! |
| **ChaCha20-Poly1305** | Same keystream XORs plaintexts **and** reuses the one-time Poly1305 key $(r, s)$ — linear algebra recovers $r$ and breaks integrity forever. |
| **ECDSA / DSA** | Signing two messages with the same ephemeral $k$: $s_1 - s_2 \equiv k^{-1}(z_1 - z_2) \pmod n \implies$ solve $k$, then immediately recover private key $d = r^{-1}(s_1 k - z_1)$! (This broke PS3 & Android Bitcoin wallets.) |

---

## 2. Symmetric & Hashing Primitives

| Primitive | Construction | Key Property / Security Note |
| :--- | :--- | :--- |
| **SHA-256** | Merkle-Damgård (block compression) | Vulnerable to **length-extension attacks**: given $H(K \| m)$ and $|K \| m|$, attacker computes $H(K \| m \| \text{pad} \| m')$ without $K$! |
| **SHA-3 / Keccak** | **Sponge** (state $b = r + c$, rate $r$, capacity $c$) | Absorb blocks into rate $r$, permute $f$, squeeze output. Capacity $c$ is never exposed $\implies$ **immune to length extension**. |
| **BLAKE3** | Binary **Merkle tree** of 1 KiB chunks | SIMD-parallel across arbitrary cores; native keyed-hash (MAC), XOF, and KDF modes built in; ~5–10× faster than SHA-256. |
| **HMAC** | $H((K \oplus \text{opad}) \| H((K \oplus \text{ipad}) \| m))$ | Double-pass structure provably defeats Merkle-Damgård length extension. |
| **HKDF** (RFC 5869) | **Extract** (`PRK = HMAC(salt, IKM)`) $\to$ **Expand** (`OKM`) | Distills biased shared secrets (e.g., DH output) into uniform independent subkeys with domain-separation `info`. |

```text
Sponge (SHA-3):   m_0   m_1              out_0   out_1
                   │     │                 ▲       ▲
  Rate r:     0 ──(+)─[f]─(+)─[f]── ... ──[f]─────[f]──
  Capacity c: 0 ──────[ ]─────[ ]─────────[ ]─────[ ]──  (never XORed or emitted directly)

HKDF (RFC 5869):
  salt, IKM ──> [Extract: HMAC(salt, IKM)] ──> PRK (uniform key)
  PRK, info ──> [Expand:  HMAC(PRK, T(i-1) || info || i)] ──> K_1, K_2, ...
```

### AEAD Trade-Off: AES-GCM vs ChaCha20-Poly1305

- **AES-GCM:** Fastest with dedicated silicon (`AES-NI` / ARMv8 crypto + `PCLMULQDQ` carry-less multiply). Fragile in software (table-based AES leaks keys!) and **catastrophic** on nonce reuse. (Prefer AES-GCM-SIV if nonce uniqueness cannot be guaranteed.)
- **ChaCha20-Poly1305:** Built from **ARX** (Add-Rotate-XOR) — **naturally constant-time in pure software**, SIMD-friendly, ideal for mobile/embedded CPUs without AES silicon. `XChaCha20` extends nonces to 192 bits, making random nonces collision-safe.

---

## 3. Public-Key & Post-Quantum Cryptography

- **RSA & Montgomery Multiplication:** Textbook RSA computes $m^e \bmod N$ via binary exponentiation. Divisions by huge $N$ are slow, so implementations transform into **Montgomery form** $\bar{x} = xR \bmod N$ ($R = 2^k$), replacing division with bit-shifts and adds.
- **Diffie-Hellman:** Alice sends $g^a$, Bob sends $g^b$; both compute $g^{ab}$. Security relies on CDH/DDH hardness in the chosen group.
- **Curve25519 / X25519:** Montgomery curve $y^2 = x^3 + 486662x^2 + x$ over prime field $\mathbb{F}_p$, $p = 2^{255} - 19$ (pseudo-Mersenne: reduction after multiply is just a shift + multiply by 19!). Uses **x-only projective coordinates** and the **Montgomery ladder** — every scalar bit executes the *exact same* add+double step with conditional swaps (`cswap`), giving textbook constant-time execution and resisting invalid-curve attacks (twist is also secure). Secret keys are **clamped** (clear bottom 3 bits for cofactor 8, set bit 254, clear bit 255).

```rust
// Constant-time conditional swap (core building block of X25519 Montgomery ladder):
fn cswap(swap: u64, a: &mut [u64; 4], b: &mut [u64; 4]) {
    let mask = 0u64.wrapping_sub(swap & 1); // 0x0000... or 0xFFFF...
    for i in 0..4 {
        let diff = mask & (a[i] ^ b[i]);
        a[i] ^= diff;
        b[i] ^= diff;
    }
}
// Every bit i = 254..=0: cswap(bit ^ prev, &mut r0, &mut r1); ladder_step(&mut r0, &mut r1);
```

### Lattice Intuition & Post-Quantum NIST Standards

Shor's algorithm breaks factoring (RSA) and discrete log (ECC) on a fault-tolerant quantum computer. Lattices resist known quantum attacks:

- **LWE (Learning With Errors):** Given random matrix $A \in \mathbb{Z}_q^{m \times n}$ and $b = A s + e \bmod q$ (with tiny secret noise $e$), recover $s$. Without $e$, Gaussian elimination breaks it in $O(n^3)$; *with* $e$, it reduces to worst-case hard lattice problems (Shortest Vector Problem / SVP).
- **RLWE / Module-LWE:** Replaces unstructured matrix $A$ with polynomials in $R_q = \mathbb{Z}_q[x]/(x^n + 1)$, slashing key sizes from MBs to ~1 KiB and accelerating polynomial products via **NTT** (see Primer 05 §4, e.g., $q = 3329$ in ML-KEM).

| Standard | Former Name | Purpose | Hardness | Key / Sig Size (typical) |
| :--- | :--- | :--- | :--- | :--- |
| **ML-KEM** (FIPS 203) | Kyber | Key encapsulation (replaces X25519) | Module-LWE | PK ~1184 B, CT ~1088 B (768) |
| **ML-DSA** (FIPS 204) | Dilithium | Digital signatures (replaces Ed25519) | Module-LWE + Module-SIS | PK ~1312 B, Sig ~2420 B (44) |

---

## 4. Error Correction & `GF(2^8)` Arithmetic

A code with minimum **Hamming distance** $d_{\min}$ between any two valid codewords can **detect up to $d_{\min} - 1$** bit errors and **correct up to $\lfloor (d_{\min} - 1)/2 \rfloor$** errors (disjoint Hamming balls of radius $t$).

### Galois Field `GF(2^8)` (Bytes as Polynomials over `F_2`)

Treat each byte `b` as a degree-$\le 7$ polynomial with 0/1 coefficients:
- **Addition = Subtraction = XOR** (no carries, since $1 + 1 = 0$ in $\mathbb{F}_2$).
- **Multiplication** = carry-less polynomial product reduced modulo an irreducible degree-8 polynomial (e.g., `0x11d` = $x^8+x^4+x^3+x^2+1$ for Reed-Solomon/QR codes, `0x11b` for AES).

```rust
fn gf256_mul(mut a: u8, mut b: u8, poly: u16) -> u8 { // poly: 0x11d (RS) or 0x11b (AES)
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 { p ^= a; }
        let carry = a & 0x80 != 0;
        a <<= 1;
        if carry { a ^= (poly & 0xff) as u8; }
        b >>= 1;
    }
    p
}
```

- **Reed-Solomon (RS):** Evaluates message polynomial over $\text{GF}(2^8)$ at $n$ points; appending $2t$ parity symbols yields an **MDS** (optimal) code correcting $t$ unknown symbol errors or $2t$ erasures. Decoding: compute **syndromes** $S_j = r(\alpha^j)$ $\to$ find error-locator polynomial $\Lambda(x)$ via Berlekamp-Massey/Euclid $\to$ roots via Chien search $\to$ magnitudes via Forney's formula.
- **LDPC (Low-Density Parity-Check):** Sparse binary parity-check matrix $H$ visualized as a bipartite **Tanner graph** (variable nodes $\leftrightarrow$ check nodes). Decoding runs iterative **belief propagation** (passing log-likelihood ratios back and forth until $H \hat{x} = 0$) — approaching the Shannon limit at linear complexity (used in 5G, Wi-Fi 6, SSDs).

```text
Reed-Solomon RS(n, k):  [  k data symbols  |  2t parity symbols  ]  (fixes t errors or 2t erasures)

LDPC Tanner Graph (sparse H):
  Var nodes  (bits):    (x0)   (x1)   (x2)   (x3)   (x4)
                          \   /  \      \   /  \   /
  Check nodes (XOR=0):    [c0]    [c1]   [c2]   ...   <── iterative LLR message passing
```

- **DNA Storage Constraints:** Synthesis/sequencing drops/inserts bases and degrades on extremes. Practical codecs enforce **no long homopolymer runs** (e.g., `AAAA`), **40–60% GC content**, and layer RS/fountain outer codes to survive dropped oligos and indels.

---

## 5. Modern Compression & Asymmetric Numeral Systems

Compression splits into **modeling/transform** (remove redundancy) and **entropy coding** (pack symbols near Shannon entropy $H = -\sum p_i \log_2 p_i$ bits/symbol).

| Stage / Codec | Technique | Trade-Off |
| :--- | :--- | :--- |
| **LZ77 / LZ4 / Snappy** | Emit `(distance, length)` back-references into sliding window | Multi-GB/s decompression; moderate ratio (byte-aligned tokens, no entropy coder) |
| **BWT + MTF + RLE** (`bzip2`) | Burrows-Wheeler clusters contexts $\to$ Move-To-Front turns clusters into tiny ints | High ratio, slow compression/decompression |
| **Canonical Huffman** | Optimal **integer-bit** prefix-free tree; **code lengths alone** reconstruct canonical codes | Fast table lookup, but wastes up to 1 bit/symbol on skewed distributions ($p=0.99$ needs 1 bit vs 0.014!) |
| **rANS / tANS (FSE)** | Encodes symbols into a single integer **state** $x$ | **Fractional-bit precision** like arithmetic coding at **Huffman-like table speed!** |
| **Zstandard (`zstd`)** | LZ77 + **Huffman** for literals + **FSE (tANS)** for match lengths/offsets/dists | Near-zlib/lzma ratio at LZ4-class decoding speed |

```text
Canonical Huffman example (transmit ONLY code lengths; sort by (len, symbol)):
  Lengths (Kraft sum 1/2 + 1/4 + 1/8 + 1/8 = 1): C:1, A:2, B:3, D:3
  Rule: code starts at 0; increment per symbol; shift left by (len_i - len_{i-1})
  ==>  C(1): 0  |  A(2): (0+1)<<1 = 10  |  B(3): (10+1)<<1 = 110  |  D(3): 111

Zstandard (zstd) Frame Pipeline:
  Input bytes ──> [ LZ77 Matcher ] ─┬─> Literals  ──> [ Huffman ] ──┐
                                    └─> Sequences ──> [   FSE   ] ──┴─> Compressed Block
```

### Asymmetric Numeral Systems (rANS) — The Exact Math

Instead of assigning each symbol its own bit string, rANS maintains a single natural-number state $x$ acting like a LIFO stack of fractional bits. Scale probabilities to integers $f_s$ summing to $M = 2^k$ with cumulative `cdf[s]`.

- **Encode symbol $s$** (increases $x$ by factor $\approx M / f_s = 1/p_s$, i.e., adds $\log_2(1/p_s)$ bits!):
  $$C(x, s) = \left\lfloor \frac{x}{f_s} \right\rfloor M + \text{cdf}[s] + (x \bmod f_s)$$
- **Decode** (exact inverse!): pick $s$ with $\text{cdf}[s] \le (x \bmod M) < \text{cdf}[s] + f_s$, then:
  $$x' = f_s \cdot \left\lfloor \frac{x}{M} \right\rfloor + (x \bmod M) - \text{cdf}[s]$$
- **Renormalization:** Keep $x \in [L, bL)$ by streaming out the low bytes whenever $x$ would overflow before encoding, and refilling low bytes whenever $x < L$ after decoding. **tANS (FSE)** precomputes the entire transition into a lookup table — zero multiplies/divisions!

```rust
struct Sym { freq: u32, cdf: u32 } // sum(freq) == 1 << PROB_BITS
const PROB_BITS: u32 = 12;
const M: u32 = 1 << PROB_BITS;

fn rans_encode_sym(x: u32, s: Sym) -> u32 {
    (x / s.freq) * M + s.cdf + (x % s.freq)
}
fn rans_decode_sym(x: u32, s: Sym) -> u32 { // caller found s containing x & (M - 1)
    s.freq * (x >> PROB_BITS) + (x & (M - 1)) - s.cdf
}
```

---

## 6. Modern AI Kernels, Retrieval & Frontier CS

### Reverse-Mode Autodiff & Online Safe-Softmax (FlashAttention)

- **Reverse-mode autodiff:** Records operations onto a tape. A single backward pass computes exact **vector-Jacobian products (VJPs / adjoints)** $\bar{x} = \frac{\partial L}{\partial x} = \sum_y \bar{y}\frac{\partial y}{\partial x}$ for **all $N$ parameters simultaneously** in ~2× the cost of one forward pass (forward-mode would need $N$ passes!).
- **FlashAttention (SRAM-tiled attention):** Standard attention materializes the $N \times N$ matrix $S = QK^T / \sqrt{d}$ in slow **HBM** ($O(N^2)$ memory traffic). FlashAttention streams tiles of $K, V$ into fast on-chip **SRAM** and maintains two tiny running scalars per query row — running max $m$ and running denominator $l$ — rescaling the accumulated output $O$ on the fly:

$$\begin{aligned}
m_{\text{new}} &= \max\!\big(m_{\text{old}},\; \operatorname{rowmax}(S_{\text{tile}})\big) \\
l_{\text{new}} &= e^{m_{\text{old}} - m_{\text{new}}}\, l_{\text{old}} \;+\; \operatorname{rowsum}\!\big(e^{S_{\text{tile}} - m_{\text{new}}}\big) \\
O_{\text{new}} &= \operatorname{diag}\!\big(e^{m_{\text{old}} - m_{\text{new}}}\big)\, O_{\text{old}} \;+\; e^{S_{\text{tile}} - m_{\text{new}}}\, V_{\text{tile}}
\end{aligned}$$

After the final tile, divide once: $O \leftarrow \operatorname{diag}(l)^{-1} O$. **Mathematically identical** to full softmax attention, numerically overflow-free, and reduces the extra attention memory footprint from $O(N^2)$ to **$O(N)$** — tiling reduces HBM traffic substantially, though traffic remains quadratic in sequence length.

```rust
// Online safe-softmax accumulator for a single query row over one K/V tile:
fn update_tile(m: &mut f32, l: &mut f32, o: &mut [f32], s_tile: &[f32], v_tile: &[&[f32]]) {
    let m_tile = s_tile.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let m_new = m.max(m_tile);
    let alpha = (*m - m_new).exp();              // rescale factor for old accumulator
    *l *= alpha;
    for oi in o.iter_mut() { *oi *= alpha; }
    for (&s, v) in s_tile.iter().zip(v_tile) {
        let p = (s - m_new).exp();
        *l += p;
        for (oi, &vj) in o.iter_mut().zip(*v) { *oi += p * vj; }
    }
    *m = m_new;
}
```

### Quantization, MoE & HNSW Vector Search

- **Quantization (memory-bandwidth bound LLM decode):**
  - `Q8_0`: blocks of 32 weights stored as `i8` plus one `fp16` scale $s$ ($\approx 8.5$ bits/weight, near-lossless).
  - `FP8` (`E4M3` weights/activations, `E5M2` gradients): native Hopper/Blackwell tensor-core throughput.
  - `FP4` / `NF4`: 4-bit normal-float lookup table matching bell-curved weights — cuts VRAM 4× vs FP16.
- **Sparse MoE (Mixture of Experts):** A learned router sends each token to only top-$k$ (e.g., 2 of 64) FFN experts. Massive parameter capacity at fixed FLOPs/token; requires an **auxiliary load-balancing loss** (or bias adjustment) so tokens don't collapse onto 1–2 experts.
- **HNSW (Hierarchical Navigable Small World):** Multi-layer proximity graph generalizing a **skip list** to high-dimensional vectors. Search starts at a sparse top layer, greedily jumps closer, descends layer by layer, and runs a beam search (`efSearch`) at layer 0 (`M` controls degree/memory). Delivers sub-millisecond >95% recall@10 over millions of embeddings.

```text
HNSW Multi-Layer Descent (q = query vector):
  Layer 2 (long hops):    o─────────────────────────> o       (enter here, greedy hop)
                                                      │
  Layer 1 (medium):       o──────> o──────> o─────────┘       (refine neighborhood)
                                            │
  Layer 0 (dense, beam):  o──o──o──o──q*────o──o──o           (efSearch beam returns top-k)
```

### E-Graphs, Zero-Knowledge Proofs & Formal Verification

- **E-Graphs & Equality Saturation (`egg`):** Traditional compilers apply rewrite rules destructively — applying rule A can hide a better optimization enabled by rule B (**phase-ordering problem**). An **e-graph** groups equivalent expressions into **e-classes** (union-find + hashcons congruence closure). Rewrites *add* edges without deleting old terms; once saturated (or timed out), an extractor picks the lowest-cost AST in one shot!

```text
E-class { (a * 2) / 2,  (a << 1) / 2,  a * (2 / 2),  a }  ──extract min cost──>  a
```

- **Zero-Knowledge Proofs (Prover convinces Verifier without leaking witness $w$):**
  1. **Arithmetization:** Encode program execution as polynomial constraints over a finite field.
  2. **Proof systems:**
     - **R1CS** (e.g., Groth16): rank-1 quadratic gates $A z \circ B z = C z$; tiny proofs (~200 B), fast verify, needs per-circuit **trusted setup**.
     - **PLONK:** custom gates + permutation/copy arguments over a universal SRS (one setup fits all circuits up to size $N$).
     - **STARK:** Algebraic Intermediate Representation (AIR) over execution trace + **FRI** low-degree test; **transparent** (no trusted setup) & **post-quantum** (hash-based), larger proofs (~50–200 KB).
  3. **Fiat-Shamir heuristic:** Converts interactive verifier randomness into a deterministic **hash of the transcript so far**, yielding a non-interactive proof (be careful to hash *every* prior message — omitting one breaks soundness!).

```text
Interactive:     Prover ──msg1──> Verifier ──random r1──> Prover ──msg2──> Verifier
Fiat-Shamir:     r1 = H(domain_sep || public_input || msg1)   (non-interactive, public-coin)
```

- **Formal Verification Landscape:**

| Approach | Example Tools | Guarantee | Trade-Off |
| :--- | :--- | :--- | :--- |
| **Bounded Model Checking** | **Kani** (CBMC) | Proves no panic/UB/assertion failure for all inputs up to loop bound | Push-button automation; loops need explicit unwind bounds |
| **Deductive Verification** | **Verus**, Creusot (SMT/Z3) | Unbounded mathematical correctness (`requires`/`ensures`/`invariant`) | Highest power; human writes loop invariants & proof lemmas |
| **Proof-Carrying Code** | Lean / Coq / TCB checker | Tiny trusted kernel mechanically verifies untrusted proof certificate | Ultimate TCB minimization; high authoring effort |

```rust
// Kani harness example: proves property holds for EVERY possible (a, b) in u32::MIN..=u32::MAX.
#[cfg(kani)]
#[kani::proof]
fn verify_midpoint_no_overflow() {
    let a: u32 = kani::any();
    let b: u32 = kani::any();
    let mid = a.min(b) + (a.abs_diff(b) >> 1);
    assert!(mid >= a.min(b) && mid <= a.max(b));
}
```
