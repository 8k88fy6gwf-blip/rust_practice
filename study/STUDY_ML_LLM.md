# Frontier ML & LLM Research — Active Recall Q&A Bank

Transformer internals, attention variants, KV cache, quantization, MoE, speculative decoding, RL for reasoning, and evaluation. Use with primers 18–20.

<details><summary>What is the shape and FLOP count of a dense matrix multiply, and why does it dominate transformer compute?</summary>
Multiplying `A[M,K]` by `B[K,N]` gives `C[M,N]` with `2*M*N*K` FLOPs (multiply+add) and reads `(M*K + K*N + M*N)` elements. Transformer blocks are mostly linear projections and MLP matmuls whose dimensions are large, so GEMMs account for the vast majority of training FLOPs; attention's `QKᵀ`/`PV` are also matmuls. Their arithmetic intensity scales with `M,N,K`, which is why GPU tiling and tensor cores target them.
</details>

<details><summary>What is the difference between LayerNorm and RMSNorm, and why do modern LLMs prefer RMSNorm?</summary>
LayerNorm normalizes each token's features to zero mean and unit variance then scales by `γ` and shifts by `β`: `γ*(x-μ)/sqrt(σ²+ε)+β`. RMSNorm drops mean subtraction and bias: `γ*x/sqrt(mean(x²)+ε)`. RMSNorm is cheaper (fewer reductions/params), empirically as stable or better in transformers, and avoids re-centering artifacts; it is standard in Llama, Mistral, and DeepSeek models.
</details>

<details><summary>What is the pre-norm transformer block, and why is pre-norm easier to train than post-norm?</summary>
Pre-norm applies normalization before each sublayer and adds the residual around it: `x = x + Attn(Norm(x)); x = x + FFN(Norm(x))`; final norm before the output head. Post-norm (original transformer) applies norm after the residual add. Pre-norm keeps the residual stream an unnormalized identity path, improving gradient flow in deep networks and reducing warmup sensitivity; post-norm can require careful init/warmup but sometimes slightly better final quality after tuning.
</details>

<details><summary>Why does attention scale dot products by 1/sqrt(d_k), and what is causal masking?</summary>
For random unit-variance q,k of dimension `d_k`, dot products have variance `d_k`; without scaling, softmax logits grow with `d_k`, saturating softmax and vanishing gradients. Dividing by `sqrt(d_k)` restores unit variance. Causal masking sets scores `j > i` to `-inf` before softmax so token `i` can only attend to earlier positions, enabling parallel training while matching autoregressive generation.
</details>

<details><summary>Compare MHA, MQA, and GQA on KV-cache size and quality.</summary>
MHA has one K/V head per query head: largest KV cache (`2 * layers * N * H * d_h * bytes`). MQA shares a single K/V head across all query heads: smallest cache, faster decode, some quality loss. GQA groups query heads into `G` groups each sharing a K/V head (`H_kv = G`), interpolating between them: cache reduced by `H/G`, quality close to MHA, widely used (Llama 3, Mistral, DeepSeek). MLA goes further by compressing KV into a low-rank latent.
</details>

<details><summary>What is RoPE, and why is it used for positional information in modern LLMs?</summary>
Rotary Position Embeddings rotate query/key vectors in 2D pairs by an angle `position * θ_i` where `θ_i` decreases across dimensions (`θ_i = base^(-2i/d)`). Because rotation is linear, `RoPE(q_m)ᵀ RoPE(k_n)` depends only on the relative position `(m-n)`, giving relative-position awareness, long-range decay, and compatibility with KV caching (rotate Q and K once at their positions). Variants scale frequencies (NTK-aware, YaRN, LongRoPE) to extend context length.
</details>

<details><summary>What is SwiGLU and why do modern LLMs replace ReLU/GELU MLPs with it?</summary>
SwiGLU uses a gated linear unit with SiLU: `FFN(x) = W_down( SiLU(W_gate x) ⊙ (W_up x) )`. The elementwise gating lets the network modulate information per feature and empirically improves quality per parameter; it uses three weight matrices instead of two, so the hidden dimension is often scaled by ~2/3 (e.g., 8/3·d) to keep parameter count comparable. Llama, DeepSeek, PaLM, and most modern LLMs use gated MLPs.
</details>

