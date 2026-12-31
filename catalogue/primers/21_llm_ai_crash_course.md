# Primer 21: LLM & AI Crash Course — From Search to Frontier Models

> A single guided route from "what is AI?" to the research frontier: classical search, the perceptron, backpropagation, n-gram language models, attention, a tiny GPT, LoRA fine-tuning, DPO/GRPO alignment, scaling laws, diffusion, and test-time compute — with a 9-stage Rust lab ladder you can run offline.

---

## 0. How to use this crash course

Read one section, then open the matching lab module in [`labs/llm-ai-crash/`](../../labs/llm-ai-crash/src/lib.rs), read the doc comment and tests, and run it:

```bash
# Full ladder (35 tests, std only, offline)
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml

# One stage
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml perceptron
```

| Stage | Concept | Module | You can explain… |
| :---: | :--- | :--- | :--- |
| 1 | Classical search | [`search.rs`](../../labs/llm-ai-crash/src/search.rs) | BFS, A*, minimax/alpha-beta |
| 2 | Perceptron | [`perceptron.rs`](../../labs/llm-ai-crash/src/perceptron.rs) | linear separability and XOR |
| 3 | Backprop | [`mlp.rs`](../../labs/llm-ai-crash/src/mlp.rs) | gradients, SGD, chain rule |
| 4 | N-gram LM | [`ngram.rs`](../../labs/llm-ai-crash/src/ngram.rs) | perplexity, smoothing, sampling |
| 5 | Attention | [`attention.rs`](../../labs/llm-ai-crash/src/attention.rs) | Q/K/V, causal masking, softmax |
| 6 | Tiny GPT | [`transformer.rs`](../../labs/llm-ai-crash/src/transformer.rs) | RMSNorm, SwiGLU, residuals, KV cache |
| 7 | LoRA | [`lora.rs`](../../labs/llm-ai-crash/src/lora.rs) | low-rank fine-tuning and merging |
| 8 | Alignment | [`alignment.rs`](../../labs/llm-ai-crash/src/alignment.rs) | DPO, GRPO, PPO clipping |
| 9 | Frontier | [`frontier.rs`](../../labs/llm-ai-crash/src/frontier.rs) | scaling laws, pass@k, diffusion, voting |

Deeper companions after this primer: [Primer 18 — Frontier ML & LLM](18_frontier_ml_llm.md), [Primer 19 — DeepSeek Innovations](19_deepseek_innovations.md), [Primer 20 — Rust ML with Candle & Burn](20_rust_ml_candle_burn.md), and [Primer 17 — GPU Kernel Programming](17_gpu_kernel_programming.md).

---

## 1. What "AI" actually is

- **Artificial intelligence (AI):** any system that perceives an environment and takes actions to achieve a goal. Historically rule-based search and expert systems; today mostly statistical learning.
- **Machine learning (ML):** programs that improve at a task `T` with experience `E` under a performance measure `P` (Mitchell). Instead of hand-coding rules, you choose a model family `f_θ`, a loss `L`, and an optimizer, then fit parameters `θ` to data.
- **Deep learning (DL):** ML with multi-layer neural networks trained by backpropagation and stochastic gradient descent. Scale + GPUs + data made deep nets dominate vision, speech, and language.
- **Large language model (LLM):** a very large autoregressive neural network trained to predict the next token of text. At inference it predicts a probability distribution over the vocabulary, samples a token, appends it, and repeats.
- **Generative AI:** models that produce samples (text, images, audio, code, video, actions). LLMs are one family; diffusion/flow models are another; multimodal models combine encoders and decoders.

### Learning paradigms

| Paradigm | Data | Objective | Example |
| :--- | :--- | :--- | :--- |
| Supervised | `(x, y)` labels | predict `y` from `x` | spam classification, translation pairs |
| Unsupervised | `x` only | structure/density | clustering, PCA, autoencoders |
| Self-supervised | labels from data itself | predict masked/next token | GPT pretraining, BERT, contrastive learning |
| Reinforcement learning | reward from environment | maximize expected return | games, robotics, RLHF/GRPO for LLMs |

### The universal recipe

```text
data → representation/features → model f_θ → loss L(f_θ(x), y)
     → gradient ∇θ L via backprop → optimizer update θ ← θ − η·∇θ L
```

