# Primer 19: DeepSeek Innovations — MLA, Fine-Grained MoE, FP8, MTP & GRPO Reasoning

> DeepSeek's rise came from co-designing architecture, training systems, and reinforcement learning under tight compute budgets. This primer explains each major idea with enough math to implement it: Multi-head Latent Attention (MLA), DeepSeekMoE and auxiliary-loss-free balancing, FP8 training with tiling, Multi-Token Prediction, DualPipe, GRPO and the R1 reasoning recipe, and DeepSeek Sparse Attention. Figures are from the published technical reports/releases; consult the papers for exact hyperparameters as later versions evolve.

---

## 1. Timeline and Context

| Release | Date | Key ideas |
| :--- | :--- | :--- |
| DeepSeek Coder / LLM | 2023 | Code and general LLMs; scaling-law study; open weights |
| DeepSeekMath 7B | Feb 2024 | **GRPO** introduced for math reasoning; large math pretraining corpus |
| DeepSeek-V2 | May 2024 | **MLA** + **DeepSeekMoE**; 236B total / 21B active; ~93% KV-cache reduction claimed vs DeepSeek 67B |
| DeepSeek-Coder-V2 | Jun 2024 | MoE code model; 338 languages; long context |
| DeepSeek-VL2 / Janus | Dec 2024 / Jan 2025 | MoE vision-language; decoupled visual encoding for understanding + generation |
| DeepSeek-V3 | Dec 2024 | 671B total / 37B active MoE; **FP8 mixed-precision training**, **MTP**, **DualPipe**, auxiliary-loss-free balancing; 14.8T training tokens |
| DeepSeek-R1 / R1-Zero | Jan 2025 | **GRPO** at scale with rule-based rewards; pure-RL reasoning (**R1-Zero**), cold-start + multi-stage RL pipeline, dense-model distillation; MIT-licensed R1 |
| Open-source infra week | Feb 2025 | FlashMLA, DeepEP, DeepGEMM, DualPipe, EPLB, 3FS & smallpond released |
| DeepSeek-V3.1 | Aug 2025 | Hybrid thinking/non-thinking mode; FP8 UE8M0 scale format; agent/tool-use focus |
| DeepSeek-V3.2-Exp | Sep 2025 | **DeepSeek Sparse Attention (DSA)** with lightning indexer; sparse long-context training/inference; API price cut |
| DeepSeek-OCR | Oct 2025 | Optical 2D token compression for long documents ("contexts optical compression") |

> The field moves fast. Treat the list above as the foundation; always read the latest official technical report before reproducing "current" DeepSeek models.

**Why the efficiency obsession?** DeepSeek trained frontier models with far fewer GPU-hours than contemporaries. Their reported V3 run took 2.788M H800 GPU-hours (roughly 2.788M × $2/hour ≈ $5.6M at assumed rental prices, excluding prior research/cluster costs). This came from architecture (MoE, MLA), numerics (FP8), parallelism/communication (DualPipe, DeepEP), and data/RL recipe improvements — a masterclass in **algorithm–system co-design**.

---

## 2. Multi-head Latent Attention (MLA)

### Problem with standard attention cache

In MHA/GQA decoding, the KV cache stores per-token keys and values for every layer:

`cache bytes/token/layer = 2 × H_kv × d_h × bytes_elem`

Long contexts and large batches make this the bottleneck for serving. GQA shrinks `H_kv` (sharing K/V heads), but MLA compresses the **latent KV representation** itself with low-rank projection, then reconstructs K/V on the fly.

### The MLA formulas

Let `d` be model hidden size, `n_h` heads, `d_h` head dim, `d_c` KV compression dim (e.g., `4 d_h`), `d_h^R` decoupled RoPE dim (e.g., `d_h/2`).

For token hidden state `h_t ∈ R^d`:

1. **KV compression (cache-friendly):**
   - `c_t^{KV} = W^{DKV} h_t` where `W^{DKV} ∈ R^{d_c × d}` — the compressed latent, cached per token.
   - `k_t^C = W^{UK} c_t^{KV}`, `v_t^C = W^{UV} c_t^{KV}` (content K/V, reconstructed; not cached).
