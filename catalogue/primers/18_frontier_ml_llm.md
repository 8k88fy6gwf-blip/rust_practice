# Primer 18: Frontier Machine Learning & LLM Research

> From first-principles transformer math to the systems that train and serve frontier models: attention variants, KV cache, quantization, MoE, speculative decoding, reinforcement learning for reasoning, diffusion/flow models, and evaluation — written for engineers who want to implement these ideas in Rust.

---

## 1. The Tensor View: What a Model Actually Computes

A neural network is a program made of tensor operations with parameters learned by gradient descent. The core primitives:

- **Tensor:** n-dimensional strided array with a dtype (`f32`, `bf16`, `f16`, `fp8`, `i8`, `u4`). Shapes describe logical dimensions; strides describe memory layout (row-major contiguous is default; transposes/views change strides without copying).
- **Matmul (GEMM):** `C = A @ B`, `O(MNK)` operations; >90% of transformer FLOPs. Batched matmul and grouped GEMM (different experts per token) are key kernel categories.
- **Softmax / normalization:** `softmax(x)_i = exp(x_i - max) / Σ exp(x_j - max)`; always subtract the max for numerical stability. LayerNorm/RMSNorm normalize feature vectors before/after blocks.
- **Elementwise/reduction ops:** add, mul, exp, silu/SwiGLU, RoPE, dropout, residual adds, loss functions.
- **Autodiff:** reverse-mode computes vector-Jacobian products from outputs back to inputs. The backward pass for `Y = XW` is `dX = dY Wᵀ`, `dW = Xᵀ dY`; for `softmax`, the Jacobian-vector product simplifies. Checkpointing trades compute for memory by recomputing activations during backward.

**Training step:** forward pass -> loss (`cross-entropy` for LM, `MSE`/`MAE` for regression, `DPO`/`GRPO` for alignment) -> backward pass -> gradient clipping (`global L2 norm`) -> optimizer update (AdamW: momentum + adaptive per-parameter scaling + weight decay) -> zero grads. Learning rate schedule: warmup then cosine decay; weight decay only on weights (not biases/norms). Mixed precision: keep master weights in fp32, compute in bf16/fp16 with fp32 accumulation, use loss scaling for fp16 to avoid underflow.

**Scaling laws:** loss decreases predictably as a power law in parameters `N`, data `D`, and compute `C`; compute-optimal training balances `N` and `D` (Chinchilla: roughly 20 tokens per parameter for dense models; modern overtrained models intentionally use far more data to minimize inference cost). Inference cost scales with active parameters and context length.

---

## 2. Tokenization and Embeddings

- **Byte Pair Encoding (BPE):** start from bytes (or characters), repeatedly merge the most frequent adjacent pair, producing a vocabulary of subwords (e.g., 32K–256K tokens). Encoder applies merges greedily; decoder concatenates tokens. `tiktoken`, SentencePiece, and Rust `tokenizers` implement this.
- **WordPiece / Unigram:** alternative tokenizer families; behavior on whitespace/punctuation differs.
- **Special tokens:** BOS/EOS, padding, chat role markers, tool-call delimiters; a model's chat template is part of its correctness surface.
- **Embedding matrix:** `V × d` lookup table; input tokens map to vectors, output head projects hidden states back to vocabulary logits (often **weight tying** with input embeddings to save parameters).
- **Positional information:** sinusoidal absolute encodings (original transformer), learned positions, ALiBi (biases), and **RoPE (Rotary Position Embeddings)**. RoPE rotates query/key vectors by angle proportional to position, making attention scores depend on relative distance: `q_mᵀ k_n` uses rotation `(m-n)θ`. Modern LLMs almost all use RoPE, often with frequency scaling for long context (NTK-aware, YaRN, LongRoPE).

---

## 3. The Transformer Block in Detail

A decoder-only transformer repeats:

```text
x = x + Attention(RMSNorm(x))        # pre-norm residual
x = x + FeedForward(RMSNorm(x))
```

### Attention

For sequence length `N`, heads `H`, head dim `d_h`, hidden `d = H·d_h`:

```text
Q = x W_Q,  K = x W_K,  V = x W_V      # each N × d
for each head h:
  S_h = Q_h K_hᵀ / sqrt(d_h)           # N × N
  S_h = mask(S_h)                      # causal: -inf for j > i
  P_h = softmax_row(S_h)
  O_h = P_h V_h                        # N × d_h
O = concat(O_h) W_O                    # N × d
```

- **Causal masking:** token `i` attends only to `j ≤ i`. Training can process all positions in parallel (teacher forcing); inference generates one token at a time, reusing past keys/values (KV cache).
- **MHA / MQA / GQA:** Multi-Head Attention has separate K/V per query head. Multi-Query Attention shares one K/V head across all query heads; Grouped-Query Attention shares K/V across groups of `G` query heads. GQA reduces KV-cache size and decode memory bandwidth at small quality cost; widely used (Llama 3, Mistral, DeepSeek).
- **Attention variants:** sliding-window/local attention (Mistral, Gemma), sparse attention (Longformer, BigBird, DeepSeek Sparse Attention), linear attention / state-space models (Mamba, RWKV, RetNet, GLA) with O(N) recurrence, and **MLA** (DeepSeek) which compresses KV into a low-rank latent. See the DeepSeek primer.
- **FlashAttention:** computes exact attention tile-by-tile in SRAM with online softmax, avoiding the N×N matrix in HBM. Memory O(N) instead of O(N²) and much faster for long sequences. FlashAttention-2/3 improve work partitioning, warp specialization, and TMA/async copies on Hopper/Blackwell.
- **PagedAttention / vLLM:** stores KV cache in fixed-size blocks (pages) with a page table, eliminating fragmentation from variable-length sequences and enabling prefix sharing (copy-on-write) and continuous batching.
- **KV cache size:** `2 × layers × N × H_kv × d_h × bytes_per_elem`. For 32 layers, 32 heads, d_h=128, N=4096, fp16, MHA: ~34 GB; GQA with 8 KV heads: ~8.6 GB; MLA compresses far further. At batch size B, multiply by B. Decode speed is memory-bandwidth-bound by KV-cache reads: `time ≈ bytes_moved / HBM_bandwidth`.
- **RoPE with cache:** apply rotation to Q and K at their positions; cached K is stored already-rotated.

### Feed-Forward Network (MLP)

Standard: `W2 · activation(W1 · x)` with expansion ratio ~4 (e.g., d=4096 -> 16384) and GELU/ReLU/SiLU. Modern **SwiGLU** uses a gated linear unit: `W_down( SiLU(W_gate x) ⊙ (W_up x) )` with expansion ~8/3 to keep parameter count similar. **MoE layers** replace the dense MLP with a router selecting top-k experts (see §7).

### Normalization

`LayerNorm(x) = γ ⊙ (x - μ)/sqrt(σ² + ε) + β` normalizes across features per token. **RMSNorm** omits mean subtraction and bias: `γ ⊙ x / sqrt(mean(x²) + ε)`; cheaper and standard in Llama/DeepSeek. Pre-norm (normalize before sublayer) trains more stably than post-norm; final norm before the LM head.

### Initialization and Stability

- Scale residual output projections by `1/sqrt(2·layers)` (GPT-2 style) to keep residual variance stable.
- `QKᵀ` logits grow with `d_h` and long contexts; use scaling `1/sqrt(d_h)`, QK-norm, or logit soft-capping (Gemma 2) where needed.
- Gradient clipping (1.0), warmup, and careful fp16/bf16 handling prevent loss spikes. Track gradient norm and loss scale.

### Inference: Prefill vs Decode

- **Prefill:** process the prompt in parallel (compute-bound, large GEMMs). Build the KV cache.
- **Decode:** generate token by token (memory-bandwidth-bound, small GEMMs/GEMV). KV cache grows linearly; attention over cached K/V dominates long-context decode.
- **Sampling:** logits -> temperature scaling (`logits / T`) -> top-k / top-p (nucleus) / min-p filtering -> softmax -> sample. Greedy is deterministic; beam search maintains K hypotheses. Repetition penalties and presence/frequency penalties shape output.
- **Continuous batching:** schedule requests at token granularity so GPU batches stay full; combine with paged KV cache and chunked prefill (Sarathi-Serve) to avoid prefill starving decode.

