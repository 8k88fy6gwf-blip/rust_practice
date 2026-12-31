# DeepSeek Innovations — Active Recall Q&A Bank

MLA, DeepSeekMoE, auxiliary-loss-free balancing, FP8 training, MTP, DualPipe, GRPO/R1, DSA, and the open-source systems stack. Use with primer 19.

<details><summary>List the five headline DeepSeek efficiency innovations and the bottleneck each targets.</summary>
(1) MLA — KV-cache size and decode memory bandwidth (architecture). (2) DeepSeekMoE + fine-grained/shared experts — scaling total capacity without proportionally increasing compute. (3) Auxiliary-loss-free load balancing — MoE routing balance without gradient conflict. (4) FP8 mixed-precision training with fine-grained scaling — compute and memory bandwidth. (5) MTP — denser training signal and free speculative decoding draft for inference. Supporting systems: DualPipe (overlap compute/all-to-all, reduce pipeline bubbles), DeepEP (all-to-all), DeepGEMM (FP8/grouped GEMM), FlashMLA (MLA decode kernels), EPLB (expert load balancing).
</details>

<details><summary>What exactly is cached per token per layer in MLA, and what is the KV-cache reduction formula?</summary>
Only the compressed KV latent `c_t^{KV} = W^{DKV} h_t` (dimension `d_c`, e.g., 512) and the decoupled RoPE key `k_t^R = RoPE(W^{KR} h_t)` (dimension `d_h^R`, e.g., 64). Full per-head content K and V are reconstructed on the fly (or absorbed into projections). Compared with MHA's `2·n_h·d_h` (e.g., 2·128·128 = 32768 elements per token per layer), MLA caches `d_c + d_h^R` (576), a ~1.76% ratio, i.e., >93% reduction with typical V2 configs.
</details>

<details><summary>How does matrix absorption work in MLA inference, and why does the RoPE key stay explicit?</summary>
Attention is linear in K and V, so `q^C (W^{UK} c^{KV})ᵀ = (q^C W^{UK}) c^{KVᵀ}`: absorb `W^{UK}` into the query projection once per query, then dot with the cached latent. Similarly, attend over latent values `c^{KV}` and apply `W^{UV}` to the output once. The RoPE key `k^R` cannot be absorbed across positions because the rotation depends on the token position `j` (it would not commute with a fixed projection), so it is cached explicitly and shared across heads to stay small.
</details>

<details><summary>What is the difference between DeepSeek-V2's MLA and GQA, and why would one choose MLA?</summary>
GQA reduces KV heads by sharing one K/V head across groups of query heads, reducing cache linearly by `n_groups/n_heads` (e.g., 8×) but keeping per-head vector dimension. MLA compresses the KV representation itself into a low-rank latent (`d_c + d_h^R` vs `2·n_h·d_h`), achieving much larger (e.g., >10×) cache reduction, at the cost of extra projection FLOPs, more complex kernels (absorption, RoPE splitting, layout handling), and reliance on specialized kernels (FlashMLA). MLA lets DeepSeek serve long contexts/batches with much less memory and claim much higher max throughput than a comparable dense/GQA model.
</details>

<details><summary>What is DeepSeekMoE's "fine-grained expert segmentation", and how does it differ from standard MoE?</summary>
Standard MoE has few large experts and activates top-k of them (e.g., 2 of 8). DeepSeekMoE splits each expert's FFN intermediate dimension into `m` smaller experts and activates `m·k` of them per token, so the same active parameter budget is spread over many more, smaller experts. This drastically increases the number of expert combinations (specialization) and allows finer-grained routing while keeping FLOPs per token controlled; DeepSeek-V3 uses 256 routed experts with top-8 routing plus 1 shared expert.
</details>

<details><summary>Why does DeepSeekMoE add shared experts, and what is the routing formula?</summary>
Shared experts are always active for every token and capture common/general knowledge that would otherwise be redundantly learned by many routed experts, letting routed experts specialize; this reduces redundancy and improves parameter efficiency. For token `u_t`: affinity `s_{i,t} = σ(u_tᵀ e_i)` (V3 uses sigmoid; V2 used softmax), select top-K routed experts by `s_{i,t} + b_i` (bias `b_i` only for selection), gate weight is the unbiased affinity (normalized among selected), output is the sum of weighted routed experts plus all shared expert outputs, added to the residual stream.
</details>