2. **Decoupled RoPE key (also cached):**
   - `k_t^R = RoPE(W^{KR} h_t)` where `W^{KR} ∈ R^{d_h^R × d}`.
3. **Query compression:**
   - `c_t^Q = W^{DQ} h_t` (`d_c'`), `q_t^C = W^{UQ} c_t^Q`, `q_t^R = RoPE(W^{QR} c_t^Q)`.
4. **Per-head attention** (head `i`):
   - `q_{t,i} = [q_{t,i}^C ; q_{t,i}^R] ∈ R^{d_h + d_h^R}`
   - `k_{j,i} = [k_{j,i}^C ; k_{t? j}^R] ∈ R^{d_h + d_h^R}` (content from latent, RoPE part shared across heads)
   - `v_{j,i} = v_{j,i}^C`
   - `O_{t,i} = Σ_j softmax_j( q_{t,i}^T k_{j,i} / sqrt(d_h + d_h^R) ) v_{j,i}`.

**What is cached per token per layer:** just `c_t^{KV} ∈ R^{d_c}` and `k_t^R ∈ R^{d_h^R}`. Compared to MHA's `2 n_h d_h`, with typical values (e.g., `n_h=128, d_h=128, d_c=512, d_h^R=64`) this is ~ (512+64)/(2·128·128) ≈ 1.7% of the cache — hence DeepSeek-V2's reported **93.3% KV-cache reduction** and **5.76×** higher max generation throughput vs their 67B dense model.

### Matrix absorption for inference

Naively reconstructing `k^C = W^{UK} c^{KV}` and `v^C = W^{UV} c^{KV}` every step costs `O(d_c · n_h d_h)` per token per layer, and attention then multiplies by them. Because attention is linear in K and V, we can fold `W^{UK}` into the query projection and `W^{UV}` into the output projection:

- Score: `q^C (W^{UK} c^{KV})^T = (q^C W^{UK}) c^{KV T}` — project query once (`W^{UK}` absorbed), then dot with cached latent `c^{KV}`.
- Output: `Σ_j P_{ij} (W^{UV} c_j^{KV}) = (Σ_j P_{ij} c_j^{KV}) W^{UV}` — attend over latent values then project output once.
- The RoPE part `k^R` stays explicit (it cannot be absorbed across positions because of the rotation), and is shared across heads to keep it small.

This is why FlashMLA kernels operate directly on the compressed latent cache, avoiding both cache memory and dequantization overhead.

### Rust-style forward sketch (single token decode)

```rust
// Shapes: h [d], c_kv [d_c], k_r [d_hr], c_q [dq], q_c [n_h, d_h], q_r [n_h, d_hr]
// Cached per layer: c_kv, k_r (and positions handled by RoPE before caching k_r)
struct MlaConfig { n_h: usize, d_h: usize, d_c: usize, d_hr: usize }

fn mla_decode_step(
    cfg: &MlaConfig,
    q_c: &[f32],          // n_h * d_h, already absorbed with W_UK per head
    q_r: &[f32],          // n_h * d_hr, RoPE applied at current position
    cache_c_kv: &[Vec<f32>], // one d_c latent per past position
    cache_k_r: &[Vec<f32>],  // one d_hr RoPE key per past position (shared heads)
    v_latent_out: &mut [f32], // output accumulators per head after attention over c_kv
    scale: f32,
) {
    for head in 0..cfg.n_h {
        let qc = &q_c[head * cfg.d_h..(head + 1) * cfg.d_h];
        let qr = &q_r[head * cfg.d_hr..(head + 1) * cfg.d_hr];
        // logits over cached positions: qc · c_kv + qr · k_r
        let mut logits: Vec<f32> = cache_c_kv.iter().zip(cache_k_r).map(|(c, kr)| {
            let a: f32 = qc.iter().zip(c).map(|(x, y)| x * y).sum();
            let b: f32 = qr.iter().zip(kr).map(|(x, y)| x * y).sum();
            (a + b) * scale
        }).collect();
        // stable softmax
        let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut denom = 0.0;
        for l in &mut logits { *l = (*l - max).exp(); denom += *l; }
        // attend over latent values c_kv (W_UV absorbed into output projection later)
        let out = &mut v_latent_out[head * cfg.d_c..(head + 1) * cfg.d_c];
        for (p, w) in logits.iter().enumerate() {
            let w = *w / denom;
            for j in 0..cfg.d_c { out[j] += w * cache_c_kv[p][j]; }
        }
    }
}
```