<details><summary>How big is the KV cache, and why is it often the bottleneck for long-context inference?</summary>
`bytes = 2 (K,V) * n_layers * N_tokens * n_kv_heads * d_head * bytes_per_elem`, multiplied by batch size. At long context and large batch, this can exceed model weights in memory (e.g., tens of GB). Decode reads the entire growing KV cache for every generated token, so it becomes memory-bandwidth bound; GQA/MLA reduce heads/latent size, KV quantization reduces bytes per element, paged allocation removes fragmentation, and FlashAttention reduces attention memory traffic.
</details>

<details><summary>What is the difference between prefill and decode phases in LLM inference?</summary>
Prefill processes the whole prompt in parallel: large matmuls over N tokens, compute-bound (high arithmetic intensity), builds the KV cache. Decode generates one token at a time: matrix-vector products over weights plus attention over the KV cache, memory-bandwidth-bound and latency-sensitive. Serving systems separately optimize both (chunked prefill, continuous batching, speculative decoding, disaggregated prefill/decode) and report TTFT (prefill) and inter-token latency/tokens-per-second (decode) separately.
</details>

<details><summary>What is FlashAttention, and why does it speed up training without changing attention math?</summary>
Attention normally writes `S = QKᵀ` and `P = softmax(S)` (N×N) to HBM, then reads them back for `PV` and again in backward. FlashAttention tiles Q, K, V in on-chip SRAM, computes softmax incrementally with online max/sum rescaling, and never writes N×N matrices to HBM; backward recomputes tiles instead of storing P. It reduces memory from O(N²) to O(N) and cuts HBM traffic substantially, giving 2–4×+ wall-clock speedups and enabling much longer contexts; the math is exact (differences only floating-point order).
</details>

<details><summary>What is PagedAttention and what problem does it solve in serving?</summary>
KV caches for variable-length requests normally require contiguous preallocated memory, wasting 60–80% to fragmentation/reservation as sequences grow unpredictably. PagedAttention stores KV cache in fixed-size physical blocks (e.g., 16 tokens) with a per-sequence page table mapping logical to physical blocks, similar to OS virtual memory. It nearly eliminates fragmentation, enables memory sharing (copy-on-write for shared prefixes/beams), and supports eviction/preemption, greatly increasing batch size and throughput (vLLM).
</details>

<details><summary>What is continuous batching, and why is it better than static batching?</summary>
Static batching waits for a fixed batch of requests and runs until all finish, so short requests idle while long ones continue. Continuous (iteration-level) batching schedules at each decode step: finished sequences leave and new ones join immediately, keeping the GPU batch full and improving throughput and latency under mixed workloads. Combined with paged KV cache and chunked prefill it forms the core of modern inference servers.
</details>

<details><summary>What is LoRA, and how does QLoRA reduce memory further?</summary>
LoRA freezes pretrained weights `W` and learns low-rank updates `ΔW = B A` (`r << min(d,k)`), so trainable parameters and optimizer states shrink dramatically; at inference `BA` can be merged into `W` with no latency cost. QLoRA additionally stores frozen base weights in 4-bit NF4 quantization with double quantization and paged optimizers, while training LoRA adapters in bf16, enabling fine-tuning of large models on a single consumer GPU.
</details>

<details><summary>Contrast RLHF with PPO against DPO and GRPO.</summary>
RLHF/PPO trains a reward model on preferences then optimizes the policy with PPO against reward minus KL to a reference, requiring a critic/value model and online sampling (memory heavy, unstable). DPO reparameterizes the KL-regularized objective into a direct classification loss on chosen/rejected pairs using policy and reference log-probs — no reward model, no sampling. GRPO (DeepSeekMath) drops the critic too: sample a group of answers per prompt, use group-normalized rewards as advantages with a PPO-clipped ratio and KL penalty; suited to verifiable/rule-based rewards and reasoning RL.
</details>

