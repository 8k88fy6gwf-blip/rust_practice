# Primer 20: Rust ML with Candle & Burn — Tensors, Autograd, Models & GPUs

> A hands-on guide to the two most popular native Rust ML stacks: **Candle** (Hugging Face's minimal, inference-and-training tensor library with strong LLM tooling) and **Burn** (a modular deep-learning framework with pluggable backends, Autodiff, training utilities, and `no_std`/embedded support). You will build tensors, autograd, training loops, a tiny GPT, quantization, and custom GPU kernels without Python.

---

## 1. The Rust ML Landscape

| Crate | Role | Backends | Best for |
| :--- | :--- | :--- | :--- |
| **`candle-core` / `candle-nn` / `candle-transformers`** | Minimal tensor + nn library | CPU, CUDA, Metal, (MKL/Accelerate) | Running/porting LLMs, custom inference pipelines, lightweight training, low overhead |
| **`burn` (+ `burn-wgpu`, `burn-cuda`, `burn-ndarray`, `burn-autodiff`, `burn-train`, `cubecl`)** | Full DL framework | WGPU (Vulkan/Metal/DX12/WebGPU), CUDA, ROCm, NdArray (CPU), LibTorch, Candle | Training + inference, cross-platform portability, embedded/browser, custom CubeCL kernels |
| **`tch`** | Bindings to PyTorch C++ (LibTorch) | CPU/CUDA | Interop with existing PyTorch models, full operator coverage |
| `dfdx`, `luminal`, `burn-import` (ONNX) | Other native frameworks / compilers | CPU/GPU vary | Experimentation, compiler-style optimization, ONNX import |
| `tokenizers`, `safetensors`, `hf-hub`, `half` | Data & model formats | — | Tokenization, weight loading/saving, downloads, fp16/bf16 |
| `mistral.rs`, `llama-cpp-rs` | LLM serving runtimes | CPU/GPU | Production inference in Rust |

**Which should you learn first?**

- **Inference and model porting** -> Candle. Its API is small, close to PyTorch semantics, and `candle-transformers` has reference implementations of Llama, Mistral, Gemma, Phi, Qwen, DeepSeek-V2/V3, Whisper, Stable Diffusion, etc.
- **Training from scratch, multi-backend portability, embedded/WASM** -> Burn. It gives you `Module` derive, optimizer/trainer abstractions, and a backend trait so the same code runs on CPU, WGPU, CUDA, or even `no_std` microcontrollers (with NdArray or a lightweight backend).
- Many teams use **both**: Burn for training/experimentation and Candle for lean LLM inference.

> API note: Candle and Burn both iterate quickly. The snippets below reflect common 0.8/0.16-era APIs; if a method has been renamed in your version, check that version's docs/examples. The concepts transfer unchanged.

---

## 2. Candle Fundamentals

### 2.1 Setup

```toml
[dependencies]
candle-core = "0.8"
candle-nn = "0.8"
candle-transformers = "0.8"
# Enable GPU backends as needed:
# candle-core = { version = "0.8", features = ["cuda"] }
# candle-core = { version = "0.8", features = ["metal"] }
serde = { version = "1", features = ["derive"] }
anyhow = "1"
```

CPU + MKL/Accelerate is automatic where available; CUDA requires building with `--features cuda` and a matching CUDA toolkit; Metal on Apple Silicon uses `--features metal`.

### 2.2 Tensors, Shapes, Devices, Dtypes

```rust
use candle_core::{DType, Device, IndexOp, Result, Tensor};

fn main() -> Result<()> {
    let dev = Device::Cpu; // Device::new_cuda(0)? or Device::new_metal(0)? when enabled

    let a = Tensor::from_slice(&[1f32, 2., 3., 4., 5., 6.], (2, 3), &dev)?;
    let b = Tensor::from_slice(&[1f32, 0., 0., 1., 1., 0.], (3, 2), &dev)?;
    let c = a.matmul(&b)?; // [2, 2]
    println!("dims={:?} dtype={:?}", c.dims(), c.dtype());
    println!("c = {}", c);

    // Elementwise ops are method-chained; broadcasting follows numpy rules.
    let scale = Tensor::new(0.5f32, &dev)?.broadcast_as(c.shape())?;
    let d = (&c * &scale)?;
    let e = d.relu()?;
    let row0 = e.i(0)?; // indexing returns a tensor

    // Views/copies/conversions
    let flat = e.flatten_all()?;
    let vals: Vec<f32> = flat.to_vec1()?;
    println!("flat = {vals:?}");

    // Random tensors and dtypes
    let r = Tensor::randn(0f32, 1f32, (4, 4), &dev)?;
    let r16 = r.to_dtype(DType::F16)?; // or BF16, F64; CPU F16 support varies
    assert_eq!(r16.dims(), &[4, 4]);

    // Explicit operations module style (useful for custom kernels/ops)
    let z = candle_core::ops::softmax(&r, 1)?;
    println!("row0 softmax = {}", z.i(0)?);
    Ok(())
}
```

Key APIs:

- **Creation:** `Tensor::new(data, &dev)`, `from_slice`, `from_vec`, `zeros`, `ones`, `arange`, `randn`, `rand`, `full`, `from_iter`.
- **Shape:** `dims()`, `shape()`, `rank()`, `elem_count()`, `dtype()`, `device()`, `reshape`, `transpose`, `permute`, `squeeze`, `unsqueeze`, `broadcast_as`, `expand`, `contiguous`, `flatten_all`, `narrow`, `cat`/`Tensor::cat(&[&a,&b], dim)`.
- **Math:** `matmul` (supports broadcasting batched dims), `broadcast_add/sub/mul/div`, `add`, `sub`, `mul`, `div`, `affine`, `maximum`, `minimum`, `exp`, `log`, `sqrt`, `powf`, `relu`, `gelu`, `silu`, `softmax`, `log_softmax`, `sum`, `sum_all`, `mean`, `mean_all`, `max`, `argmax`, `to_scalar`, `to_vec1/2/3`, `to_dtype`.
- **Indexing:** `i(0)` for first dim, `narrow`, `slice`, `index_select`, `gather`, `scatter_add`.
- **Errors:** every fallible op returns `candle_core::Result<T>` (`Result<T, Error>`); shape mismatches give descriptive errors.

### 2.3 Autograd with `Var` and `backward`

Candle has two ways to train: use `Var` + `backward` manually, or use `candle_nn::VarMap`/`VarBuilder` with an optimizer.

```rust
use candle_core::{DType, Device, Result, Tensor, Var};

fn gradient_descent() -> Result<()> {
    let dev = Device::Cpu;
    // y = 3x + 2; learn w, b from data.
    let xs = Tensor::from_slice(&[0f32, 1., 2., 3.], (4, 1), &dev)?;
    let ys = Tensor::from_slice(&[2f32, 5., 8., 11.], (4, 1), &dev)?;

    let w = Var::from_tensor(&Tensor::zeros((1, 1), DType::F32, &dev)?)?;
    let b = Var::from_tensor(&Tensor::zeros((1,), DType::F32, &dev)?)?;

    let mut lr = 0.05f64;
    for step in 0..200 {
        let pred = xs.matmul(w.as_tensor())?.broadcast_add(b.as_tensor())?;
        let diff = (&pred - &ys)?;
        let loss = diff.sqr()?.mean_all()?;
        let grads = loss.backward()?;

        // Update outside autograd tracking with `detach`/in-place `set`.
        let gw = grads.get(&w).unwrap();
        let gb = grads.get(&b).unwrap();
        w.set(w.as_tensor().sub(&(&gw * lr)?)?)?;
        b.set(b.as_tensor().sub(&(&gb * lr)?)?)?;
        if step % 50 == 0 {
            println!("step {step}: loss={}", loss.to_scalar::<f32>()?);
        }
    }
    println!("w={} b={}", w.as_tensor(), b.as_tensor());
    Ok(())
}
```

Note: `Var::set` replaces the variable's tensor; for optimizers use `candle_nn::optim::AdamW` which tracks `Var`s and updates them via `backward_step(&loss)`.

### 2.4 `candle_nn`: Modules, Linear, LayerNorm, Losses, Optimizers

```rust
use candle_core::{DType, Device, Result, Tensor, D};
use candle_nn::{loss, linear, Linear, Module, Optimizer, ParamsAdamW, VarBuilder, VarMap};

#[derive(Debug)]
struct Mlp { fc1: Linear, fc2: Linear }

impl Mlp {
    fn new(in_dim: usize, hidden: usize, out_dim: usize, vs: VarBuilder) -> Result<Self> {
        Ok(Self {
            fc1: linear(in_dim, hidden, vs.pp("fc1"))?,
            fc2: linear(hidden, out_dim, vs.pp("fc2"))?,
        })
    }
}

impl Module for Mlp {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        let h = self.fc1.forward(x)?.relu()?;
        self.fc2.forward(&h)
    }
}

fn train() -> Result<()> {
    let dev = Device::Cpu;
    let varmap = VarMap::new();
    let vs = VarBuilder::from_varmap(&varmap, DType::F32, &dev);
    let model = Mlp::new(2, 32, 2, vs)?;

    // Toy XOR-like classification
    let x = Tensor::from_slice(&[0f32,0., 0.,1., 1.,0., 1.,1.], (4, 2), &dev)?;
    let y = Tensor::from_slice(&[0u32, 1, 1, 0], (4,), &dev)?;

    let mut opt = candle_nn::AdamW::new(
        varmap.all_vars(),
        ParamsAdamW { lr: 0.05, ..Default::default() },
    )?;
    for step in 0..500 {
        let logits = model.forward(&x)?;
        let loss = loss::cross_entropy(&logits, &y)?;
        opt.backward_step(&loss)?;
        if step % 100 == 0 {
            let pred = logits.argmax(D::Minus1)?.to_vec1::<u32>()?;
            println!("step {step}: loss={:.4} preds={pred:?}", loss.to_scalar::<f32>()?);
        }
    }

    varmap.save("mlp.safetensors")?; // VarMap::load for inference
    Ok(())
}
```

- `VarBuilder::from_varmap` registers every created `Var` for optimization and saving. `VarBuilder::zeros(DType, dev)` (or `from_tensors`) creates non-trainable/frozen weights, and `.pp("name")` scopes parameter names. `vs.get_with_hints(shape, "name", Init::KaimingNormal)` gives fine-grained init control (`Init::Const`, `Randn`, `KaimingUniform`, `KaimingNormal`, etc.).
- `candle_nn::ops::{softmax, log_softmax, sigmoid, silu, rms_norm, rope, ...}`; `candle_nn::loss::{cross_entropy, mse, nll}`; `candle_nn::optim::{SGD, AdamW, AdamWParams, ParamsAdamW}`.
- `Linear` applies to the last dimension, so batches of shape `[B, T, D]` work directly. `Embedding`, `LayerNorm`, `RmsNorm`, `GroupNorm`, `Conv1d/2d`, `Sequential` exist.
- Look at `candle-transformers` for complete model code: `models/llama.rs`, `models/qwen2.rs`, `models/deepseek2.rs`, etc. They show KV caches, RoPE, GQA/MLA, and safetensors loading.

### 2.5 Training Loop Anatomy (Candle)

```rust
for epoch in 0..epochs {
    for (xb, yb) in batches {
        let logits = model.forward(&xb)?;             // [B, T, V] or [B, V]
        let loss = loss::cross_entropy(&logits, &yb)?; // expects [B,V] + [B] targets or flattened
        opt.backward_step(&loss)?;                     // grads + AdamW update
    }
    // Evaluate on validation: no_grad? Candle uses `Tensor::detach` / `track_op(false)`;
    // VarMap vars are tracked by default when built with from_varmap.
}
```

Things to watch:

- Only tensors created through `Var` (or `VarBuilder::from_varmap`) get gradients. `VarMap::save`/`load` use safetensors; combine with `hf-hub` to download pretrained weights.
- `cross_entropy` expects logits and integer class targets; for next-token prediction flatten `[B*T, V]` and `[B*T]` (or use `candle_nn::loss::cross_entropy` on reshaped tensors).
- Use `loss.backward()` once per step; call `opt.backward_step` for simplicity. For gradient accumulation, call `backward()` on scaled losses and step every N batches.
- KV cache in generation: `candle-transformers` models provide `forward(&input_ids, &seqlen_offset, &mut cache)`; inference loops feed one token at a time with growing cache.
- Sampling: temperature, top-k, top-p implemented in `candle_transformers::generation::LogitsProcessor`.

### 2.6 Running a Pretrained LLM in Candle

```rust
use candle_core::{DType, Device};
use candle_transformers::models::llama::{Cache, Config, Llama, LlamaConfig};

// In practice: download config.json + tokenizer.json + model.safetensors via hf-hub,
// parse `Config::from_json` style config, build VarBuilder from safetensors with
// DType::F16/BF16, construct Llama, and run prefill + decode with a growing Cache.
// See candle-examples/src/llama.rs and quantized.rs for the complete flow.
```

`candle-examples` includes `llama`, `quantized` (GGUF), `llama_multiprocess`, `phi`, `mistral`, `gemma`, `qwen`, `deepseek` family, `whisper`, `stable-diffusion`, `yolo`, `mnist`, `bert`, and more — the fastest way to learn idiomatic Candle is to read and run those binaries.

---

## 3. Burn Fundamentals

### 3.1 Setup and Backends

```toml
[dependencies]
burn = { version = "0.16", features = ["train", "wgpu"] }  # or "ndarray", "cuda", "autodiff"
# Minimal: burn = { version = "0.16", features = ["ndarray"] }
```

```rust
use burn::backend::{Autodiff, NdArray, Wgpu};
use burn::prelude::*;

type TrainBackend = Autodiff<Wgpu>;   // or Autodiff<NdArray> for pure CPU tests
type InferenceBackend = Wgpu;         // no autograd overhead
```

Burn separates **backends** from **tensor code**: the same model and training loop compile against `NdArray` (portable CPU, including `no_std`+alloc), `Wgpu` (Vulkan/Metal/DX12/WebGPU including WASM), `Cuda`, `Rocm`, or `LibTorch`. `Autodiff<B>` wraps any backend to record gradients. `burn::tensor::Tensor<B, const D: usize>` is generic over backend and rank.

```rust
fn tensors<B: Backend>(device: &B::Device) {
    let a = Tensor::<B, 2>::from_floats([[1.0, 2.0], [3.0, 4.0]], device);
    let b = Tensor::<B, 2>::ones([2, 2], device);
    let c = a + b;
    let d = c.matmul(Tensor::<B, 2>::eye(2, device, c.dtype()));
    let mean = d.mean_dim(1); // reduction over dim 1, keeps dim by default
    println!("{:?}", mean.into_data()); // TensorData (blocking sync back to host)
    let _ = mean.reshape([2, 1]);
}
```

### 3.2 Modules with `#[derive(Module)]`

```rust
use burn::prelude::*;
use burn::nn::{Linear, LinearConfig, Relu};
use burn::nn::loss::{MseLoss, Reduction};

#[derive(Module, Debug)]
pub struct Mlp<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    activation: Relu,
}

impl<B: Backend> Mlp<B> {
    pub fn new(in_dim: usize, hidden: usize, out_dim: usize, device: &B::Device) -> Self {
        Self {
            fc1: LinearConfig::new(in_dim, hidden).init(device),
            fc2: LinearConfig::new(hidden, out_dim).init(device),
            activation: Relu::new(),
        }
    }
    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.fc1.forward(x);
        let x = self.activation.forward(x);
        self.fc2.forward(x)
    }
}
```

`#[derive(Module)]` generates parameter/buffer traversal, `.devices()`, `.to_device()`, `.num_params()`, record/save/load support, and visitor APIs used by autodiff and training. Submodules (`Linear`, `Embedding`, `LayerNorm`, custom `Mlp`) compose automatically. `#[derive(Config)]` creates builder/config types for hyperparameters and record serialization.

### 3.3 Training Loop with Autodiff

```rust
use burn::backend::{Autodiff, NdArray};
use burn::optim::{AdamWConfig, GradientsParams, Optimizer};
use burn::prelude::*;

type MyBackend = Autodiff<NdArray>;

fn train() {
    let device = Default::default(); // B::Device::default()
    let mut model = Mlp::<MyBackend>::new(2, 32, 2, &device);
    let mut optimizer = AdamWConfig::new().init();

    // TensorData -> Tensor; shapes [4, 2] and [4, 2] (MSE toy regression)
    let x = Tensor::<MyBackend, 2>::from_floats([[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]], &device);
    let y = Tensor::<MyBackend, 2>::from_floats([[0.0, 1.0], [1.0, 0.0], [1.0, 0.0], [0.0, 1.0]], &device);

    for epoch in 0..500 {
        let pred = model.forward(x.clone());
        let loss = MseLoss::new().forward(pred, y.clone(), Reduction::Mean);

        // Backward + parameter gradients keyed by module parameter id
        let grads = loss.backward();
        let grads = GradientsParams::from_grads(grads, &model);

        // Optimizer step consumes the model and returns the updated model
        model = optimizer.step(1e-3, model, grads);

        if epoch % 100 == 0 {
            println!("epoch {epoch}: loss={:?}", loss.into_scalar());
        }
    }
}
```

Key differences from Candle:

- **Explicit types:** `Tensor<B, D>` carries backend and rank; `Linear<B>` etc. are generic over backend.
- **Records & checkpoints:** `model.save_file("model", &device, &FullPrecisionSettings)` (or `NamedMpkFileRecorder`) and `Mlp::<B>::load_file` / `Module::load_record` restore parameters. `burn::record::HalfPrecisionSettings` saves bf16.
- **Optimizers** (`SgdConfig`, `AdamConfig`, `AdamWConfig`) are created from configs; `Optimizer::step(lr, model, grads)` returns the updated model (functional-ish). Learning-rate schedules are in `burn::lr_scheduler`.
- **Training utilities:** `burn-train` provides `LearnerBuilder`, metrics (`Accuracy`, `Loss`, custom `Metric`), checkpointing, and progress with `TrainOutput`. For small experiments the manual loop above is often clearer; for real training use `Learner` with a `Batcher` and `Dataset`.
- **Data:** `burn::data::dataset::{Dataset, InMemDataset, DataLoaderBuilder}`; `burn::data::dataloader::batcher::Batcher` maps items to tensors. `TensorData` interoperates with `ndarray` and `serde`.
- **Backends/features:** enable `wgpu`/`cuda`/`ndarray`/`train` features. `Wgpu` works in browsers via wasm (WebGPU). `burn-import` loads ONNX weights into Burn modules; `burn-remote`/`burn-server` enable remote backends.

### 3.4 Inference and Export

```rust
// Inference with no autodiff: build the same Mlp<Wgpu> and load a saved record.
let device = Default::default();
let model = Mlp::<Wgpu>::new(2, 32, 2, &device);
let record = model.clone().into_record(); // or load from file below
// model = model.load_record(record).no_grad();
let x = Tensor::<Wgpu, 2>::from_floats([[0.5, 0.5]], &device);
let out = model.forward(x).into_data();
```

Burn models implement `Module`; `no_grad()` disables autodiff tracking for inference (where available on the backend). For LLM-style generation, write a `generate` loop with a KV cache (Burn has community examples for tiny-gpt, transformers, Llama-like models) or use `burn`'s ONNX import for existing networks.

### 3.5 Custom GPU Kernels with CubeCL

Burn's CUDA/WGPU backends are built on **CubeCL**, which lets you write a kernel once in Rust and compile to CUDA, ROCm/HIP, Metal, SPIR-V/WGSL, or WebGPU:

```rust
use cubecl::prelude::*;

#[cube(launch)]
fn saxpy<F: Float>(a: &Tensor<F>, x: &Tensor<F>, y: &mut Tensor<F>, alpha: F) {
    let i = ABSOLUTE_POS;
    if i < a.len() {
        y[i] = alpha * x[i] + a[i];
    }
}

// Launch with a client/device; add the custom op to a backend or call via cubecl runtime.
```

`cubecl` handles workgroup sizing, shared memory, tensor layouts, and autotuning; Burn exposes `burn::tensor::ops::custom` / `burn-cubecl` for integrating custom operations with autodiff. For Candle, custom ops are done with `candle_core::CustomOp1/2/3` and CUDA kernels via `candle-kernels` (compiled with `nvcc` when the `cuda` feature is enabled).

---

## 4. Build a Tiny GPT in Candle (Complete Skeleton)

This is the canonical "understand transformers in Rust" project. The full runnable version is in `ml-labs/candle-lab`.

```rust
use candle_core::{DType, Device, IndexOp, Result, Tensor, D};
use candle_nn::{
    embedding, linear, ops::softmax, rms_norm, AdamW, Embedding, Linear, Module, ParamsAdamW,
    RmsNorm, VarBuilder, VarMap,
};

#[derive(Debug)]
struct Config {
    vocab: usize,
    dim: usize,
    n_layers: usize,
    n_heads: usize,
    hidden: usize,
    max_seq: usize,
}

#[derive(Debug)]
struct Attention {
    q_proj: Linear,
    k_proj: Linear,
    v_proj: Linear,
    o_proj: Linear,
    n_heads: usize,
    head_dim: usize,
    scale: f64,
}

impl Attention {
    fn new(cfg: &Config, vs: VarBuilder) -> Result<Self> {
        let head_dim = cfg.dim / cfg.n_heads;
        Ok(Self {
            q_proj: linear(cfg.dim, cfg.dim, vs.pp("q_proj"))?,
            k_proj: linear(cfg.dim, cfg.dim, vs.pp("k_proj"))?,
            v_proj: linear(cfg.dim, cfg.dim, vs.pp("v_proj"))?,
            o_proj: linear(cfg.dim, cfg.dim, vs.pp("o_proj"))?,
            n_heads: cfg.n_heads,
            head_dim,
            scale: 1.0 / (head_dim as f64).sqrt(),
        })
    }

    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        let (b, t, c) = (x.dim(0)?, x.dim(1)?, x.dim(2)?);
        let q = self.q_proj.forward(x)?.reshape((b, t, self.n_heads, self.head_dim))?.transpose(1, 2)?;
        let k = self.k_proj.forward(x)?.reshape((b, t, self.n_heads, self.head_dim))?.transpose(1, 2)?;
        let v = self.v_proj.forward(x)?.reshape((b, t, self.n_heads, self.head_dim))?.transpose(1, 2)?;

        // [b, h, t, t]
        let scores = q.matmul(&k.transpose(D::Minus1, D::Minus2)?.contiguous()?)?;
        let scores = (scores * self.scale)?;
        // causal mask: upper triangle above diagonal = -inf
        let mask = Tensor::tril2(t, DType::F32, x.device())?.eq(0.0)?; // true where masked
        let mask = mask.reshape((1, 1, t, t))?.broadcast_as(scores.shape())?;
        let neg_inf = Tensor::new(f32::NEG_INFINITY, x.device())?.broadcast_as(scores.shape())?;
        let scores = mask.where_cond(&neg_inf, &scores)?;
        let probs = softmax(&scores, D::Minus1)?;
        let out = probs.matmul(&v)?.transpose(1, 2)?.reshape((b, t, c))?;
        self.o_proj.forward(&out)
    }
}

#[derive(Debug)]
struct Block {
    norm1: RmsNorm,
    attn: Attention,
    norm2: RmsNorm,
    fc1: Linear,
    fc2: Linear,
}

impl Block {
    fn new(cfg: &Config, vs: VarBuilder) -> Result<Self> {
        Ok(Self {
            norm1: rms_norm(cfg.dim, 1e-5, vs.pp("norm1"))?,
            attn: Attention::new(cfg, vs.pp("attn"))?,
            norm2: rms_norm(cfg.dim, 1e-5, vs.pp("norm2"))?,
            fc1: linear(cfg.dim, cfg.hidden, vs.pp("fc1"))?,
            fc2: linear(cfg.hidden, cfg.dim, vs.pp("fc2"))?,
        })
    }
}

impl Module for Block {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        let h = self.norm1.forward(x)?;
        let x = (x + self.attn.forward(&h)?)?;
        let h = self.norm2.forward(&x)?;
        let h = self.fc1.forward(&h)?.silu()?;
        let h = self.fc2.forward(&h)?;
        x + h
    }
}

#[derive(Debug)]
struct TinyGpt {
    tok_emb: Embedding,
    blocks: Vec<Block>,
    norm_f: RmsNorm,
    lm_head: Linear,
    cfg: Config,
}

impl TinyGpt {
    fn new(cfg: Config, vs: VarBuilder) -> Result<Self> {
        let tok_emb = embedding(cfg.vocab, cfg.dim, vs.pp("tok_emb"))?;
        let blocks = (0..cfg.n_layers)
            .map(|i| Block::new(&cfg, vs.pp(format!("block_{i}"))))
            .collect::<Result<Vec<_>>>()?;
        let norm_f = rms_norm(cfg.dim, 1e-5, vs.pp("norm_f"))?;
        let lm_head = linear(cfg.dim, cfg.vocab, vs.pp("lm_head"))?; // or tie to tok_emb.embeddings()
        Ok(Self { tok_emb, blocks, norm_f, lm_head, cfg })
    }

    fn forward(&self, idx: &Tensor) -> Result<Tensor> {
        let (b, t) = (idx.dim(0)?, idx.dim(1)?);
        let mut x = self.tok_emb.forward(idx)?; // [b, t, dim] (sinusoidal/learned positions omitted for brevity)
        for block in &self.blocks { x = block.forward(&x)?; }
        let x = self.norm_f.forward(&x)?;
        let logits = self.lm_head.forward(&x)?; // [b, t, vocab]
        Ok(logits.reshape((b * t, self.cfg.vocab))?)
    }
}

fn training_step(model: &TinyGpt, opt: &mut AdamW, x: &Tensor, y: &Tensor) -> Result<f32> {
    let logits = model.forward(x)?;
    let y = y.flatten_all()?;
    let loss = candle_nn::loss::cross_entropy(&logits, &y)?;
    opt.backward_step(&loss)?;
    loss.to_scalar::<f32>()
}
```

Missing pieces to add yourself: positional embeddings/RoPE, weight tying, KV cache for generation, gradient clipping, batching, and sampling. Each is an exercise below and a step in the labs.

---

## 5. Quantized Inference & GGUF in Candle

Candle's `quantized` examples load GGUF models (Llama, Mistral, Qwen, Phi, etc.) and run on CPU/Metal/CUDA. Core concepts:

- `candle_core::quantized::{GgmlDType, QMatMul, QTensor}`: weights stored in Q4_0, Q4_K, Q6_K, Q8_0, etc.; `QMatMul::forward` dequantizes on the fly inside a GEMV/GEMM kernel.
- `candle_core::quantized::gguf_file::Content`: parse GGUF headers/tensors; `VarBuilder::from_gguf` builds model weights from the file.
- Memory-bandwidth bound decode: the kernel loads packed weights once per token; group-wise scales (`block_size` 32/256) let low bits approximate fp16 quality.
- Fusion matters: dequantize + matvec in registers; avoid materializing full fp32 weights.

For a learning project, implement a tiny quantized linear layer: pack int8 weights with per-row scales, write a Rust matvec (or wgpu kernel), and compare output error and speed against fp32.

---

## 6. Performance and Correctness for Rust ML

- **Pick the right backend:** WGPU is portable (including browser) and good for training small/medium models; CUDA is fastest on NVIDIA; CPU NdArray is fine for tests and tiny models. Profile before optimizing.
- **Dtypes:** BF16 is safer than FP16 for training (same exponent range as FP32); keep master weights/optimizer state in FP32; accumulate matmuls in FP32. GPU kernels for BF16/FP16 are much faster than FP32 on tensor cores; on CPU FP32 is usually fastest.
- **Batching and sequence layout:** `[B, T, D]` contiguous; avoid transposes inside loops (make `.contiguous()` where required); fuse ops when memory-bound.
- **Memory:** activation memory grows with `B*T*D*layers`; use gradient checkpointing, smaller batch with gradient accumulation, and `no_grad`/detached tensors for evaluation.
- **Compile times:** generic Burn code monomorphizes per backend; keep a small `type Backend` alias in a module so you can switch backends in one place. Candle compiles faster.
- **Correctness tests:** finite-difference gradient checks for custom ops, compare CPU vs GPU outputs with tolerances, test batch sizes 1 and >1, sequence lengths 1 and odd lengths, and NaN/Inf guards (logit clamping, softmax max subtraction).
- **Reproducibility:** seed RNGs, save model + tokenizer + config + git hash, log hyperparameters, and fix evaluation sets.

---

## 7. Project Ladder (with ML Labs)

The `ml-labs/` directory contains runnable Rust exercises and full Candle/Burn project skeletons. Recommended order:

1. **Tensor warm-up (Candle):** create/shape/broadcast/matmul tensors, move to WGPU if available, read values back; benchmark CPU vs GPU for sizes 128–2048.
2. **Micrograd / autograd:** implement a scalar reverse-mode autodiff graph in pure Rust, train a 2-layer MLP on XOR, then port to Candle `Var` and Burn `Autodiff`.
3. **MLP from scratch (Burn):** train a classifier on a synthetic dataset with `Learner`, checkpoint/load, and switch `NdArray` -> `Wgpu` with one type alias change.
4. **Tiny GPT (Candle):** train a character-level transformer on a small text corpus; implement RoPE, RMSNorm, SwiGLU, causal mask, sampling.
5. **KV-cache + generation:** add prefill/decode and measure tokens/s; implement top-k/top-p/temperature sampling.
6. **DeepSeek block (Candle or Burn):** reimplement MLA attention (compressed latent cache + RoPE split) and a fine-grained MoE FFN with a shared expert and bias balancing; compare parameter counts, cache size, and training loss with a dense baseline.
7. **Quantization (pure Rust + Candle):** implement per-group int8/int4 weight packing and fused dequant-GEMV; compare against fp32 for memory, error, and speed.
8. **GRPO toy (Burn):** reinforce a small character-level policy on a verifiable task (e.g., output a valid arithmetic expression); implement group advantages, clipping, and KL.
9. **Speculative decoding:** small draft model + target model; verify exactness and speedup.
10. **GPU kernel (wgpu/CubeCL):** tiled GEMM or fused softmax; integrate into a Candle custom op or Burn backend; benchmark roofline utilization.

---

## 8. Exercises

1. In Candle, create a `[2, 3]` and a `[3, 4]` tensor, matmul them, apply softmax along dim 1, and extract the first row as a `Vec<f32>`. Verify dimensions at every step.
2. Implement linear regression with `Var` and manual SGD; plot/print loss every 20 steps; verify recovered slope/intercept.
3. Build an `Mlp` with `VarBuilder` and `VarMap` in Candle, save to safetensors, reload in a fresh `VarMap`, and assert outputs match bit-for-bit/within 1e-6.
4. Write the same XOR MLP in Burn with `Autodiff<NdArray>`, save a record, reload, and run inference with `NdArray` (no autodiff). Switch to `Wgpu` if available and report loss parity.
5. Implement multi-head causal self-attention in Candle without using `candle_nn::ops::softmax` (implement stable softmax yourself) and verify against `softmax`.
6. Add RoPE to the Tiny GPT attention; verify that rotating Q and K with the same position leaves dot products invariant; test relative-position property.
7. Implement a KV cache in Tiny GPT; check that decode token-by-token matches a full-sequence forward pass (within float tolerance) for the same prompt.
8. Write a top-k + top-p + temperature sampler in Rust over logits; test edge cases (`k=1`, `p=0`, `p=1`, all `-inf` except one).
9. Quantize a `[256, 256]` weight matrix to int8 with per-row scales; compute `y = x Wᵀ` with dequantization fused into the dot product; compare error vs fp32 matmul and measure speed.
10. Implement a Burn `Metric` (e.g., token accuracy or perplexity) and wire it into a manual training loop; log epoch/step metrics.
11. Write a CubeCL or wgpu kernel for elementwise `silu(x) = x * sigmoid(x)` and test it against the CPU implementation.
12. Benchmark `candle` CPU vs `burn` NdArray on a 512×512 matmul and a small transformer forward pass; report GFLOP/s and where time is spent (use `cargo flamegraph`/`perf`).