In a real implementation, `q_c` is `[n_h, d_c]` after absorbing `W_UK`, and `v_latent_out` is `[n_h, d_c]` projected via `W_UV` and `W_O` afterwards. DeepSeek's actual MLA is integrated with RoPE interleaving/per-head layouts; the algebra above captures the essential idea.

### Why not just GQA?

GQA reduces KV heads but doesn't compress the per-head vector dimension or latent content; MLA can reach comparable or better quality at much smaller cache. Its costs: extra projection FLOPs, more complex kernels (absorption, RoPE splitting), and non-standard tensor layouts. DeepSeek open-sourced **FlashMLA** for efficient decoding on Hopper GPUs.

---

## 3. DeepSeekMoE: Fine-Grained Experts + Shared Experts + Bias Balancing

### Architecture

A standard MoE layer with `N` experts of intermediate size `d_ff` routes each token to top-`K` experts. DeepSeekMoE changes two things:

1. **Fine-grained expert segmentation:** split the FFN intermediate dimension into `m` smaller experts (`d_ff/m` each) and activate `mK` of them. More experts × smaller size gives more combinations and more specialized routing at the same active parameter budget.
2. **Shared expert isolation:** `K_s` shared experts are always active for every token, capturing common/general knowledge, while routed experts specialize; this reduces redundancy among routed experts.

DeepSeek-V3 (671B total / 37B active) uses 1 shared expert + 256 routed experts with top-8 routing per token (plus the shared expert), making MoE FFNs dominate the active parameter budget. Early layers are dense; the majority are MoE.

Formally, for token `t` with hidden `u_t`:

- affinities: `s_{i,t} = σ(u_tᵀ e_i)` (V3 uses sigmoid gating; V2 used softmax over experts)
- select top-K routed experts by `s_{i,t} + b_i` (where `b_i` is the balancing bias)
- gate value uses the **unbiased** affinity: `g_{i,t} = s_{i,t}` (or normalized among selected)
- output: `h_t = u_t + Σ_{i∈TopK} g_{i,t} FFN_i(u_t) + Σ_{j=1}^{K_s} FFN_j^{shared}(u_t)` (residual connection around the block in the full layer).

### Auxiliary-Loss-Free Load Balancing

Traditional MoE adds an auxiliary loss (`α · N · Σ_i f_i P_i`) to push router probabilities toward uniform expert load. That works but introduces a gradient conflict: balancing pressure can distort the language-modeling objective and large `α` hurts quality.

DeepSeek-V3 instead adds a **per-expert bias `b_i`** used only for top-K selection, not for the gate weight. After each training step (or batch), it nudges biases based on observed load:

```text
for each expert i:
    if load_i > average_load * (1 + tol):  b_i -= γ
    elif load_i < average_load * (1 - tol): b_i += γ
    else: unchanged

routing score for selection = s_{i,t} + b_i   (gate weight = s_{i,t})
```

with a small `γ` (0.001 in the V3 report). This feedback controller steers tokens away from overloaded experts without adding a loss term to gradients. A very small **sequence-wise balance loss** is still added as a safety net to prevent extreme imbalance within a single sequence. They also use **node-limited routing** (each token's experts restricted to at most `M` nodes) to bound all-to-all communication cost, and no token dropping (unlike Switch Transformer's capacity factor).

### Communication and Kernels