---

## 4. Training and Fine-Tuning Techniques

### Parameter-Efficient Fine-Tuning

- **LoRA:** freeze `W`, learn low-rank update `ΔW = BA` with `B ∈ R^{d×r}`, `A ∈ R^{r×k}`, `r << min(d,k)`; forward `h = Wx + (α/r) B(Ax)`. Merge into weights at inference. **QLoRA** quantizes base weights to 4-bit (NF4) and trains LoRA adapters in bf16, using paged optimizers and double quantization.
- **Prefix/prompt tuning, adapters, DoRA:** alternatives that trade expressivity and serving complexity.
- **Distillation:** train a smaller student on teacher logits (soft targets with temperature) and/or on generated reasoning traces (DeepSeek-R1 distillation). Sequence-level distillation uses sampled outputs and cross-entropy.

### Preference Optimization and RLHF

- **RLHF with PPO:** reward model `r(x,y)` trained on pairwise preferences; optimize policy `π_θ` to maximize `E[r] - β KL(π_θ || π_ref)` with clipped surrogate objective. Needs a critic/value model (same size as policy), reward model, and reference model — memory heavy.
- **DPO (Direct Preference Optimization):** reparameterizes the KL-regularized objective into a classification loss on chosen/rejected pairs: `-log σ(β log π_θ(y_w|x)/π_ref(y_w|x) - β log π_θ(y_l|x)/π_ref(y_l|x))`. No reward model or sampling during training. Variants: IPO, KTO, ORPO, SimPO.
- **GRPO (Group Relative Policy Optimization):** used by DeepSeekMath/R1. For each prompt, sample `G` outputs; compute rewards (e.g., exact-match accuracy + format), normalize within the group: `Â_i = (r_i - mean(r)) / std(r)`. Policy loss is PPO-clipped ratio with `Â_i` and a KL penalty to the reference (or KL-free variants). No critic model needed. See the DeepSeek primer for full pseudocode.
- **Process vs Outcome Rewards:** outcome reward models (ORM) score final answers; process reward models (PRM) score reasoning steps, reducing reward hacking and enabling step-level search. Rule-based verifiable rewards (math exact match, code unit tests) are cheaper and less hackable for domains with ground truth.

### Long Context and Efficiency

- **RoPE scaling:** position interpolation (scale positions linearly), NTK-aware scaling (scale low frequencies more), YaRN (frequency-dependent scaling + attention temperature), LongRoPE. Extending context requires continued pretraining on long sequences.
- **Ring attention / context parallelism:** shard sequence across devices, pass K/V blocks around a ring overlapping compute and communication.
- **Sequence packing:** concatenate short sequences into fixed-length rows with attention masks (or varlen kernels) to avoid padding waste.
- **Gradient checkpointing:** recompute activations in backward to cut activation memory; trade ~30% extra compute for large savings.
- **Fused kernels:** RMSNorm+residual, SwiGLU, RoPE, cross-entropy loss. Reducing memory traffic is often bigger than reducing FLOPs.

---

## 5. Mixture of Experts (MoE)

A MoE layer replaces one FFN with `E` expert FFNs and a router `g = softmax(x W_g)`; each token activates top-k experts (e.g., k=2 of E=64 or k=8 of E=256 in DeepSeek-V3) and combines their outputs weighted by gate scores. Total parameters scale with `E`, but FLOPs per token scale with `k`.

Challenges and solutions:

- **Load imbalance:** some experts get most tokens, causing stragglers and under-trained experts. Solutions: auxiliary load-balancing loss (`α · E · Σ f_e P_e`), capacity factor + token dropping (Switch Transformer), **auxiliary-loss-free balancing** with per-expert bias adjustments (DeepSeek-V3), and sequence-wise balance loss.
- **All-to-all communication:** tokens must be routed to the devices hosting their experts and returned. Overlap communication with computation via expert parallelism, dual-pipe schedules, or hierarchical all-to-all; keep tokens for local experts local.
- **Memory:** all experts must be resident (total params) even though few are active; quantization and offloading help. MoE decode is bandwidth-bound on expert weights.
- **Fine-grained experts + shared experts:** split FFN into many small experts and always route to a shared expert (DeepSeekMoE) to capture common knowledge while routed experts specialize.
- **Grouped GEMM / fused MoE kernels:** sort tokens by expert, run batched GEMMs per expert, scatter back. Megablocks, DeepGEMM, and Tutel provide optimized kernels.