Everything else — architectures, tokenizers, optimizers, alignment, inference engines — is an elaboration of this loop.

---

## 2. Classical AI: search and games (Stage 1)

Before learning from data, AI searched over explicitly represented states.

### State-space search

A search problem is `(states, actions, transition, start, goal, cost)`. A search tree unfolds paths from the start state.

- **BFS (breadth-first search):** expand by depth using a FIFO queue. Finds the fewest-edge path in an unweighted graph, `O(V + E)` time and `O(V)` memory. In [`search.rs`](../../labs/llm-ai-crash/src/search.rs), BFS tracks a `parent` array and reconstructs the path backwards from the goal.
- **DFS:** LIFO/recursion, low memory, not shortest; useful for exhaustive or constraint search.
- **Dijkstra:** expand by lowest `g(n)` with a min-heap; optimal for non-negative edge weights.
- **Greedy best-first:** expand by heuristic `h(n)` only; fast but not optimal.
- **A\*:** expand by `f(n) = g(n) + h(n)`. If `h` never overestimates true remaining cost (**admissible**), A* returns an optimal path; if `h` is also **consistent** (`h(u) ≤ cost(u,v) + h(v)`), each node is expanded at most once. Manhattan distance is admissible for 4-connected unit-cost grids — exactly what the lab uses.

Modern connection: tree-of-thought, MCTS for game playing, and agent search over tool calls are all `g + h` scoring with a learned heuristic or critic.

### Games: minimax and alpha-beta

Two-player zero-sum perfect-information games are solved by backward induction:

```text
V(s) = utility(s)                                if terminal
V(s) = max_{a} V(succ(s, a))                     if MAX to move
V(s) = min_{a} V(succ(s, a))                     if MIN to move
```

Naive minimax visits `b^d` nodes. **Alpha-beta pruning** carries `(α, β)` bounds from ancestors and skips a branch as soon as it cannot affect the root value; with good move ordering it reaches `O(b^(d/2))`, effectively doubling search depth. In tic-tac-toe, scoring a win as `+(100 − moves)` prefers faster wins and slower losses.

---

## 3. Machine learning fundamentals (Stages 2–3)

### 3.1 Linear models and the perceptron

A linear classifier computes `z = w·x + b` and predicts `ŷ = step(z)`. The perceptron learning rule is:

```text
if ŷ ≠ y:  w ← w + η (y − ŷ) x,   b ← b + η (y − ŷ)
```

It converges in finite steps when the data is linearly separable. **AND** and **OR** are separable; **XOR** is not — no single line in 2-D separates `(0,0),(1,1)` from `(0,1),(1,0)`. The XOR failure, popularized by Minsky and Papert, is the historical reason hidden layers matter.

### 3.2 Loss functions and gradient descent

Choose a differentiable surrogate loss:

- Regression: `L = ½ (ŷ − y)²`; mean squared error.
- Binary classification: binary cross-entropy `L = −[y log ŷ + (1 − y) log(1 − ŷ)]` with sigmoid output.
- Multi-class: **softmax cross-entropy**. Given logits `z`, `p_i = exp(z_i) / Σ_j exp(z_j)`, and `L = −log p_target`. Its gradient is beautifully simple: `∂L/∂z_i = p_i − 1[i = target]`.
- Language modeling is multi-class cross-entropy at every position, predicting the next token.

**Gradient descent** updates `θ ← θ − η ∇θ L`. **Stochastic/mini-batch SGD** uses a subset of samples per step, trading gradient noise for speed and generalization. Key optimizers:

- **SGD + momentum:** `v ← μv + g`, `θ ← θ − ηv`; smooths noise and accelerates along consistent directions.
- **Adam / AdamW:** per-parameter adaptive moments `m_t` (first) and `v_t` (second), bias-corrected; decoupled weight decay (`θ ← θ − η·wd·θ`) is standard for transformers. Typical LLM values: `β1 = 0.9`, `β2 = 0.95`, `ε = 1e-8`, weight decay `0.1`, global gradient-norm clip `1.0`, linear warmup then cosine decay.
- **Learning-rate schedules:** warmup prevents early instability; cosine decay anneals to ~10% of peak. Batch size and LR often scale together (linear/sqrt rules).