<details><summary>What is GRPO's advantage normalization, and what does the clipping term do?</summary>
For a group of `G` sampled answers with rewards `r_i`, advantage `Â_i = (r_i - mean(r)) / (std(r) + ε)`. The policy objective uses the importance ratio `ρ = π_θ/π_old`, takes `min(ρ·Â, clip(ρ, 1-ε, 1+ε)·Â)` per token, averages over tokens/group, and subtracts a KL term to the reference policy. Clipping prevents overly large policy updates when the new policy drifts from the sampling policy, as in PPO; the group baseline removes the need for a learned value function.
</details>

<details><summary>Why are rule-based verifiable rewards preferred for reasoning RL (R1-Zero), and what can go wrong?</summary>
Verifiable rewards (exact math answer match, code unit tests, format checks) are hard to game and provide consistent signal, unlike learned reward models that policies can hack with plausible-looking text. Problems: reward hacking through format/spurious cues (hence format constraints and exclusion of neural reward models in reasoning RL), low reward coverage if answers cannot be verified, length explosion, language mixing, and degenerate outputs (repetition/incoherent reasoning) — mitigated by cold-start SFT, length/format rewards, and filtering.
</details>

<details><summary>What is rejection sampling fine-tuning and how was it used in DeepSeek-R1?</summary>
After RL training, sample many outputs from the RL policy for each prompt, keep only correct/high-quality ones (verified by rules or reward models), and use them as supervised fine-tuning (SFT) data. R1 used this to generate ~600K reasoning samples from the RL checkpoint and combined them with non-reasoning data for SFT; this stabilizes format/readability and produces the R1 checkpoint that was then distilled into smaller models.
</details>

<details><summary>Explain DeepSeek's Multi-Token Prediction (MTP) and how it helps inference.</summary>
In addition to next-token prediction, auxiliary MTP modules take the main hidden state plus the embedding of future ground-truth tokens (teacher forcing) and predict tokens 2, 3, ... ahead; V3 uses one extra module and adds a weighted MTP loss (~0.3). Benefits: denser training signal (planning ahead), and at inference the MTP head acts as a cheap draft model for speculative decoding: propose tokens, verify in one target forward pass with rejection sampling that preserves the target distribution, giving ~1.8× tokens/s in V3's report.
</details>

<details><summary>What is speculative decoding, and how does rejection sampling preserve the target distribution?</summary>
A small/cheap draft model proposes `γ` tokens; the target model runs one forward pass to get probabilities for all of them. For each position, accept with probability `min(1, p_target/p_draft)`; on rejection, sample from the normalized residual `max(0, p_target - p_draft)`. This accepts/rejects so the final emitted token exactly follows `p_target` (not an approximation) while using fewer target forwards when acceptance is high (2–3× speedups). Tree attention/Medusa/EAGLE generalize to branching drafts.
</details>

<details><summary>What is the difference between post-training quantization and quantization-aware training?</summary>
PTQ converts an already trained model to lower precision (int8/int4/fp8) with calibration data to choose scales/zero-points (per-tensor, per-channel, per-group) and maybe error-compensating rounding (GPTQ) or outlier protection (AWQ); fast but can degrade quality. QAT simulates quantization during training (fake quant/dequant with straight-through estimators) so weights adapt to quantization, yielding better low-bit accuracy at the cost of full training. Most LLM releases use PTQ/quantized formats (GGUF, AWQ, GPTQ) plus FP8 for training from scratch.
</details>

<details><summary>What is a Mixture-of-Experts layer, and what is the difference between total and active parameters?</summary>
An MoE FFN replaces one MLP with `E` expert MLPs plus a router selecting top-`k` experts per token, combining their outputs weighted by gate scores. All `E` experts must be stored (total parameters), but each token only computes `k` of them (active parameters), so FLOPs per token scale with `k·expert_size` while capacity scales with `E`. E.g., DeepSeek-V3 has 671B total / 37B active per token.
</details>