---

## 6. Quantization and Efficient Inference

- **Post-training quantization (PTQ):** map weights/activations to lower bits with scales (and zero-points): `w ≈ s · (q - z)`. Per-tensor, per-channel, per-group (e.g., group size 128), or per-block scales trade accuracy for overhead. Outlier-aware methods (GPTQ, AWQ, SmoothQuant) protect salient channels/weights. **GGUF** formats (Q4_K_M, Q8_0, etc.) are popular for CPU/consumer inference; k-quants use mixed precision across tensors.
- **Activation quantization is harder:** outliers in LLM activations require per-token dynamic scales, smoothing, or keeping activations in higher precision (W4A16). **FP8** (E4M3/E5M2) with per-tile scaling is used for large-scale training (DeepSeek-V3, H100) and inference.
- **KV-cache quantization:** store K/V in fp8/int8/int4 with per-head scales; 2–4× memory savings with modest quality loss. **Paged KV** allocation avoids fragmentation.
- **Weight-only low-bit GEMV:** decode is memory-bound; packing 4-bit weights halves/quarters bandwidth, but dequantization must be fused into the matvec kernel (load packed words, shift/mask, convert, FMA with activations in registers).
- **Speculative decoding:** a small draft model (or n-gram/self-speculation/EAGLE/Medusa heads) proposes `γ` tokens; the target model verifies them in one forward pass. Accept token `i` if `u < p_target(x_i)/p_draft(x_i)`; otherwise sample from the residual distribution and stop. Output distribution is identical to the target model; speedup 2–3× when acceptance is high. Tree attention verifies multiple candidate branches. Multi-token prediction (MTP) heads trained jointly can serve as the drafter (DeepSeek-V3).
- **Batching and scheduling:** continuous batching, chunked prefill, prefix caching, speculative decoding, and disaggregated prefill/decode (separate pools for compute-bound prefill and memory-bound decode) are the main serving levers.

---

## 7. Beyond Decoder Transformers: Frontier Directions

- **Diffusion and flow matching:** train a network to predict noise/velocity and generate by integrating backward; diffusion transformers (DiT) power image/video generation. Flow matching learns a velocity field along straight paths; classifier-free guidance trades diversity for fidelity. Discrete diffusion for text is an active area.
- **State-space models / linear attention:** Mamba's selective scan gives O(N) sequence mixing with recurrent state; hybrids combine attention layers with SSM/convolution layers. Trade exact recall for efficiency at long context.
- **Test-time compute and reasoning:** chain-of-thought, self-consistency (majority vote), best-of-N with verifier/reward model, tree/graph search (MCTS, beam search over steps), iterative self-refinement, and RL-trained long reasoning (DeepSeek-R1, OpenAI o-series). Compute-optimal test-time scaling can rival larger models on reasoning tasks; verifier quality and diversity are the bottleneck.
- **Agents and tool use:** function calling, ReAct loops, code execution, retrieval-augmented generation (RAG), memory. Evaluation must cover multi-step tool trajectories, not just single answers.
- **Multimodal models:** vision encoders (ViT/SigLIP) + projector into LLM; native multimodal training; audio and video; DeepSeek-VL2 (MoE vision-language), Janus (decoupled understanding/generation encoders). Vision token compression is important for long videos.
- **Small models and on-device:** distillation, pruning, quantization, and architecture search for edge deployment; Rust/WebGPU/WASM runtimes (Candle, Burn, mistral.rs, llama.cpp bindings) target laptops, phones, and browsers.
- **Interpretability and safety:** probing, sparse autoencoders (SAEs) for feature discovery, circuit analysis, refusal/jailbreak evaluation, watermarking, red-teaming, and guardrail models.
- **Formal/verified ML and hardware co-design:** verified kernels, deterministic training, fault tolerance at scale, flash/optical/analog accelerators, and compilation stacks (Triton, XLA, TVM, cubecl).

