# AI & LLM Crash Course — Active Recall Q&A Bank

From classical search and the perceptron through backprop, n-gram LMs, attention, a tiny GPT, LoRA, DPO/GRPO, scaling laws, pass@k and diffusion. Use with primer 21 and `labs/llm-ai-crash`.

<details><summary>Define AI, machine learning, deep learning, LLMs, and generative AI, and distinguish them.</summary>
AI is the broad goal of building systems that perceive and act to achieve goals (search, rules, learned models). ML is the subset where a model's parameters are fit to data, improving at task T under performance measure P with experience E. Deep learning is ML using multi-layer neural networks trained by backpropagation/SGD. An LLM is a large autoregressive neural network trained to predict the next token, typically a decoder-only transformer. Generative AI produces samples (text, images, audio, code, actions); LLMs, diffusion models, and multimodal models are families within it. Hierarchy: AI ⊃ ML ⊃ DL ⊃ transformers ⊃ LLMs.
</details>

<details><summary>Contrast supervised, unsupervised, self-supervised, and reinforcement learning.</summary>
Supervised learning trains on labeled pairs (x, y) to predict y (classification, regression). Unsupervised learning finds structure in unlabeled x (clustering, PCA, density estimation). Self-supervised learning constructs labels from the data itself — next-token prediction for GPT, masked-token prediction for BERT, or contrastive views — enabling internet-scale training without human labeling. Reinforcement learning learns a policy from reward signals through interaction (games, robotics, RLHF/GRPO), optimizing expected return rather than a per-example target.
</details>

<details><summary>How does breadth-first search find a shortest path, and what are its complexity and memory costs?</summary>
BFS explores states in increasing distance from the start using a FIFO queue. On first discovery of a node it records the predecessor (`parent[next] = current`), and when the goal is dequeued it reconstructs the path by walking parents backwards and reversing. In an unweighted graph it finds the minimum number of edges; time is O(V + E) and memory is O(V) for visited/parent/queue. It is complete on finite graphs but can use much more memory than DFS on deep trees, and on weighted graphs it is not cost-optimal (use Dijkstra/A*).
</details>

<details><summary>Explain A*, the roles of g(n) and h(n), and the admissibility and consistency conditions.</summary>
A* is best-first search on f(n) = g(n) + h(n), where g(n) is the exact cost from start to n and h(n) estimates remaining cost to the goal. With an admissible heuristic (never overestimates true remaining cost), A* is guaranteed to return an optimal path. If h is additionally consistent (h(u) ≤ cost(u,v) + h(v) for every edge, and h(goal) = 0), then f never decreases along a path and each node need only be expanded once when popped. Manhattan distance is admissible/consistent for 4-connected unit-cost grids; Euclidean is admissible for 8-connected grids; zero heuristic reduces A* to uniform-cost/Dijkstra.
</details>

<details><summary>Explain minimax and alpha-beta pruning, including the complexity improvement.</summary>
Minimax computes a game tree's value by backward induction: terminal states have utility; MAX nodes take max over children; MIN nodes take min. Alpha-beta carries two bounds down the tree: α = best value MAX can already guarantee on the path, β = best value MIN can guarantee. If at a MIN node value ≤ α, MAX would avoid this path, so prune; if at a MAX node value ≥ β, MIN would avoid it, so prune. With optimal move ordering, pruning reduces the search from O(b^d) to O(b^(d/2)), roughly doubling the reachable depth. The lab also scores faster wins higher (e.g., 100 − moves), which preserves preferences among wins.
</details>

<details><summary>State the perceptron learning rule. Why does it converge, and why can it not learn XOR?</summary>
Prediction ŷ = step(w·x + b) with step 1 when z ≥ 0 else 0 (or ±1 labels analogously). Update only on a mistake: w ← w + η(y − ŷ)x and b ← b + η(y − ŷ). The perceptron convergence theorem guarantees finite convergence when the data is linearly separable (with margin) and η is small enough. XOR is not linearly separable: no single line can place (0,0) and (1,1) on one side and (0,1), (1,0) on the other. Empirically the best a perceptron reaches is 3/4 accuracy, which the lab tests; adding a hidden layer (an MLP) makes XOR learnable.
</details>