**Backpropagation** is the chain rule on a computation graph. For a 2-layer network `h = tanh(W1 x + b1)`, `z = w2·h + b2`, `ŷ = σ(z)` with MSE loss `½(ŷ − y)²`:

```text
dz = (ŷ − y) · ŷ (1 − ŷ)                      # output pre-activation gradient
dw2_j = dz · h_j                              # output weights
dh_j = dz · w2_j · (1 − h_j²)                 # through tanh
dW1[j][i] = dh_j · x_i,   db1_j = dh_j        # first layer
```

[`mlp.rs`](../../labs/llm-ai-crash/src/mlp.rs) implements exactly these updates and checks one analytic gradient against a finite difference `(f(w+ε) − f(w−ε)) / 2ε`. That finite-difference trick is the standard debugging tool for custom kernels and layers.

### 3.3 Generalization and evaluation

- Split data into **train / validation / test**; never tune on test.
- **Underfitting** = high train and validation error (too simple, under-trained, bad LR). **Overfitting** = low train, high validation error (memorization).
- Regularization: weight decay, dropout, data augmentation, early stopping, label smoothing.
- Metrics: accuracy, precision/recall/F1, ROC-AUC, calibration; for generation: perplexity, exact match, pass@k, human/model preference, task-specific verifiers.
- Distribution shift, leakage, and class imbalance are the usual suspects when a model looks great offline and fails in production.

### 3.4 Why deep learning wins

A linear model needs hand-designed features. A deep network learns hierarchical features: edges → textures → parts → objects in vision; characters/subwords → syntax → semantics in text. Depth composes simple nonlinear functions; width gives many parallel feature detectors. The universal approximation theorem says a wide enough one-hidden-layer network can approximate continuous functions, but depth provides vastly better parameter efficiency for structured data.

---

## 4. Language modeling before transformers (Stage 4)

Text is a sequence of tokens `w_1, …, w_T`. The chain rule gives:

```text
P(w_1, …, w_T) = Π_t P(w_t | w_1, …, w_{t-1})
```

A **bigram model** truncates the history to one token and estimates `P(next | prev)` by counting:

```text
P(w_t | w_{t-1}) = count(w_{t-1}, w_t) / count(w_{t-1})
```

**Smoothing** fixes zero counts. Add-one (Laplace) smoothing uses `(count(prev, next) + 1) / (count(prev) + V)`, guaranteeing every transition has positive probability. Better smoothing: add-k, Kneser–Ney, interpolated n-grams with backoff.

**Perplexity** is the geometric mean inverse probability, i.e. the effective branching factor:

```text
PPL = exp( −(1/N) Σ_t log P(w_t | context) )
```

Lower is better; a uniform model over `V` tokens has perplexity `V`. A good bigram model on English has PPL in the hundreds; modern LLMs on in-domain text reach low single digits.

**Generation/sampling** turns probabilities into text:

- **Greedy:** argmax token; deterministic but repetitive.
- **Temperature `T`:** divide logits by `T` before softmax. `T < 1` sharpens, `T > 1` flattens, `T→0` is greedy.
- **Top-k:** keep the `k` highest-probability tokens then renormalize.
- **Top-p (nucleus):** keep the smallest set whose cumulative probability crosses `p` (e.g. 0.9).
- **Min-p / repetition penalties:** additional truncation and penalty heuristics used by production APIs.

N-grams hit the **curse of dimensionality**: contexts longer than 3–5 tokens almost never repeat, and counts explode as `V^n`. Neural language models solve this by learning distributed embeddings and compressing history into a hidden state.

---

## 5. Neural language models and representations

### 5.1 Tokenization

LLMs do not see characters or words; they see **subword token IDs**. Byte Pair Encoding (BPE) starts from bytes/characters and repeatedly merges the most frequent adjacent pair in a corpus, building a vocabulary of ~32K–256K tokens. Encoding applies merges greedily; decoding concatenates bytes. Alternatives: WordPiece, Unigram, byte-level BPE (robust to any Unicode input). Tokenizer details (special tokens, chat template, whitespace handling) are part of a model's correctness surface.

### 5.2 Embeddings and the softmax output

