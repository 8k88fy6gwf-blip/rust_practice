# labs — Rust crash-course labs (AI/LLM & networking)

Offline, dependency-free Rust lab crates that accompany the crash-course primers:

- [Primer 21 — LLM & AI Crash Course](../catalogue/primers/21_llm_ai_crash_course.md)
- [Primer 22 — Networking Crash Course](../catalogue/primers/22_networking_crash_course.md)

Each crate is a **9-stage progressive project ladder**: every stage is a small,
self-contained module with its own tests, and later stages reuse concepts from
earlier ones until you reach the research frontier.

| Crate | Path | Offline? | What it is |
| :--- | :--- | :---: | :--- |
| `llm-ai-crash-lab` | [`llm-ai-crash/`](llm-ai-crash/) | yes (`std` only) | 9 modules: search, perceptron, MLP/backprop, bigram LM, causal attention, tiny GPT, LoRA, DPO/GRPO, scaling laws/pass@k/diffusion |
| `networking-crash-lab` | [`networking-crash/`](networking-crash/) | yes (`std` only) | 9 modules: varints/CIDR, checksums, IPv4/UDP/TCP headers, LPM routing, ARQ, TCP Reno/RTO, HTTP/1.1+HPACK, DNS compression, QUIC/BBR |

The dataset consumed by the web studio Labs view lives in
[`labs.json`](labs.json); the WASM core merges it with
[`ml-labs/labs.json`](../ml-labs/labs.json).

## Quick start

```bash
# AI/LLM ladder (all stages)
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml

# One stage at a time
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml perceptron
cargo test --offline --manifest-path labs/llm-ai-crash/Cargo.toml transformer

# Networking ladder (all stages)
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml

# One stage at a time
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml packet
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml congestion
```

## Suggested study order

1. Read the primer section for the stage.
2. Open the module and read the doc comment and test names before the bodies.
3. Run the stage tests to see the contract.
4. Re-implement the exercise from scratch or extend it using the challenge in
   the Labs view (each stage is listed there as its own lab card).
5. Only then move to the next stage.

### LLM & AI ladder

1. `search` — BFS, A* grid search, minimax + alpha-beta for tic-tac-toe.
2. `perceptron` — the learning rule, AND/OR, and why XOR fails.
3. `mlp` — forward pass, backpropagation, and SGD on XOR.
4. `ngram` — bigram MLE with smoothing, perplexity, temperature sampling.
5. `attention` — scaled dot-product attention with causal masking.
6. `transformer` — residual stream, RMSNorm, causal attention, SwiGLU, LM head.
7. `lora` — low-rank updates, merge/unmerge, trainable parameter counts.
8. `alignment` — cross-entropy, DPO loss/margin, GRPO group advantages, PPO clipping.
9. `frontier` — Chinchilla scaling allocation, pass@k, DDPM sampling, self-consistency.

### Networking ladder

1. `encoding` — IPv4 parsing, CIDR prefix matching, hex, LEB128 varints.
2. `checksum` — RFC 1071 internet checksum, CRC32, CRC32C.
3. `packet` — IPv4/UDP/TCP headers and pseudo-header checksums.
4. `routing` — longest-prefix-match trie and Dijkstra link-state shortest paths.
5. `reliability` — Go-Back-N ARQ simulation and selective-repeat receive buffer.
6. `congestion` — TCP Reno state machine and Jacobson/Karels RTT/RTO estimator.
7. `http` — HTTP/1.1 request parser, chunked encoding, HPACK static table + integers.
8. `dns` — DNS wire names, compression pointers and query packets.
9. `frontier` — QUIC packet-number reconstruction, BBR bandwidth/pacing model, rendezvous hashing.
