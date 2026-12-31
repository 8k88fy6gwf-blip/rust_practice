//! `llm-ai-crash-lab` — a dependency-free Rust crash course in AI and LLMs.
//!
//! The modules form a progressive ladder: start with classical search, build a
//! perceptron and a backprop-trained MLP, move to probabilistic language models,
//! attention and a tiny decoder-only transformer, then finish with the ideas used
//! by frontier labs (LoRA, DPO/GRPO alignment, scaling laws, pass@k, diffusion and
//! self-consistency).
//!
//! Companion primer: `catalogue/primers/21_llm_ai_crash_course.md`.
//!
//! | Stage | Module | What you build |
//! | :--- | :--- | :--- |
//! | 1 | [`search`] | BFS, A* grid search, tic-tac-toe minimax with alpha-beta |
//! | 2 | [`perceptron`] | Perceptron learning rule and linear separability |
//! | 3 | [`mlp`] | Backpropagation from scratch on XOR |
//! | 4 | [`ngram`] | Bigram language model, perplexity and sampling |
//! | 5 | [`attention`] | Scaled dot-product causal self-attention |
//! | 6 | [`transformer`] | Tiny GPT: embeddings, RMSNorm, causal attention, SwiGLU |
//! | 7 | [`lora`] | Low-rank adapters, merge/unmerge, parameter savings |
//! | 8 | [`alignment`] | Cross-entropy, DPO loss, GRPO advantages and PPO clipping |
//! | 9 | [`frontier`] | Scaling laws, pass@k, DDPM diffusion and majority voting |

pub mod alignment;
pub mod attention;
pub mod frontier;
pub mod lora;
pub mod mlp;
pub mod ngram;
pub mod perceptron;
pub mod search;
pub mod transformer;