<details><summary>Describe auxiliary-loss-free load balancing and why it avoids a gradient conflict.</summary>
V3 adds a per-expert bias `b_i` to the routing score used only for top-k selection, not to the gate weight multiplied into expert outputs. After each training step (or batch), it compares each expert's token load to the average: if overloaded (`load > avg*(1+tol)`) decrease `b_i` by `γ`; if underloaded increase it; otherwise leave unchanged (V3 uses `γ = 0.001`). Because `b_i` is not part of the differentiable loss, there are no balancing gradients fighting the LM loss (unlike an auxiliary balance loss `α·N·Σ f_i P_i`), which can distort the model objective; a small sequence-wise balance loss remains as a safety net.
</details>

<details><summary>Why does traditional MoE require an auxiliary load-balancing loss, and what happens if you omit it?</summary>
Routers are trained only by the language-modeling loss, so they tend to reinforce a few experts that happen to be slightly better early, causing rich-get-richer collapse: most tokens go to few experts, others never train, and expert-parallel hardware bottlenecks on overloaded devices. The auxiliary loss penalizes correlations between routing probabilities and actual expert fraction, pushing load toward uniform — but the balancing gradient can conflict with LM quality when strong.
</details>

<details><summary>What is node-limited routing in DeepSeek-V3, and why is it used?</summary>
Each token's selected experts are restricted to at most `M` nodes (e.g., M=4 for V3) — the top-K experts must reside on at most M nodes, or experts on extra nodes are dropped/replaced. This bounds the number of nodes a token's hidden state must be sent to during expert-parallel all-to-all, reducing communication cost and latency; combined with fine-grained experts (many small experts per node) it keeps most expert capacity local.
</details>

<details><summary>Explain DeepSeek-V3's FP8 training scheme: formats, quantization granularity, and accumulation.</summary>
Weights and activations use FP8 E4M3 (more mantissa), gradients use E5M2 (more range). Weights are quantized in 128×128 blocks with per-block scales; activations per 1×128 tile (per token, per 128 channels) with just-in-time scaling, keeping outliers local. GEMMs accumulate in FP32 (partial sums promoted to CUDA cores every ~128 K-elements) to avoid FP8 accumulation error, and master weights/optimizer states stay FP32/BF16. Scales are power-of-two-friendly (later UE8M0) for exponent-shift dequant. Cost: highly customized kernels and careful correctness testing.
</details>

<details><summary>What is Multi-Token Prediction in V3, what is the loss, and how is it used at inference?</summary>
DeepSeek-V3 adds one sequential MTP module (depth 1; the paper discusses D modules generally). At position `t`, the module concatenates the main model's hidden state `h_t` with the embedding of the future token `t+1` (teacher forcing), runs a transformer block, and predicts token `t+2` (plus its own hidden state for further steps in general D). Loss is `L_main + (λ/D) Σ L_k` with `λ ≈ 0.3`. Benefit: denser training signal, encouraging representations that plan ahead. At inference, the MTP head acts as a draft model for speculative decoding (propose token, verify with target; rejection sampling preserves exact target distribution), yielding ~1.8× tokens/s reported.
</details>

<details><summary>What is DualPipe, and why is it needed for large-scale MoE training?</summary>
With expert parallelism, each MoE layer requires all-to-all token dispatch before expert compute and all-to-all combine after; with pipeline parallelism across nodes, these communication phases can leave both compute units and network links idle. DualPipe is a bidirectional pipeline schedule (micro-batches processed from both ends of the pipeline simultaneously) that overlaps forward and backward computation with dispatch/combine all-to-all, reducing pipeline bubbles and peak activation memory compared to naive 1F1B; it is paired with DeepEP's low-latency/high-throughput kernels.
</details>

<details><summary>What are DeepEP, DeepGEMM, FlashMLA, EPLB, 3FS, and smallpond?</summary>
DeepEP: high-throughput expert-parallel all-to-all kernels (normal for training/prefill, low-latency for decode), NVLink + RDMA, supports FP8 dispatch with per-token scales. DeepGEMM: JIT-compiled FP8 GEMM (fine-grained scales, grouped GEMM for MoE) on Hopper. FlashMLA: optimized MLA decode kernels (variable-length sequences, paged KV cache). EPLB: expert-parallel load balancer that replicates/packs heavy experts across GPUs using load statistics. 3FS: distributed file system optimized for AI training data throughput/latency. smallpond: lightweight data processing framework built on DuckDB/Ray.
</details>