- **Expert parallelism (EP):** experts are sharded across GPUs; routed tokens are exchanged via all-to-all. DeepSeek open-sourced **DeepEP** (high-throughput all-to-all kernels for NVLink/RDMA, normal and low-latency modes) and **DeepGEMM** (FP8 GEMM with fine-grained scaling, JIT-compiled, grouped GEMM for MoE).
- **EPLB (Expert Parallelism Load Balancer):** replicates heavy experts and packs experts across GPUs using observed load statistics.
- **DualPipe:** pipeline schedule that overlaps forward/backward compute with all-to-all dispatch/combine communication across EP and PP, reducing pipeline bubbles. It uses bidirectional pipeline scheduling (chunks from both ends) and keeps two directions overlapped.

```rust
// Bias-based top-k routing (forward, no gradient through the bias update)
fn top_k_experts(affinity: &[f32], bias: &[f32], k: usize) -> Vec<(usize, f32)> {
    let mut order: Vec<usize> = (0..affinity.len()).collect();
    order.sort_by(|&a, &b| (affinity[b] + bias[b]).partial_cmp(&(affinity[a] + bias[a])).unwrap());
    order.into_iter().take(k).map(|i| (i, affinity[i])).collect()
}

fn update_balance_bias(bias: &mut [f32], loads: &[u32], gamma: f32, tol: f64) {
    let total: u64 = loads.iter().map(|&x| x as u64).sum();
    let avg = total as f64 / loads.len() as f64;
    for (b, &load) in bias.iter_mut().zip(loads) {
        let ratio = load as f64 / avg.max(1.0);
        if ratio > 1.0 + tol { *b -= gamma; }
        else if ratio < 1.0 - tol { *b += gamma; }
    }
}
```

---

## 4. FP8 Mixed-Precision Training

Training frontier models in FP8 halves memory traffic and doubles tensor-core throughput vs BF16 on Hopper (H100/H800), but naive FP8 overflows/underflows because the dynamic range is tiny (E4M3: 4 exponent bits, 3 mantissa bits; E5M2: 5 exponent, 2 mantissa).

DeepSeek-V3's recipe (report §3.3):

- **Fine-grained quantization:** weights quantized in blocks of `128×128` (per-block scale); activations quantized per `1×128` tile (per-token, per-128-channel scale). Each block/tile shares one fp32 (or power-of-two in V3.1 UE8M0) scale, so outliers stay local and precision loss stays small.
- **High-precision accumulation:** inside the FP8 GEMM, partial sums are accumulated in FP32 (tensor core FP8 MMA accumulates in higher precision or promoted periodically to CUDA core FP32 every 128 elements / K-block). This avoids FP8 accumulation error blow-up.
- **Mixed formats:** E4M3 for forward/backward weights and activations where precision matters; E5M2 for gradients where dynamic range matters more.
- **Scaling factors and re-quantization:** activations are scaled just-in-time per tile; optimizer states and master weights remain in FP32/BF16. The report notes small accuracy loss (<0.25% relative on some metrics) vs BF16, verified at scale.
- **Exponent bias trick for power-of-two scales:** using scales that are powers of two (UE8M0) lets multiplication/division be exponent shifts and improves hardware compatibility (V3.1).

Engineering requirements: custom kernels that fuse dequant/quant with GEMM, per-tile scale metadata, and carefully tested numerical behavior. In Rust, Candle's CUDA kernels and cubecl's FP8 support are starting points; correctness is checked against BF16/FP32 references on random tiles, outlier-heavy rows, and full training steps.

---

## 5. Multi-Token Prediction (MTP) and Speculative Decoding

Instead of training only to predict the next token, DeepSeek-V3 adds `D` sequential MTP modules (V3 uses `D=1`, so one extra token) that predict tokens 2, 3, … ahead, sharing the main model's embedding and output head.

- At position `t`, main model produces hidden `h_t` and next-token logits for `t+1`.
- MTP module `k` takes `h_t`, concatenates with the embedding of token `t+k` (teacher forcing during training), applies a transformer block, and predicts token `t+k+1`.
- Loss: `L = L_main + λ/D Σ_k L_k` with `λ` around 0.3 in V3. MTP densifies training signal and encourages the model to plan ahead.
- **At inference**, the MTP head acts as a cheap draft model for speculative decoding: propose next token(s), verify with the main model in one forward pass, accept according to target/draft probability ratio (rejection sampling), and keep the target distribution exact. Reported speedup ~1.8× tokens/s in V3's report for their MTP setup. MTP also enables faster "prefill" style inference for long generations.