<details><summary>Compare batch gradient descent, SGD, mini-batch SGD, and momentum.</summary>
Batch GD uses the full dataset gradient per step: deterministic but expensive. SGD uses one sample, giving noisy but cheap updates; mini-batch averages a small batch (32–4096) to balance variance, hardware efficiency, and throughput. Update: θ ← θ − η ∇L. Momentum accumulates velocity v ← μv + g, θ ← θ − ηv (typically μ = 0.9), smoothing noise and accelerating along consistent directions while damping oscillation. Nesterov momentum evaluates the gradient at the look-ahead point. Learning-rate schedules (warmup + linear/cosine decay) and gradient clipping (e.g., global norm 1.0) are standard for stable training.
</details>

<details><summary>Describe Adam/AdamW and typical LLM optimizer hyperparameters.</summary>
Adam keeps exponential moving averages of the gradient (m_t, first moment) and squared gradient (v_t, second moment), bias-corrects them, and updates θ ← θ − η · m̂_t / (sqrt(v̂_t) + ε). AdamW decouples weight decay from the gradient update (θ ← θ − η·wd·θ separately and excludes biases/norms from decay), which generalizes better for transformers. Typical LLM settings: β1 = 0.9, β2 = 0.95 (or 0.999), ε = 1e-8, peak LR ~1e-4–3e-4 with warmup and cosine decay to ~10%, weight decay 0.1, global grad-norm clip 1.0, mixed-precision (bf16/fp8) master weights in fp32.
</details>

<details><summary>Derive backpropagation for a 2-layer MLP with tanh hidden and sigmoid output under MSE loss.</summary>
Forward: h_j = tanh(Σ_i W1[j,i] x_i + b1_j); z = Σ_j w2_j h_j + b2; ŷ = σ(z); L = ½(ŷ − y)². Output gradient: dz = dL/dz = (ŷ − y)·ŷ(1 − ŷ). Output weights: dw2_j = dz·h_j, db2 = dz. Hidden pre-activation: dL/dh_j = dz·w2_j, and dhpre_j = dL/dh_j·(1 − h_j²). First layer: dW1[j,i] = dhpre_j·x_i, db1_j = dhpre_j. Accumulate over the batch and update θ ← θ − η∇L. During the update compute dhpre using old w2 before modifying w2. The lab checks one analytic gradient against finite differences (f(w+ε)−f(w−ε))/(2ε).
</details>

<details><summary>Derive the gradient of softmax cross-entropy with respect to logits.</summary>
Softmax: p_i = exp(z_i)/Σ_j exp(z_j). Cross-entropy loss for target t: L = −log p_t = −z_t + log Σ_j exp(z_j). Differentiating: ∂L/∂z_i = −1[i=t] + exp(z_i)/Σ_j exp(z_j) = p_i − 1[i=t]. So the gradient is predicted probability minus the one-hot target — simple and numerically stable when computed via log-softmax (subtract max logit before exponentiating). This is why nearly every classifier and language model pairs softmax with cross-entropy.
</details>

<details><summary>Explain underfitting, overfitting, regularization, and key evaluation metrics.</summary>
Underfitting: high train and validation error (model too simple, under-trained, LR too small/large). Overfitting: low train error but high validation error (memorization). Regularizers: weight decay, dropout, data augmentation, early stopping, label smoothing, smaller capacity, more data. Track train/validation/test splits; never tune on the test set. Metrics: accuracy (imbalanced data hides failures), precision/recall/F1, ROC-AUC, calibration, confusion matrix; for generation: loss/perplexity, exact match, pass@k, BLEU/ROUGE, task verifiers, human/model preference. Distribution shift and data leakage are common causes of offline-to-production failure.
</details>

<details><summary>Write the bigram language model formula and explain Laplace smoothing.</summary>
By the chain rule P(w_1…w_T) = Π_t P(w_t | history_t). A bigram model conditions only on the previous token: P(w_t | w_{t−1}) = count(w_{t−1}, w_t) / count(w_{t−1}). Unseen pairs get probability zero, which makes whole sentences zero and perplexity infinite. Add-one (Laplace) smoothing: P(w_t | w_{t−1}) = (count(w_{t−1}, w_t) + 1) / (count(w_{t−1}) + V), where V is vocabulary size; this guarantees every transition is positive and rows sum to 1. Better smoothing: add-k, interpolated/backoff n-grams, Kneser–Ney. N-grams suffer curse of dimensionality for larger n.
</details>

<details><summary>Define perplexity and interpret its value.</summary>
For a token sequence of length N with model probabilities p_t under the true tokens, PPL = exp(−(1/N) Σ_t log p_t) = P(sequence)^(−1/N), the geometric mean inverse probability per token — effectively the average branching factor of the model's predictive distribution. Lower is better; a uniform model over vocabulary size V has PPL = V; an in-domain bigram model might be in the hundreds; modern LLMs reach low single digits on well-modeled text. Comparing perplexities is only meaningful with the same tokenizer and evaluation text.
</details>