<details><summary>What problems arise in MoE training (load imbalance, communication), and how are they addressed?</summary>
Without balancing, routers collapse onto few experts (other experts undertrained, workloads straggle). Fixes: auxiliary load-balancing loss (`α·E·Σ f_i P_i`), capacity factors with token dropping (Switch), or DeepSeek-V3's auxiliary-loss-free per-expert bias adjustments used only for selection; sequence-wise balance loss as safety net. Expert parallelism routes tokens across GPUs via all-to-all, which is communication-heavy; overlap it with compute (DeepEP, DualPipe), limit node routing, use grouped GEMM kernels (DeepGEMM), and replicate hot experts (EPLB).
</details>

<details><summary>What is FP8 training, and why does it need scaling?</summary>
FP8 formats (E4M3 for weights/activations, E5M2 for gradients) halve bandwidth and double tensor-core throughput vs BF16 on Hopper, but have very few mantissa bits and limited exponent range, so values overflow/underflow or lose precision. DeepSeek-V3 uses fine-grained scaling: weights in 128×128 blocks, activations per 1×128 tile, with FP32 accumulation (promote partial sums) and FP32 master weights/optimizer states. Tile scales keep outliers local; power-of-two scales (UE8M0) simplify hardware.
</details>

<details><summary>What is DeepSeek's Multi-head Latent Attention (MLA), and how does it cut KV cache by >90%?</summary>
MLA compresses each token's hidden state into a low-rank latent `c^{KV} = W^{DKV} h` (dim `d_c ≈ 512`) plus a small decoupled RoPE key `k^R` (`d_h^R ≈ 64`), caching only those instead of full per-head K and V. At inference, `W^{UK}` and `W^{UV}` can be absorbed into query and output projections, so attention operates directly on the cached latent. Cache per token per layer drops from `2·n_h·d_h` to `d_c + d_h^R` (~1.7% for typical configs), giving >93% savings and much higher throughput vs dense MHA.
</details>

<details><summary>What is DeepSeekMoE's fine-grained expert segmentation plus shared experts?</summary>
Instead of a few large experts, split each FFN's intermediate dimension into many smaller experts (`m` segments) and activate `m·k` of them per token; this gives far more expert combinations/specialization at the same active parameter count. Also add `K_s` shared experts always active for every token to capture common knowledge, so routed experts can specialize more instead of redundantly learning shared features.
</details>

<details><summary>What is auxiliary-loss-free load balancing in DeepSeek-V3?</summary>
Traditional MoE adds an auxiliary loss pushing router probabilities toward uniform expert load, which creates a gradient conflict with the language-modeling loss and can hurt quality if `α` is large. V3 instead adds a per-expert bias `b_i` to the routing score used only for top-k selection (gate weight remains unbiased affinity `s_i`), and after each step updates `b_i` up/down by a small `γ` if the expert's observed load is above/below average by a tolerance. This feedback controller balances load without gradient interference.
</details>

<details><summary>What is DeepSeek Sparse Attention (DSA) in V3.2-Exp?</summary>
DSA reduces long-context attention from O(L²) using two parts: (1) a lightweight lightning indexer (few heads, small head dim, FP8-friendly) computes a relevance score `I_{t,s}` between query `t` and past key `s`; (2) fine-grained token selection keeps only the top-`k` past tokens (plus local/recent tokens) for the main attention, making cost O(L·k). Training adapts a dense model to sparse selection via continued training with a warm-up; systems use block-sparse kernels (FlashMLA-style) to gather selected KV blocks efficiently.
</details>

<details><summary>What is DualPipe, and what bottleneck does it target?</summary>
In MoE training with expert parallelism, forward/backward compute must be overlapped with all-to-all token dispatch/combine communication across pipeline stages to avoid idle bubbles. DualPipe is a bidirectional pipeline schedule that processes micro-batches from both ends of the pipeline, overlapping forward and backward computation with all-to-all communication and reducing pipeline bubbles and activation memory compared to naive schedules (e.g., 1F1B).
</details>