Each token ID indexes a learned vector `e_tok ∈ R^d`; position adds or rotates a positional signal. The final hidden state `h_t ∈ R^d` is projected by the LM head `W_out ∈ R^{V×d}` to logits `z_t = W_out h_t` over the vocabulary. Many models **tie** input and output embeddings (`W_out = Eᵀ`) to save parameters.

Before transformers, recurrent networks (RNNs/LSTMs/GRUs) processed tokens sequentially and struggled with long-range dependencies and parallelism. Convolutional LMs (WaveNet, ConvS2S) parallelized training but still needed many layers to see far back. Attention removed the bottleneck completely.

### 5.3 The training objective

For a document of `T` tokens, the average negative log-likelihood is:

```text
L = −(1/T) Σ_t log softmax(h_t W_out + b)[y_t]
```

This is **self-supervised**: the text supplies both input and target (shifted by one). No human labels are needed, which is why internet-scale text can train LLMs. Training is parallel across sequence positions (teacher forcing) — this is the key advantage of transformers over RNNs.

---

## 6. Attention and transformers (Stages 5–6)

### 6.1 Scaled dot-product attention

Given queries `Q ∈ R^{N×d_k}`, keys `K ∈ R^{N×d_k}`, values `V ∈ R^{N×d_v}`:

```text
Attention(Q, K, V) = softmax(Q Kᵀ / sqrt(d_k)) V
```

- The dot product scores similarity between query `i` and key `j`.
- Dividing by `sqrt(d_k)` keeps logits variance ~1 regardless of head dimension, preventing softmax saturation.
- Row-wise **softmax** turns scores into a probability distribution over keys.
- The output is a weighted average of value vectors.
- **Causal masking:** for decoder-only LMs, set scores `j > i` to `−∞` before softmax so token `i` only attends to `j ≤ i`. This allows parallel training while matching autoregressive inference.

**Multi-head attention** runs `H` attention heads in parallel on projected `d_k = d/H` subspaces, concatenates, and applies an output projection `W_O`:

```text
MultiHead(X) = Concat(head_1, …, head_H) W_O
head_h = Attention(X W_Q^h, X W_K^h, X W_V^h)
```

Different heads learn different relations (previous token, matching brackets, induction heads for copying, retrieval). **GQA** shares K/V heads across groups of query heads to shrink the KV cache; **MQA** shares one K/V head total. [`attention.rs`](../../labs/llm-ai-crash/src/attention.rs) builds the single-head primitive and tests the causal lower-triangular mask.

### 6.2 Positional information

Attention is permutation-equivariant: it has no inherent order. Solutions:

- **Sinusoidal/learned absolute positions** added to embeddings (original transformer, GPT-2).
- **RoPE (Rotary Position Embeddings):** rotate query/key pairs by an angle proportional to position; `q_mᵀ k_n` depends on `m − n`. Standard in modern LLMs, with frequency scaling (NTK-aware, YaRN, LongRoPE) for long context.
- **ALiBi:** add a distance-proportional bias to attention scores.

### 6.3 The transformer block (pre-norm decoder)

```text
x = x + Attention(RMSNorm(x))
x = x + SwiGLU(RMSNorm(x))
```

- **Residual stream:** each sublayer adds its update to `x`, giving gradients a direct path and letting each layer refine a shared representation.
- **RMSNorm:** `x / sqrt(mean(x²) + ε) * γ`; cheaper than LayerNorm (no mean subtraction, no bias), standard in Llama/DeepSeek/Qwen.
- **SwiGLU MLP:** `W_down( SiLU(W_gate x) ⊙ (W_up x) )`, where `SiLU(x) = x·σ(x)`; hidden size ~8/3·d keeps parameter count comparable to a 4d GELU MLP.
- **Pre-norm** puts normalization inside the residual branch; it trains more stably at scale than post-norm.
- **Final norm + LM head** produces logits at each position.

[`transformer.rs`](../../labs/llm-ai-crash/src/transformer.rs) assembles all of this into a deterministic tiny GPT, verifies that changed future tokens leave earlier logits untouched, and greedily generates tokens. A causal mask bug or a stray non-causal path breaks that test immediately.

### 6.4 Prefill vs decode, and the KV cache