<details><summary>Explain greedy, temperature, top-k, and top-p decoding.</summary>
Given logits z over the vocabulary: greedy decoding picks argmax z (temperature → 0), deterministic but prone to repetition and dullness. Temperature T divides logits before softmax: p_i ∝ exp(z_i / T); T < 1 sharpens (more deterministic), T > 1 flattens (more diverse/risky). Top-k keeps only the k highest-probability tokens and renormalizes. Top-p (nucleus) keeps the smallest set of tokens whose cumulative probability reaches p (e.g., 0.9) and renormalizes; it adapts the candidate set to the distribution's shape. Repetition penalties, min-p, and beam search are further variants. Always handle the degenerate zero-sum edge case.
</details>

<details><summary>Why do LLMs use subword tokenization? Compare BPE, WordPiece, and byte-level BPE, and explain embeddings + LM head.</summary>
A tokenizer maps text to integer IDs. Word-level vocabularies explode and choke on rare/OOV words; character-level sequences grow long. Subword schemes balance both: frequent words stay one token, rare words split into meaningful pieces, and any Unicode text is representable. BPE repeatedly merges the most frequent adjacent pair starting from bytes/characters; WordPiece merges by likelihood gain; Unigram prunes a candidate vocabulary probabilistically; byte-level BPE starts from raw bytes for robustness. Each token ID indexes a learned embedding e_tok ∈ R^d, and the final hidden state h_t ∈ R^d is multiplied by the LM head W_out ∈ R^{V×d} to produce logits. Many models tie W_out = Eᵀ to save parameters. Chat templates, special tokens, and whitespace handling are part of correctness.
</details>

<details><summary>Write the scaled dot-product attention formula and explain the role of each part.</summary>
Attention(Q, K, V) = softmax(Q Kᵀ / sqrt(d_k)) V, with Q ∈ R^{N×d_k}, K ∈ R^{N×d_k}, V ∈ R^{N×d_v}. QKᵀ[i,j] scores similarity between query i and key j. Dividing by sqrt(d_k) keeps the score variance near 1 regardless of head dimension, preventing softmax saturation and vanishing gradients. Row-wise softmax (subtract row max for numerical stability) turns scores into a probability distribution over keys. Multiplying by V produces a weighted average of value vectors. With causal masking, scores for j > i are set to −∞ before softmax so they get exactly zero weight, enabling parallel training that matches autoregressive inference.
</details>

<details><summary>Why does causal masking matter, and how does it differ between training and inference?</summary>
In training, the entire sequence is fed at once and the model predicts every next token in parallel. Without a causal mask, position i would see future tokens and trivially cheat, yielding useless generative behavior. Setting score[i,j] = −∞ for j > i makes each position depend only on positions ≤ i. In autoregressive inference, tokens are generated one at a time, so later tokens do not exist yet; training-time masking makes the parallel forward pass mathematically match this sequential process (teacher forcing). A causality test changes a later token and verifies earlier logits are bit-for-bit unchanged, as in the transformer lab.
</details>

<details><summary>Explain multi-head attention, GQA, MQA, and (briefly) MoE in one line each.</summary>
Multi-head attention runs H heads in parallel on projected d_k = d/H subspaces: head_h = Attention(XW_Q^h, XW_K^h, XW_V^h), then concatenates and projects with W_O. Different heads capture different relations (adjacent tokens, syntax, copying/induction heads, long-range retrieval). GQA (grouped-query attention) shares each K/V head across a group of query heads, shrinking the KV cache by the group ratio; MQA (multi-query attention) shares a single K/V head across all queries. MLA (DeepSeek) instead compresses K/V into a low-rank latent plus a small decoupled RoPE key. Mixture-of-Experts (MoE) replaces each FFN with E expert FFNs and routes each token to top-k of them, increasing total parameters without proportionally increasing FLOPs per token.
</details>