<details><summary>Describe GRPO mathematically from sampling to update.</summary>
For prompt `q`: sample `G` outputs `{o_i}` from old policy `π_old`; score each with reward `r_i` (rule-based/verifier); compute group-normalized advantages `Â_i = (r_i - mean(r))/ (std(r)+ε)`. Per token objective: `min(ρ_{i,t} Â_i, clip(ρ_{i,t}, 1-ε, 1+ε) Â_i)` where `ρ = π_θ(o_{i,t})/π_old(o_{i,t})`, averaged over tokens/group; subtract KL penalty `β·D_KL(π_θ || π_ref)` estimated per token (e.g., `π_ref/π_θ - log(π_ref/π_θ) - 1` or k3). Max the objective (min negative). No value/critic network: group mean replaces the baseline.
</details>

<details><summary>Why is GRPO especially suitable for reasoning tasks with verifiable outcomes?</summary>
Reasoning tasks (math, code, logic, format-constrained answers) often have exact, rule-based verifiers, so you can score many sampled answers cheaply and reliably without a learned reward model (which can be gamed). With no critic, the algorithm is simpler and uses less memory than PPO (only policy + reference, or even KL-free variants), while group sampling naturally encourages diversity and relative comparison within each prompt. It can produce long chain-of-thought, self-verification, and reflection from a base model (R1-Zero).
</details>

<details><summary>What were R1-Zero's rewards, and what problems led to the multi-stage R1 pipeline?</summary>
R1-Zero used only rule-based rewards: an accuracy reward (correct final answer / passing tests) and a format reward (reasoning in a structured format before the final answer), with no supervised fine-tuning. It discovered long CoT and self-checking (“aha moment”) but produced poorly readable, mixed-language, occasionally incoherent outputs; pure RL on smaller models can be unstable. R1 therefore used: cold-start SFT on a few thousand long-CoT samples -> reasoning RL (accuracy+format+language consistency) -> rejection sampling + SFT data mix -> full RL combining reasoning and general helpfulness/harmless rewards -> distillation into smaller dense models.
</details>

<details><summary>Why did DeepSeek exclude neural reward models from R1's reasoning RL, and what replaces them?</summary>
Neural reward models can be reward-hacked by policies (producing confident-looking but wrong reasoning, exploiting biases) and introduce noise/instability at RL scale. For reasoning, verifiable rule-based rewards (math exact match, code unit tests, answer-format checks, language consistency) are robust and cheap. Learned preference reward models were used in the final general-purpose RL stage for helpfulness/harmlessness, where correctness isn't verifiable by rules; distillation requires no RL in the student.
</details>

<details><summary>What is rejection sampling in the R1 pipeline, and how is it different from rejection sampling in speculative decoding?</summary>
In R1 SFT data generation, rejection sampling means sampling many outputs from the RL checkpoint and keeping those that pass verification/quality filters to form SFT training data (~600K reasoning samples), filtering out wrong or malformed answers. In speculative decoding, rejection sampling is a probabilistic acceptance step that preserves the target distribution exactly (accept draft token with prob min(1, p_target/p_draft), else sample from residual). Same name, different purposes: data filtering vs exact distribution correction.
</details>

<details><summary>What is DeepSeek-R1 distillation, and why can distillation beat training a small model with RL directly?</summary>
Distill larger R1's outputs (~800K reasoning samples) into smaller dense models (Qwen/Llama family) via supervised fine-tuning on the generated reasoning traces. This transfers long-horizon reasoning patterns and formatting that small models struggle to discover via RL alone, and is far cheaper than RL on each small model; the resulting distilled models often outperform small models trained with pure RL in the R1 report. Limitation: bounded by teacher quality and student capacity; reward hacking/format overfitting possible.
</details>

<details><summary>What is DeepSeek Sparse Attention (V3.2-Exp), and how does it reduce long-context cost?</summary>
Two-stage sparse attention: a lightweight "lightning indexer" computes fast relevance scores `I_{t,s}` between each query `t` and past keys `s` (few heads, small dimension, FP8-compatible); then for each query, only the top-k keys (plus a small set of local/recent tokens) are selected for full attention. Complexity becomes O(L·k) for selection+attention instead of O(L²) dense attention, enabling much cheaper long-context training/inference (often 50%+ cost reduction in API pricing). Requires block-sparse kernels and indexer overhead optimization to realize gains.
</details>