Unlike independent draft models, MTP heads share representations with the target model, reducing draft cost; but acceptance depends on draft quality and task.

---

## 6. GRPO and the R1 Reasoning Recipe

### GRPO objective

Group Relative Policy Optimization removes the value network used by PPO. For each question `q`, sample a group of `G` answers `{o_1, …, o_G}` from the current policy `π_θ` (old policy `π_θold`), score each with reward `r_i` (rule-based verifier, reward model, etc.), and compute the **group-normalized advantage**:

`Â_i = (r_i - mean(r_1..r_G)) / (std(r_1..r_G) + ε)`

The objective (per token `t`, with clipping and KL to reference `π_ref`):

`J_GRPO(θ) = E[ (1/G) Σ_i (1/|o_i|) Σ_t min( ρ_{i,t} Â_i, clip(ρ_{i,t}, 1-ε, 1+ε) Â_i ) - β · D_KL(π_θ || π_ref) ]`

where `ρ_{i,t} = π_θ(o_{i,t} | q, o_{i,<t}) / π_θold(o_{i,t} | q, o_{i,<t})` and the KL is often implemented as an unbiased per-token estimator `π_ref/π_θ - log(π_ref/π_θ) - 1` or a k3 estimator rather than full KL. The group baseline replaces the critic: relative performance within the group determines whether an answer is reinforced or suppressed. Variants use different normalization (e.g., std of rewards, mean-only), KL coefficient schedules, token-level vs sequence-level loss normalization, and clipping of the ratio.

```rust
// Conceptual GRPO advantage + clipped surrogate for one group of sampled answers
fn grpo_group(rewards: &[f32], old_logp: &[Vec<f32>], new_logp: &[Vec<f32>], eps: f32) -> f32 {
    let n = rewards.len() as f32;
    let mean = rewards.iter().sum::<f32>() / n;
    let var = rewards.iter().map(|r| (r - mean).powi(2)).sum::<f32>() / n;
    let std = (var + 1e-8).sqrt();
    let adv: Vec<f32> = rewards.iter().map(|r| (r - mean) / std).collect();

    let mut loss = 0.0;
    for (i, o) in old_logp.iter().enumerate() {
        let mut seq = 0.0;
        for (old, new) in o.iter().zip(&new_logp[i]) {
            let ratio = (new - old).exp();
            let unclipped = ratio * adv[i];
            let clipped = ratio.clamp(1.0 - eps, 1.0 + eps) * adv[i];
            seq += unclipped.min(clipped);
        }
        loss += seq / o.len().max(1) as f32;
    }
    -loss / n // minimize negative surrogate
}
```

### R1-Zero: pure RL from a base model

DeepSeek-R1-Zero started from DeepSeek-V3-Base and applied GRPO with **no supervised fine-tuning**, using rule-based rewards:

- **Accuracy reward:** verifiable correctness (math answer match, code unit tests, format-checked answer) — avoids a learned reward model that can be gamed.
- **Format reward:** encourages answers to place reasoning inside `...` tags (or an equivalent structured format) before the final answer.

Emergent behaviors reported: long chain-of-thought, self-verification/reflection, and the "aha moment" where the model rechecks earlier steps. Problems: poor readability, mixed languages, and occasional incoherent reasoning. This demonstrated that reasoning can emerge from RL with verifiable rewards alone.

### R1 multi-stage pipeline (practical recipe)

1. **Cold-start SFT:** fine-tune V3-Base on a few thousand high-quality long-CoT examples to stabilize format and readability.
2. **Reasoning RL:** large-scale GRPO with rule-based accuracy + format rewards, plus language-consistency reward; train for long-CoT reasoning.
3. **Rejection sampling + SFT data:** sample many answers from the RL checkpoint, filter by correctness/quality, combine with non-reasoning SFT data (writing, QA, self-cognition) and continue SFT (this produces the R1 checkpoint used for distillation).
4. **Full RL for final R1:** combine reasoning RL with general-task RL using preference reward models for helpfulness/harmlessness and rules for verifiable tasks.
5. **Distillation:** fine-tune smaller dense models (e.g., Qwen/Llama family) on ~800K samples generated by R1, transferring reasoning patterns without RL on the student; distilled small models became very strong for their size.

