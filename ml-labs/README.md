# ml-labs — Rust ML / LLM systems labs

Hands-on Rust labs that accompany primers [18 — Frontier ML & LLM](../catalogue/primers/18_frontier_ml_llm.md),
[19 — DeepSeek innovations](../catalogue/primers/19_deepseek_innovations.md), and
[20 — Rust ML with Candle & Burn](../catalogue/primers/20_rust_ml_candle_burn.md).

The labs are split so that the core mathematics is **100% offline and dependency-free**,
while framework labs show the same ideas in Candle and Burn when crates.io is reachable.

| Crate | Path | Offline? | What it is |
| :--- | :--- | :---: | :--- |
| `ml-core-labs` | [`core-labs/`](core-labs/) | ✅ yes (`std` only) | 14 modules, 45 unit tests: autograd, dense kernels, attention, MLA, MoE, GRPO, speculative decoding, sampling, quantization, BPE, paged KV cache, sparse attention |
| `ml-candle-lab` | [`candle-lab/`](candle-lab/) | ❌ needs network once | Candle XOR MLP with real tensors, `VarMap`, `AdamW` |
| `ml-burn-lab` | [`burn-lab/`](burn-lab/) | ❌ needs network once | Burn backend-generic XOR MLP (ndarray default, optional wgpu) |

## Quick start

```bash
# Everything core, offline, ~0.2s
cargo test --offline --manifest-path ml-labs/core-labs/Cargo.toml

# Framework labs (first build fetches crates from crates.io)
cargo run --release --manifest-path ml-labs/candle-lab/Cargo.toml
cargo run --release --manifest-path ml-labs/burn-lab/Cargo.toml
```

## Core module map

| Module | Lab | DeepSeek / systems link |
| :--- | :--- | :--- |
| `rng` | Deterministic xorshift64* | Reproducible research experiments |
| `tensor` | Row-major GEMM, tiled GEMM, softmax, LayerNorm | Cache tiling inside GPU/CPU matmul kernels |
| `autodiff` | Arena tape reverse-mode autograd + XOR MLP | The engine behind Candle/Burn/PyTorch |
| `nn` | RMSNorm, SiLU, SwiGLU, GELU, RoPE | Every modern transformer block |
| `attention` | Naive vs online-softmax tiled attention, KV bytes | FlashAttention, MLA, KV-cache budgeting |
| `mla` | Multi-head Latent Attention compression + matrix absorption | DeepSeek-V2/V3/R1 93.3% KV-cache cut |
| `moe` | Fine-grained top-k routing, bias-only load balance | DeepSeekMoE aux-loss-free balancing |
| `grpo` | Group-normalized advantages, PPO clip, k3 KL | DeepSeek-R1-Zero and R1 RL recipe |
| `speculative` | Exact rejection-sampling decoding | DeepSeek-V3 MTP inference speedup |
| `sampling` | Temperature, top-k, top-p | Decoding strategies |
| `quant` | Per-group int8/int4 quant + fused dequant GEMV | FP8, W4A16, KV-cache compression |
| `tokenizer` | Byte/char BPE train/encode/decode | Tokenizer-aware systems work |
| `kv_cache` | Paged block allocator + fragmentation metric | vLLM PagedAttention |
| `sparse` | Lightning-indexer top-k sparse attention | DeepSeek Sparse Attention (DSA) |

Each module contains a `#[cfg(test)]` suite that doubles as executable specification.
Annotated exercise prompts and run commands for every lab live in
[`labs.json`](labs.json), which the Web Studio **Labs** view embeds and renders.

## Suggested study path

1. **Foundations:** `rng` → `tensor` → `autodiff` → `nn`
2. **Attention systems:** `attention` → `kv_cache` → `mla` → `sparse`
3. **DeepSeek recipes:** `moe` → `grpo` → `speculative` → `quant`
4. **Framework port:** `candle-lab` then `burn-lab`, then re-implement one core module with real tensors