- **Prefill:** process the prompt tokens in parallel through big GEMMs; compute and store K/V for every layer and position. Compute-bound.
- **Decode:** one new token per step; attention reads all cached K/V and computes a single query. Memory-bandwidth-bound, especially on the KV cache.
- **KV cache size:** `2 · layers · N · H_kv · d_h · bytes`. With 32 layers, 32 KV heads, `d_h=128`, 4K context, fp16: ~34 GB for MHA; GQA with 8 KV heads: ~8.6 GB. Context length and batch size multiply this. This is why GQA, MLA (DeepSeek), paged KV caches (vLLM), and KV quantization exist.
- **FlashAttention:** computes exact attention tiled in SRAM using online softmax, never materializing the `N×N` score matrix in HBM. Complexity stays `O(N²d)` FLOPs but memory drops from `O(N²)` to `O(N)`, and IO-aware tiling makes it several times faster. FlashAttention-2/3 add better work partitioning, warp specialization, and async copies on Hopper/Blackwell.
- **Mixture-of-Experts (MoE):** replace each FFN with `E` expert FFNs and route each token to the top-k experts (e.g. 8 of 256 in DeepSeek-V3). Total parameters grow with `E`, but active FLOPs per token only grow with `k`. Challenges: load balancing, all-to-all communication, memory residency.

---

## 7. Pretraining → assistant: fine-tuning and alignment (Stages 7–8)

A base pretrained model predicts internet text. Turning it into a helpful, harmless, reasoning assistant happens in stages:

1. **Pretraining:** next-token prediction on trillions of tokens. This is where most compute goes.
2. **Supervised fine-tuning (SFT):** train on curated instruction/response pairs with the same next-token loss. Teaches format, tool use, style, and refusal behavior.
3. **Preference/RL post-training:** optimize against human or verifiable rewards.
4. **Inference-time reasoning:** chain-of-thought, sampling multiple candidates, verifier/self-consistency, search, tool calls.

### 7.1 Parameter-efficient fine-tuning: LoRA and QLoRA

Full fine-tuning updates all `d_out × d_in` weights and requires storing optimizer states for every parameter. **LoRA** freezes `W` and learns a low-rank update:

```text
W' = W + ΔW,    ΔW = (α / r) · B A
A ∈ R^{r × d_in},  B ∈ R^{d_out × r},  r << min(d_in, d_out)
```

- `A` is randomly initialized, `B` starts at zero so `ΔW = 0` at the start of training.
- Trainable parameters drop from `d_in·d_out` to `r(d_in + d_out)`; for a 4096×4096 matrix with `r=8`, that is 65K instead of 16.7M (~256× fewer).
- At inference, **merge** `W + (α/r)BA` into the base weight for zero extra latency, or keep adapters separate and swap them per task. Multiple adapters can branch from one base model.
- **QLoRA** stores the frozen base in 4-bit NF4 with double quantization and paged optimizers, trains adapters in bf16, enabling large-model fine-tuning on a single GPU.

[`lora.rs`](../../labs/llm-ai-crash/src/lora.rs) implements the low-rank forward path, merge, unmerge, and parameter count.

### 7.2 Preference optimization: RLHF, PPO, DPO

**RLHF** trains a reward model `r(x, y)` from pairwise preferences, then optimizes the policy with PPO while staying close to a reference model:

```text
max_π  E_{y ~ π(·|x)} [ r(x, y) ] − β · KL(π(·|x) || π_ref(·|x))
```

PPO uses the clipped probability-ratio objective:

```text
ρ_t = π_θ(a_t|s_t) / π_old(a_t|s_t)
L_clip = min( ρ_t Â_t, clip(ρ_t, 1−ε, 1+ε) Â_t )
```

The `min` is pessimistic: positive advantages are capped when the ratio grows too large; negative advantages keep the larger penalty when the ratio increases. Typical `ε = 0.1–0.2`. PPO needs a critic/value model (often as big as the policy), a reward model, and a reference model — four models in memory.

**DPO (Direct Preference Optimization)** removes the reward model and RL loop. For a prompt `x` with chosen response `y_w` and rejected `y_l`:

```text
z = β · [ (log πθ(y_w|x) − log πθ(y_l|x)) − (log πref(y_w|x) − log πref(y_l|x)) ]
L_DPO = −ln σ(z) = softplus(−z)
```