<details><summary>Compare positional encodings: learned absolute, sinusoidal, RoPE, and ALiBi.</summary>
Attention is permutation-equivariant, so order must be injected. Learned absolute positions add an embedding per index (GPT-2); simple but extrapolation beyond trained length is poor. Sinusoidal encodings add fixed sin/cos functions of position and dimension (original transformer); parameter-free and theoretically extrapolable but still weak in practice. RoPE rotates query/key pairs by an angle proportional to position so q_mᵀ k_n depends on relative offset m − n; it is the modern default and can be extended with frequency scaling (NTK-aware, YaRN, LongRoPE). ALiBi adds a distance-proportional bias to attention scores, favoring nearby tokens. All of these improve long-context behavior only within limits of training data and architecture.
</details>

<details><summary>List the components of a modern decoder-only transformer block and explain RMSNorm, pre-norm, and SwiGLU.</summary>
A block applies x = x + Attention(RMSNorm(x)) followed by x = x + MLP(RMSNorm(x)); a final norm precedes the LM head. The residual stream gives gradients a direct path and lets layers refine a shared representation. RMSNorm computes x / sqrt(mean(x²) + ε) · γ (no mean subtraction or bias), cheaper than LayerNorm and standard in Llama/DeepSeek/Qwen. Pre-norm puts normalization inside the residual branch, which trains more stably at scale than post-norm. SwiGLU MLP: W_down( SiLU(W_gate x) ⊙ (W_up x) ), where SiLU(x) = x·σ(x); hidden size is typically ~8/3·d to keep parameter count comparable to a 4d GELU MLP. Each block also has positional handling (e.g., RoPE in attention).
</details>

<details><summary>Contrast prefill and decode, and derive the KV-cache size.</summary>
Prefill processes all prompt tokens in parallel through large GEMMs (compute-bound) and stores K/V for every layer and position. Decode generates one token per step, attending over the cached K/V with a single query vector (memory-bandwidth-bound). The cache holds 2 (K and V) × layers × positions × H_kv × d_head × bytes. Example: 32 layers, 32 KV heads, d_head = 128, 4096 tokens, fp16 → 2·32·4096·32·128·2 ≈ 34 GB; with GQA at 8 KV heads, ≈ 8.6 GB. Batch size and context multiply this, which is why GQA, MLA, paged KV caches (vLLM), and KV quantization are crucial for serving.
</details>

<details><summary>How does FlashAttention work, and why is it faster despite the same FLOPs?</summary>
Standard attention materializes the N×N score matrix in HBM (memory reads/writes O(N²)), and attention is often memory-bandwidth-bound rather than compute-bound. FlashAttention tiles Q, K, V into blocks that fit in on-chip SRAM and computes each output block with online softmax: maintain running max m, running sum ℓ, and rescaled output accumulator O; update with new tiles using exp(score − m_new) and rescale old sums/output by exp(m_old − m_new). This yields exact attention without ever writing the N×N matrix to HBM, cutting memory from O(N²) to O(N) and reducing HBM traffic, giving 2–4×+ wall-clock speedups and enabling much longer contexts. FlashAttention-2 redistributes work across warps/threads; FlashAttention-3 uses Hopper async copies, TMA, and warp specialization (FP8 variants exist).
</details>

<details><summary>Explain LoRA: the math, why B is zero-initialized, parameter savings, merging, and QLoRA.</summary>
LoRA freezes the pretrained weight W ∈ R^{d_out×d_in} and learns ΔW = (α/r) B A with A ∈ R^{r×d_in}, B ∈ R^{d_out×r}, r ≪ min(d_in, d_out). A is randomly initialized, B starts at zero so ΔW = 0 at step 0 (training starts exactly from the base model), and α/r scales the update. Trainable parameters: r(d_in + d_out) instead of d_in·d_out — e.g., 4096×4096 with r = 8: 65,536 vs 16.7M (~256× fewer). Forward: Wx + (α/r)B(Ax), which equals multiplying by the merged W + ΔW. At inference, merge into the base weight for zero extra latency, or keep adapters separate and swap them per task; unmerge recovers W. QLoRA stores the frozen base in 4-bit NF4 with double quantization and paged optimizers, training adapters in bf16 to fine-tune large models on one GPU.
</details>

<details><summary>Describe RLHF with PPO and the PPO clipped surrogate objective.</summary>
RLHF trains a reward model r(x, y) from human pairwise preferences, then optimizes the policy to maximize E[r] − β·KL(π || π_ref) so it gains reward without drifting far from the SFT reference model. PPO optimizes the clipped probability ratio ρ_t = πθ(a_t|s_t)/π_old(a_t|s_t): L_clip = min(ρ_t Â_t, clip(ρ_t, 1−ε, 1+ε) Â_t), typically ε = 0.1–0.2; the min is pessimistic — positive advantages are capped when ρ grows, and negative advantages keep the larger penalty when ρ increases. Â_t comes from GAE using a learned value/critic network. RLHF-PPO needs policy, critic, reward, and reference models in memory, is unstable and compute-heavy, and can reward-hack the reward model.
</details>

