//! `ml-core-labs` — a dependency-free Rust playground for modern ML/LLM internals.
//!
//! Every module is deliberately small enough to read in one sitting and is backed
//! by unit tests. The same concepts reappear in the Candle and Burn crates under
//! [`ml-labs`](../../README.md), where tensors, autograd, and GPU backends take
//! over from the hand-written kernels here.
//!
//! | Module | What you build |
//! | :--- | :--- |
//! | [`autodiff`] | Scalar reverse-mode autograd and XOR MLP training |
//! | [`tensor`] | Dense matrix kernels (matmul, softmax, transpose) |
//! | [`nn`] | RMSNorm, LayerNorm, SiLU/SwiGLU, RoPE |
//! | [`attention`] | Naive causal attention vs tiled/online-softmax attention |
//! | [`mla`] | Multi-head Latent Attention: compression + matrix absorption |
//! | [`moe`] | Fine-grained MoE routing and auxiliary-loss-free bias balancing |
//! | [`grpo`] | Group Relative Policy Optimization objective components |
//! | [`speculative`] | Rejection-sampling speculative decoding (exact distribution) |
//! | [`sampling`] | Temperature, top-k, top-p sampling |
//! | [`quant`] | Per-group int8/int4 quantization and fused dequant GEMV |
//! | [`tokenizer`] | Character BPE train/encode/decode |
//! | [`kv_cache`] | Paged KV-cache allocator (PagedAttention-style) |
//! | [`sparse`] | Lightning-indexer top-k sparse attention |
//! | [`rng`] | Tiny deterministic xorshift RNG for tests and demos |

pub mod attention;
pub mod autodiff;
pub mod grpo;
pub mod kv_cache;
pub mod mla;
pub mod moe;
pub mod nn;
pub mod quant;
pub mod rng;
pub mod sampling;
pub mod sparse;
pub mod speculative;
pub mod tensor;
pub mod tokenizer;