The implicit reward is `r_θ(x, y) = β (log πθ(y|x) − log πref(y|x))`. At `πθ = πref`, the loss is `ln 2`; increasing the policy's margin for the chosen response over the rejected one reduces the loss. DPO needs only policy + reference (or reference log-probs precomputed) and is stable, though offline preference data can drift out of distribution.

**GRPO (Group Relative Policy Optimization)**, used by DeepSeekMath/R1, drops the critic:

1. For each prompt, sample `G` outputs from the old policy.
2. Score each output with a reward (verifier: exact match, code tests, format rules).
3. Normalize rewards within the group:
   `Â_i = (r_i − mean(r)) / (std(r) + ε)`; if all rewards are equal, advantages are zero.
4. Maximize the PPO-clipped surrogate with `Â_i` plus a KL penalty to the reference policy (often the k3 estimator `exp(r) − r − 1` with `r = log πref − log πθ`).

Group normalization is why GRPO works without a value network: the group mean is a low-variance baseline, and relative comparisons remove reward-scale dependence. [`alignment.rs`](../../labs/llm-ai-crash/src/alignment.rs) implements DPO, GRPO advantages, PPO clipping, and the GRPO objective.

### 7.3 Reasoning and test-time compute

A base model's answer quality improves dramatically when it writes intermediate reasoning steps. Modern post-training optimizes this directly:

- **Rejection sampling / STaR / expert iteration:** generate many solutions, keep those with correct final answers, SFT on them.
- **Verifiable rewards:** math exact match, unit tests, proof checkers, format constraints. Cheap and hard to reward-hack if the verifier is sound.
- **RL with verifiable rewards (RLVR):** GRPO on logic/math/code tasks leads to longer chains of thought, self-verification, and backtracking (R1-Zero style).
- **Distillation:** train smaller models on large reasoning traces; DeepSeek-R1 distilled into 1.5B–70B dense models.
- **Best-of-n / self-consistency:** sample `n` answers and take the majority vote (or a verifier's top choice). Accuracy rises with `n` until compute or reward-hacking limits.
- **Search and agents:** tree search over thought steps, tool use (calculator, code interpreter, retrieval), and multi-agent debate.

Caveats: longer chains cost tokens/latency; reward hacking appears when verifiers are imperfect; overthinking on easy problems; chain-of-thought faithfulness is not guaranteed.

---

## 8. The research frontier (Stage 9)

### 8.1 Scaling laws

Empirically, loss follows power laws in parameters `N`, data `D`, and compute `C`:

```text
L(N, D) = E + A / N^α + B / D^β        (Chinchilla fit: E≈1.69, A≈406.4, B≈410.7, α≈0.34, β≈0.28)
C ≈ 6 N D                              (PF-days-style FLOPs for dense training)
```

**Compute-optimal allocation:** minimize `A N^{-α} + B D^{-β}` subject to `6ND = C`. Setting derivatives equal gives:

```text
N* = (αA / βB)^{1/(α+β)} · (C/6)^{β/(α+β)}
D* = C / (6 N*)
```

With Chinchilla constants this gives roughly `β/(α+β) ≈ 0.45`, so parameters and data should grow nearly equally with compute (about 20 tokens per parameter at smaller scales). Many production models are intentionally **overtrained** (far more tokens than Chinchilla-optimal) to minimize inference cost, which dominates lifetime spend. Scaling laws let labs forecast loss before spending millions on a run, though they do not directly predict downstream task emergence or reasoning ability.

### 8.2 Evaluation: pass@k and beyond

For code generation with `n` samples per problem and `c` correct samples, the unbiased estimator of the probability that at least one of `k` samples passes is:

```text
pass@k = 1 − C(n − c, k) / C(n, k)
```

Compute it as a product to avoid huge binomial coefficients. `pass@1` is single-attempt accuracy; `pass@k` measures exploration and gets easier as `k` grows, so always report `(n, k)`. Frontier evaluation also includes verifiable math/code benchmarks, long-context retrieval, agentic tasks, and human/model preference arenas — all vulnerable to contamination, saturation, and benchmark gaming.

### 8.3 Diffusion and flow models

Diffusion models generate data by reversing a noising process. For a data point `x_0` and variance schedule `β_1…β_T` with `α_t = 1 − β_t`, `ᾱ_t = Π_{s≤t} α_s`:

```text
Forward:   q(x_t | x_0) = N( sqrt(ᾱ_t) x_0, (1 − ᾱ_t) I )
           x_t = sqrt(ᾱ_t) x_0 + sqrt(1 − ᾱ_t) ε,   ε ~ N(0, I)

Reverse mean step:
  x_{t−1} = ( x_t − (β_t / sqrt(1 − ᾱ_t)) ε̂_θ(x_t, t) ) / sqrt(α_t) + σ_t z
```

A network `ε̂_θ` predicts the noise; training minimizes `||ε − ε̂_θ(x_t, t)||²`. **DDIM** makes sampling deterministic, **latent diffusion** runs the process in a VAE-compressed latent space (Stable Diffusion), and **flow matching / rectified flow** learns straighter vector fields for fewer sampling steps. Diffusion is the dominant family for images/audio/video; hybrid autoregressive + diffusion is an active area for multimodal models.

[`frontier.rs`](../../labs/llm-ai-crash/src/frontier.rs) implements the linear beta schedule, `ᾱ` cumulative products, forward noising, the deterministic reverse-mean step, scaling-law allocation, pass@k, and majority-vote self-consistency.

### 8.4 Efficiency and architecture frontier

- **MoE:** fine-grained experts + shared experts + bias-based load balancing without an auxiliary loss (DeepSeekMoE); see [Primer 19](19_deepseek_innovations.md).
- **Attention variants:** Multi-Head Latent Attention (MLA) compresses the KV cache; sparse attention (DSA / lightning indexer, NSA) selects top-k keys; sliding-window and linear attention / state-space models (Mamba, GLA) target `O(N)` scaling.
- **Low precision:** BF16 training, FP8 mixed precision with per-block/tile scaling, int8/int4 weight quantization, KV-cache quantization (see [`ml-labs/core-labs`](../../ml-labs/core-labs/src/quant.rs)).
- **Speculative decoding:** a small draft model proposes tokens, the target model verifies them in parallel; rejection sampling preserves the target distribution and gives 1.5–3× speedups.
- **Long context:** RoPE scaling, ring/sequence parallelism, paged KV cache, context compression, retrieval augmentation, chunked prefill.
- **Systems co-design:** FlashAttention, fused kernels, pipeline/tensor/expert parallelism, DualPipe, DeepEP/DeepGEMM/FlashMLA; see [Primer 17](17_gpu_kernel_programming.md) and [Primer 20](20_rust_ml_candle_burn.md).

### 8.5 Beyond next-token prediction

- **Multimodal models:** vision/audio encoders project into the LLM token stream; unified models generate images/audio too (e.g. Janus separates understanding and generation pathways).
- **Agents and tool use:** models call search, code execution, databases, and other tools; evaluation moves from single answers to multi-step task success.
- **RAG (retrieval-augmented generation):** embed documents, retrieve top-k chunks, condition the LLM on them; reduces hallucination and lets knowledge update without retraining. Quality depends on chunking, embedding model, reranking, and faithfulness.
- **Alignment and safety:** preference optimization, constitutional AI, interpretability (probes, sparse autoencoders, circuits), red-teaming, jailbreak defenses, watermarking, evals for dangerous capabilities.
- **World models and RL:** model-based reinforcement learning, embodied agents, and generative environments.

### 8.6 Open research problems

Mixture-of-experts routing stability at scale; long-context recall vs compute; genuine reasoning vs pattern matching; sample-efficient RL for LLMs; trustworthy uncertainty and calibrated refusal; verifiable rewards for open-ended tasks; interpretability of internal computations; efficient on-device inference; data curation and copyright; adversarial robustness; evaluation that resists contamination and gaming.

---

## 9. Worked lab walkthrough

The Rust crate in [`labs/llm-ai-crash/`](../../labs/llm-ai-crash/src/lib.rs) is dependency-free so every stage runs in milliseconds:

```bash
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml
```

| Test | What it proves |
| :--- | :--- |
| `search::tests::*` | BFS shortest path, A* detours around walls, minimax takes wins/blocks threats |
| `perceptron::tests::learns_linearly_separable_gates` | update rule converges on AND/OR |
| `perceptron::tests::xor_is_not_linearly_separable` | accuracy ceiling of 3/4 on XOR |
| `mlp::tests::backprop_learns_xor` | backprop + SGD solves XOR (MSE < 0.02) |
| `ngram::tests::conditional_distributions_are_normalized` / `perplexity_*` | smoothing, perplexity, in-domain preference |
| `attention::tests::causal_mask_is_strictly_lower_triangular` | zero weight on future tokens |
| `transformer::tests::future_tokens_cannot_influence_earlier_logits` | end-to-end causality |
| `lora::tests::forward_matches_merged_weight` / `merge_then_unmerge_round_trips` | adapter math and inference merging |
| `alignment::tests::dpo_loss_*`, `group_advantages_*`, `ppo_clipping_*` | preference and RL objectives |
| `frontier::tests::*` | Chinchilla allocation, pass@k combinatorics, DDPM reverse step, majority vote |

Each module in the Labs view has a challenge and hints; good next steps: multi-head attention with KV cache, train the tiny GPT on a toy corpus, implement top-p sampling, add a Mamba/linear-attention block, or compare DPO vs GRPO on a toy bandit task.

---

## 10. Self-check questions

1. Why can't a perceptron learn XOR? What changes when you add a hidden layer?
2. Derive the gradient of softmax cross-entropy with respect to logits.
3. What is the difference between temperature, top-k, and top-p sampling?
4. Why does scaled dot-product attention divide by `sqrt(d_k)`?
5. Explain causal masking in training vs autoregressive decoding.
6. What is stored in the KV cache, and what determines its size?
7. Why does FlashAttention reduce memory from `O(N²)` to `O(N)` without changing the math?
8. Contrast MHA, GQA, MQA, and MLA on KV-cache size and quality.
9. What does RMSNorm compute, and why is pre-norm more stable at scale?
10. How does LoRA reduce trainable parameters? Why is `B` initialized to zero?
11. Compare RLHF/PPO, DPO, and GRPO. Which models/objectives does each require?
12. How does pass@k behave as `k` grows, and why report `(n, k)`?
13. Derive the compute-optimal allocation from the Chinchilla loss and `C = 6ND`.
14. What does the forward/reverse process of a diffusion model do? Why can DDIM sample faster?
15. What is speculative decoding, and how does rejection sampling preserve the target distribution?

---

## 11. Glossary and further reading

- **Token:** integer ID for a subword/byte chunk produced by a tokenizer.
- **Logits:** pre-softmax scores over the vocabulary.
- **Embedding:** learned dense vector representation.
- **Perplexity:** `exp(average negative log-likelihood)`.
- **Prefill / decode:** parallel prompt processing vs sequential token generation.
- **KV cache:** stored keys/values from previous tokens for autoregressive decoding.
- **LoRA / QLoRA:** low-rank / 4-bit-base parameter-efficient fine-tuning.
- **SFT:** supervised fine-tuning on instruction data.
- **RLHF / DPO / GRPO:** preference and reinforcement post-training methods.
- **MoE:** mixture-of-experts conditional computation.
- **Quantization:** representing weights/activations in fewer bits.
- **Speculative decoding:** draft-and-verify fast generation.
- **Scaling law:** power-law relation between loss and compute/data/parameters.
- **Test-time compute:** spending extra inference tokens/search to improve answers.

Read next: [Primer 18 — Frontier ML & LLM](18_frontier_ml_llm.md), [Primer 19 — DeepSeek Innovations](19_deepseek_innovations.md), [Primer 20 — Rust ML with Candle & Burn](20_rust_ml_candle_burn.md), [Primer 17 — GPU Kernel Programming](17_gpu_kernel_programming.md), and the offline [ml-labs](../../ml-labs/README.md). External classics: Vaswani et al. *Attention Is All You Need* (2017), Brown et al. *Language Models are Few-Shot Learners* (2020), Hoffmann et al. *Training Compute-Optimal Large Language Models* (2022), Ouyang et al. *InstructGPT* (2022), Rafailov et al. *DPO* (2023), Shao et al. *DeepSeekMath/GRPO* (2024), DeepSeek-AI *R1* (2025), Chen et al. *Evaluating LLMs Trained on Code* (pass@k, 2021), Ho et al. *DDPM* (2020).