<details><summary>What is DeepEP, and why was it open-sourced alongside DeepGEMM?</summary>
DeepEP is a high-throughput expert-parallel all-to-all communication library for MoE training and inference, with normal (throughput) and low-latency (decode) kernels supporting NVLink and RDMA, optimized for dispatching/combining routed tokens in FP8/int8. DeepGEMM provides JIT-compiled FP8 GEMM and grouped GEMM (for MoE) with fine-grained scaling. Together with FlashMLA, DualPipe, and EPLB they expose the systems stack behind DeepSeek's efficiency claims.
</details>

<details><summary>What is the Chinchilla compute-optimal scaling insight, and why do modern LLMs use far more tokens per parameter?</summary>
Chinchilla showed that for a fixed training compute budget, loss is minimized by scaling model parameters `N` and training tokens `D` roughly proportionally (about ~20 tokens per parameter for dense models at that time), i.e., both matter, not just model size. Modern LLMs intentionally train much longer (hundreds to thousands of tokens per parameter) because inference cost scales with model size/active parameters, so spending extra training compute on smaller models reduces serving cost dramatically (and small models can be distilled).
</details>

<details><summary>What is the difference between perplexity, accuracy on benchmarks, and preference Elo (Arena), and what are their failure modes?</summary>
Perplexity (`exp(mean NLL)`) measures next-token prediction on a fixed corpus/tokenizer; sensitive to tokenizer/data and poorly correlated with instruction-following/reasoning. Accuracy benchmarks (MMLU, GSM8K, HumanEval, LiveCodeBench, GPQA) measure task correctness but suffer contamination, saturation, and prompt-format sensitivity. Preference Elo (Chatbot Arena) measures human pairwise preference; measures style/helpfulness and is expensive/biased toward popular models. Rigorous evaluation reports prompt formats, few-shot/CoT settings, multiple samples (pass@k), and variance.
</details>

<details><summary>What is pass@k and how is it estimated without bias?</summary>
Pass@k is the probability that at least one of `k` sampled code solutions passes all tests. The standard unbiased estimator (Chen et al., Codex) from `n ≥ k` samples with `c` correct is `1 - C(n-c, k)/C(n, k)` (or product form `1 - Π_{i=0}^{k-1} (n-c-i)/(n-i)`), which avoids the bias of generating `n` samples and just checking if any of the first `k` pass. Report temperature, `n`, and `k`.
</details>

<details><summary>What is knowledge distillation, and how does sequence-level distillation of reasoning differ from logit distillation?</summary>
Distillation trains a student model to mimic a teacher. Logit distillation uses teacher soft targets/probabilities (with temperature) on the same inputs, transferring dark knowledge. Sequence-level distillation generates teacher outputs (e.g., chain-of-thought reasoning traces) and fine-tunes the student with standard cross-entropy on those sequences — used to distill R1 into smaller Qwen/Llama models. Soft logits give denser signal per token; sequence distillation transfers long-horizon reasoning/format and works when teacher and student vocabularies/architectures differ.
</details>

<details><summary>What are the main levers for reducing LLM serving cost/latency?</summary>
Architecture: GQA/MLA, MoE (fewer active params), sliding-window/sparse attention. Numerics: int4/int8/fp8 weights and KV cache with fused dequant kernels. Batching/scheduling: continuous batching, chunked prefill, prefix caching, paged KV, disaggregated prefill/decode. Speculative decoding (draft model/MTP) to cut decode steps. Systems: kernel fusion (RMSNorm+residual, SwiGLU, RoPE), CUDA graphs to cut launch overhead, tensor/expert/pipeline parallelism with overlapped communication, and careful hardware/precision selection. Measure TTFT, inter-token latency, throughput under concurrency, memory, and energy separately.
</details>

<details><summary>What is the difference between evaluation with greedy decoding and temperature sampling, and when should you use each?</summary>
Greedy decoding always picks the argmax token, is deterministic and reproducible, and is common for perception benchmarks or math/code with fixed answers and shortest extraneous output; but it can loop/repeat and undervalues models that need exploration. Sampling (temperature, top-p/top-k) yields diverse outputs, needed for pass@k coding/math and creative tasks, but introduces variance across runs (report mean and multiple samples). RL-trained reasoning models may rely on longer sampled traces, while production often uses low temperature for stability.
</details>