---

## 8. Evaluation and Rigor

A model result is only meaningful with its evaluation protocol:

- **Perplexity:** `exp(mean negative log-likelihood)` on held-out tokens; compare only with identical tokenizer and data. Not a good proxy for instruction following or reasoning.
- **Benchmarks:** MMLU/MMLU-Pro (knowledge), GSM8K/MATH/AIME (math), HumanEval/LiveCodeBench (code), GPQA (science), IFEval (instruction following), long-context needle/retrieval and RULER, MT-Bench/Chatbot Arena (preference Elo). Watch for contamination, saturation, and prompt-format sensitivity (few-shot vs zero-shot, CoT).
- **Pass@k:** unbiased estimator for code/math with multiple samples; report temperature and `n`.
- **Ablations:** change one variable at a time, report variance across seeds, and compare at matched compute/tokens where possible.
- **Systems metrics:** tokens/s (prefill and decode separately), time-to-first-token (TTFT), inter-token latency, throughput under concurrency, memory footprint, and energy. Report hardware, batch size, sequence lengths, precision, and whether CUDA graphs/compilation are enabled.

---

## 9. How Rust Fits the ML Stack

| Layer | Rust crates / projects |
| :--- | :--- |
| Tensor + autograd | `candle-core`, `burn`, `dfdx`, `tch` (libtorch bindings), `luminal` |
| Models | `candle-transformers`, `burn` model zoo, `mistral.rs`, `llm` (rustformers), `llama-cpp-rs` |
| Tokenization / data | `tokenizers`, `safetensors`, `hf-hub`, `memmap2`, `arrow`/`polars` |
| GPU kernels | `cubecl`, `candle-kernels`, `wgpu`, `cudarc`, `cust`, `rust-gpu` |
| Serving | `mistral.rs`, `candle` examples, `text-generation-inference` alternatives, custom Axum/Tokio servers |
| Workflow | `burn-train`, `burn-dataset`, `candle-examples`, `tch` |

Rust's advantages: memory safety without GC for serving, predictable latency, single binary deployment, strong WASM/embedded story, and fine control over kernels and quantization. Its gaps: smaller ecosystem than PyTorch, fewer pretrained model utilities, and longer compile times for generic/fused code; interoperating with safetensors/GGUF and ONNX bridges mitigates this. See [Rust ML with Candle & Burn](20_rust_ml_candle_burn.md) and the [ML Labs](../../ml-labs/README.md) for hands-on projects.

---

## 10. Exercises and Mini-Projects

1. Implement scaled dot-product attention (naive) in pure Rust over `Vec<f32>` with causal masking; verify against a reference and measure memory for N=2048.
2. Add online softmax + tiled attention (FlashAttention forward) and compare outputs and memory traffic against naive.
3. Implement RMSNorm, SwiGLU, and RoPE forward/backward by hand; finite-difference gradient check each op.
4. Build a tiny BPE tokenizer (train merges on a small corpus, encode/decode round-trip).
5. Implement a KV-cache decode loop for a 2-layer transformer; measure tokens/s vs sequence length and compute theoretical bandwidth.
6. Implement top-k/top-p sampling with temperature and repetition penalty; test distribution properties on synthetic logits.
7. Implement GPTQ-style per-group symmetric quantization of a weight matrix and a fused dequant-GEMV kernel; measure memory and error.
8. Implement a toy MoE router with top-2 of 8 experts and an auxiliary balance loss; observe expert load under biased inputs and with a balancing bias.
9. Implement GRPO on a bandit/word-task with group advantages and PPO clipping; compare to REINFORCE.
10. Implement speculative decoding with a small draft model and a target model; verify accepted outputs are distributed as target and measure speedup vs acceptance rate.
11. Write a micro-benchmark harness in Rust (Criterion) for attention/GEMM/softmax and report roofline utilization on CPU; repeat on GPU with wgpu if available.
12. Train a character-level GPT on Tiny Shakespeare using Candle or Burn; track loss, sample text, and export safetensors. (See ML Labs.)