<details><summary>How do MLA and DSA differ in what they optimize?</summary>
MLA optimizes attention memory/storage and decode bandwidth: it shrinks the per-token KV cache via low-rank compression (plus RoPE key) and uses absorption; attention itself is still dense over all past tokens (O(L²) compute, O(L) cache read per step). DSA optimizes attention compute and memory access at long context: it sparsifies which past tokens each query attends to (top-k via indexer), reducing quadratic work, while still using a compact MLA-style cache. They are complementary and both appear in DeepSeek-V3.2-Exp.
</details>

<details><summary>What is DeepSeek-OCR's "optical context compression," and what is the broader idea?</summary>
Rather than tokenizing long documents purely as text tokens, DeepSeek-OCR renders document pages as images and encodes them with a vision encoder into a compressed sequence of visual tokens (using an optical/vision tokenizer with high compression ratios, ~10× in their demonstration), then uses a language model (MoE) to decode/understand them. The broader idea is exploring alternative tokenization/modalities (2D visual tokens) as a way to shorten context and compress information, especially for visually structured documents.
</details>

<details><summary>What is the DeepSeek-V3 training cost claim, and how should it be interpreted?</summary>
The V3 report states 2.788M H800 GPU-hours for the final formal training run (inclusive of pretraining/context extension/post-training stages under their accounting), which at an assumed H800 rental price corresponds to roughly $5.6M; it excludes prior research/architecture ablation costs, cluster acquisition, and data costs. It illustrates the efficiency gains from architecture (MoE/MLA), FP8 training, and system co-design (DualPipe/DeepEP/DeepGEMM) rather than being a full cost of ownership.
</details>

<details><summary>Why did DeepSeek open-source their infrastructure (FlashMLA, DeepGEMM, DeepEP, etc.)?</summary>
Sharing the low-level systems stack lets the community reproduce and build on their efficiency techniques, validates their engineering under external scrutiny, and raises the baseline for efficient open-source model training/serving. For an open-weight lab, infrastructure release complements open model weights: users can actually run and fine-tune large MoE models efficiently rather than only use them through an API. It also seeds ecosystem tooling (llama.cpp, Candle, SGLang, vLLM integrations).
</details>

<details><summary>What is DeepSeek-VL2 and Janus's main architectural idea in multimodal?</summary>
DeepSeek-VL2 is a MoE vision-language model using a dynamic tiling strategy for high-resolution images and a shared MoE language model with MLA; Janus decouples visual understanding (a sigmoid attention vision encoder, SigLIP-style) and visual generation (a VQ tokenizer/decoder) by using separate encoding pathways within one unified transformer, resolving the conflict between understanding features and generation tokens. Janus-Pro scales data/model and improves both.
</details>

<details><summary>If you wanted to reproduce a minimal DeepSeek-style block in Rust, what components would you implement and in what order?</summary>
1) RMSNorm; 2) RoPE; 3) standard multi-head attention + causal mask (baseline); 4) GQA (baseline cache savings); 5) MLA: low-rank KV compression + decoupled RoPE key + absorption in decode, verify vs naive reconstruction; 6) SwiGLU MLP; 7) MoE FFN: many fine-grained routed experts (top-k, sigmoid gate) + shared expert(s), bias-based balancing update; 8) FP8 quantization simulation (per-block/tile scales, FP32 accumulation) and quantized GEMV; 9) MTP head and speculative decoding loop; 10) GRPO trainer on a toy verifiable task. Test each component against a reference and measure cache size, FLOPs, and token throughput.
</details>

<details><summary>What is DeepSeek-Prover / DeepSeekMath's link to GRPO?</summary>
GRPO was introduced in DeepSeekMath (2024) for math reasoning, showing RL with group-relative advantages could improve a 7B model's math performance without a critic. DeepSeek-Prover applies similar RL/verifier-guided training to Lean 4 theorem proving (with informal-to-formal translation, self-correction, and reward from proof checking). Both exemplify the "verifiable reward + RL" research line that culminated in R1's reasoning models.
</details>