Practical notes from the R1 report: exclude neural reward models from reasoning RL to prevent reward hacking; use rule-based rewards where verifiable; manage answer length limits (truncation penalties); template consistency matters; and pure RL on small models can be unstable (cold start + distillation help).

### Why this matters for Rust ML

Implementing a mini GRPO trainer (toy math/format task with a small model) on top of Candle/Burn teaches RLHF mechanics without a cluster: sampling groups, computing log-probs, verifiable rewards, KL estimates, and policy updates. The ML Labs include a CPU-side exercise for advantages/objective and a Candle/Burn project for a small policy.

---

## 7. DeepSeek Sparse Attention (V3.2-Exp) and Long Context

Standard attention is O(L²) in sequence length. DeepSeek-V3.2-Exp introduces **DeepSeek Sparse Attention (DSA)** to reduce cost for long contexts with two components:

1. **Lightning indexer:** a lightweight module computes an index score `I_{t,s}` between query token `t` and each preceding key token `s` (using a small number of heads and FP8-friendly computation). It is cheap because its head dimension/heads are small and it runs quickly.
2. **Fine-grained token selection:** for query `t`, select the top-`k` key/value tokens by index score (plus always-kept local tokens), and run the main attention only over those selected tokens. Complexity becomes `O(L·k)` for selection + sparse attention instead of `O(L²)`, with `k` a few hundred/thousand tokens.

Training uses a warm-up/continued training stage to adapt the model to sparse attention, aiming for quality close to dense attention at much lower long-context cost. The release cut API prices substantially, reflecting the compute savings. Related ideas: NSA (native sparse attention), MoBA, Quest, and learned top-k retrieval attention. The systems challenge is gathering selected K/V blocks efficiently on GPU (FlashMLA-style kernels, block-sparse layouts) and balancing indexer overhead with attention savings.

---

## 8. Other DeepSeek Engineering & Research Threads

- **3FS (Fire-Flyer File System):** distributed filesystem for AI training/data pipelines, optimized for sequential reads and high aggregate bandwidth; **smallpond** for data processing on top of DuckDB/Ray.
- **FlashMLA:** optimized MLA decode kernels for Hopper (variable-length sequences, paged KV cache).
- **DeepGEMM:** FP8 GEMM library with fine-grained scales, JIT, grouped GEMM for MoE.
- **DeepEP / EPLB / DualPipe:** communication, expert load balancing, and pipeline scheduling for MoE training/inference.
- **DeepSeek-VL2 / Janus:** multimodal understanding and generation; Janus decouples visual understanding and generation encoders within one unified transformer; VL2 uses MoE + dynamic tiling for high-resolution images.
- **DeepSeekMath / Prover:** GRPO originated in math RL; Prover applies RL/verifier-guided search to Lean theorem proving.
- **DeepSeek-OCR:** encodes document pages as images and compresses visual tokens (~10× context compression in their demonstration), exploring optical tokenization as an alternative to text tokenizers.
- **Inference deployment:** large-scale expert parallelism (prefill and decode with separate EP configurations), redundant experts for hot-load balancing, and disaggregated prefill/decode pools to handle compute-bound prefill and memory-bound decode efficiently.

---

## 9. Implementing the Ideas in Rust (Mapped to ML Labs)