<details><summary>Compare DPO and GRPO, including their objectives and when each is used.</summary>
DPO eliminates the reward model and RL loop using paired preferences (y_w chosen, y_l rejected): z = β·[(log πθ(y_w|x) − log πθ(y_l|x)) − (log πref(y_w|x) − log πref(y_l|x))], L_DPO = −ln σ(z) = softplus(−z). At πθ = πref the loss is ln 2; increasing the policy's margin over the rejected response reduces it. DPO only needs policy + reference log-probs (can be precomputed), is stable and simple, but offline data can drift off-policy. GRPO (used in DeepSeekMath/R1) removes the critic: for each prompt sample G outputs, score them with a verifier reward, normalize within the group Â_i = (r_i − mean r)/(std r + ε) (zero when all equal), then maximize the PPO-clipped surrogate with Â_i minus a β-scaled per-token KL (e.g., k3 estimator exp(r) − r − 1, r = log πref − log πθ). GRPO suits verifiable-reward reasoning tasks (math, code, format) and needs no value network; DPO suits static preference datasets.
</details>

<details><summary>State Chinchilla scaling laws, derive the compute-optimal allocation, and explain why labs overtrain.</summary>
Loss follows L(N, D) = E + A/N^α + B/D^β (Hoffmann et al. 2022 fit: E ≈ 1.69, A ≈ 406.4, B ≈ 410.7, α ≈ 0.34, β ≈ 0.28), and training compute for a dense model is C ≈ 6ND. Minimizing the N and D terms subject to 6ND = C sets marginal returns equal: αA/N^α = βB/D^β. Solving gives N* = (αA/(βB))^{1/(α+β)} · (C/6)^{β/(α+β)} and D* = C/(6N*). With these constants, parameters and data scale nearly symmetrically (~20 tokens per parameter around that regime, growing as C^0.5). Production models are often deliberately overtrained (far more than 20 tokens/param) because inference cost dominates lifetime spending: a smaller model trained longer is cheaper to serve. Scaling laws forecast loss before a run but do not directly predict reasoning emergence or benchmark performance.
</details>

<details><summary>Define pass@k, explain how to compute it stably, and describe self-consistency / test-time compute.</summary>
For n samples per problem with c correct, the unbiased estimator of the probability that at least one of the first k samples is correct is pass@k = 1 − C(n−c, k)/C(n, k). Compute it as a product 1 − Π_{i=0}^{k−1} (n−c−i)/(n−i) to avoid huge binomial coefficients; if n−c < k it is 1, if c = 0 it is 0. pass@1 is single-attempt accuracy, pass@k measures coverage with exploration and increases with k, so always report (n, k). Self-consistency samples multiple reasoning chains and takes the majority answer (ties deterministic), raising accuracy with test-time compute; best-of-n uses a verifier or reward model to pick a candidate. Verifiable RL (GRPO on math/code) plus longer chains of thought and distillation drives modern reasoning models; caveats are cost, reward hacking, overthinking, and unfaithful explanations.
</details>

<details><summary>Explain diffusion models: forward process, reverse step, training loss, and DDIM/latent/flow variants.</summary>
Given a variance schedule β_1…β_T, α_t = 1 − β_t, and ᾱ_t = Π_{s≤t} α_s, the forward process gradually adds Gaussian noise: q(x_t | x_0) = N(sqrt(ᾱ_t)·x_0, (1 − ᾱ_t)I), so x_t = sqrt(ᾱ_t)·x_0 + sqrt(1 − ᾱ_t)·ε. A network ε̂_θ(x_t, t) is trained to predict ε with loss ||ε − ε̂_θ(x_t, t)||². Sampling reverses the chain: the DDPM posterior mean is (x_t − (β_t/sqrt(1 − ᾱ_t))·ε̂)/sqrt(α_t), plus σ_t z noise; at t = 0 the reverse mean with true noise recovers x_0 exactly (the lab tests this). DDIM uses a deterministic, non-Markovian reverse process with fewer sampling steps; latent diffusion runs the process in a VAE-compressed latent space (Stable Diffusion); flow matching / rectified flow learns straighter velocity fields for fast sampling. Hybrid autoregressive + diffusion models are active for multimodal generation.
</details>