| Concept | Lab / Exercise | What you build |
| :--- | :--- | :--- |
| MLA cache math + absorption | `ml-labs` module `mla` | Correct MLA forward vs naive MHA reference, KV-cache size calculator, matrix absorption test |
| Fine-grained MoE + bias balancing | `ml-labs` module `moe` | Router with top-k, shared experts, auxiliary-loss-free bias updates, load-imbalance metrics |
| GRPO objective | `ml-labs` module `grpo` | Group advantage normalization, clipped surrogate, KL estimator, toy bandit training |
| Speculative decoding / MTP | `ml-labs` module `specdecode` | Rejection-sampling acceptance with exact distribution check on toy distributions |
| Sparse attention indexer | `ml-labs` module `sparse` | Top-k block selection, complexity measurement, approximate attention error |
| KV cache + paged memory | Candle/Burn GPT lab | Prefill/decode loop, paged cache simulation, tokens/s benchmark |
| Full mini DeepSeek-style block | Candle/Burn lab | RMSNorm + RoPE + GQA/MLA + SwiGLU MoE transformer trained on tiny corpus |

---

## 10. Exercises

1. Compute KV-cache bytes/token/layer for MHA, GQA, MQA, and MLA given `(layers=61, hidden=7168, heads=128, d_h=128, d_c=512, d_h^R=64, H_kv=8)` and compare ratios. Explain the 93% claim.
2. Implement MLA forward (naive reconstruction) and absorbed inference; verify outputs match within `1e-5`. Measure cache memory and decode time for 4K tokens.
3. Implement fine-grained MoE routing with top-8 of 256 experts and 1 shared expert on random hidden states. Add a synthetic bias where experts 0–15 are favored; apply bias updates for 100 steps and show load approaches balance. Plot/print load entropy.
4. Derive the auxiliary loss gradient conflict: write a tiny optimization where the LM loss wants a specific expert but the aux loss fights it; compare convergence with aux loss vs bias balancing.
5. Implement per-tile FP8 E4M3 quantization simulation (quantize/dequantize with scale, clamp), measure reconstruction error vs per-tensor scaling on outlier-heavy matrices, and simulate GEMM with FP32 accumulation.
6. Implement MTP loss for a 2-layer toy transformer: predict next token and next-next token with shared embeddings; compare held-out loss vs single-token objective.
7. Implement speculative decoding from a dummy draft/target probability model; verify the accepted token distribution matches the target distribution over 100K samples (chi-square/KS), and measure acceptance rate vs speedup.
8. Implement GRPO on a toy task (e.g., generate a string satisfying a regex/arithmetic check) using a small character model; plot reward and KL over training.
9. Read the R1 paper and list which rewards are rule-based vs learned, which rewards are excluded from reasoning RL, and why. Design a verifiable reward for a coding task you can run in Rust.
10. Implement a sparse attention selector: compute indexer scores for each query over past keys, select top-k, compute attention over selected keys, and measure error vs full attention and speedup at L=8K/32K.
11. Recreate a minimal DualPipe intuition: schedule forward/backward chunks for 4 pipeline stages and show how overlapping with all-to-all reduces bubble fraction versus naive 1F1B.
12. Quantify inference bottlenecks: for a dense 37B-active MoE model at batch 1, estimate weight bandwidth vs KV cache bandwidth for 4K context; compute maximum tokens/s from HBM bandwidth and compare to reported throughput.

---

## 11. Reading List

- DeepSeek-V2: A Strong, Economical, and Efficient Mixture-of-Experts Language Model (2024) — MLA, DeepSeekMoE.
- DeepSeekMoE: Towards Ultimate Expert Specialization (2024) — fine-grained segmentation, shared experts.
- DeepSeek-V3 Technical Report (2024) — FP8, MTP, DualPipe, auxiliary-loss-free balancing, system design.
- DeepSeek-R1: Incentivizing Reasoning Capability in LLMs via Reinforcement Learning (2025) — R1-Zero, pipeline, distillation.
- DeepSeekMath (2024) — GRPO.
- DeepSeek-V3.2-Exp release notes (2025) — DeepSeek Sparse Attention.
- FlashMLA, DeepEP, DeepGEMM, DualPipe, EPLB, 3FS open-source repositories.
- Open-source implementations and replications: Hugging Face Transformers `DeepseekV2`/`DeepseekV3`/`DeepseekV32` modeling code, Candle/Burn ports, `llama.cpp` DeepSeek support, and community MLA kernels.
