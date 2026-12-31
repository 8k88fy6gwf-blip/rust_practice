//! Candle lab: train a two-layer MLP on XOR with real tensors and an optimizer.
//!
//! Run with: `cargo run --release --manifest-path ml-labs/candle-lab/Cargo.toml`
//!
//! This mirrors `ml-labs/core-labs/src/autodiff.rs`, but delegates tensor storage,
//! broadcasting, and backpropagation to `candle-core` and modules/optimizers to
//! `candle-nn`. Grok the shapes here and you are ready for `candle-transformers`
//! (LLaMA / DeepSeek-style transformer stacks).

use anyhow::Result;
use candle_core::{DType, Device, Tensor};
use candle_nn::{linear, AdamW, Linear, Module, Optimizer, ParamsAdamW, VarBuilder, VarMap};

struct Mlp {
    fc1: Linear,
    fc2: Linear,
}

impl Mlp {
    fn new(vs: VarBuilder) -> Result<Self> {
        Ok(Self {
            fc1: linear(2, 8, vs.pp("fc1"))?,
            fc2: linear(8, 1, vs.pp("fc2"))?,
        })
    }
}

impl Module for Mlp {
    fn forward(&self, x: &Tensor) -> candle_core::Result<Tensor> {
        let h = self.fc1.forward(x)?.tanh()?;
        self.fc2.forward(&h)
    }
}

fn main() -> Result<()> {
    let device = Device::Cpu;
    let varmap = VarMap::new();
    let vs = VarBuilder::from_varmap(&varmap, DType::F32, &device);
    let model = Mlp::new(vs)?;

    // XOR inputs [4, 2] and targets [4, 1].
    let x = Tensor::from_slice(
        &[0.0f32, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0],
        (4, 2),
        &device,
    )?;
    let y = Tensor::from_slice(&[0.0f32, 1.0, 1.0, 0.0], (4, 1), &device)?;

    let params = ParamsAdamW {
        lr: 0.05,
        ..Default::default()
    };
    let mut opt = AdamW::new(varmap.all_vars(), params)?;

    for step in 0..800 {
        let pred = model.forward(&x)?;
        let loss = (pred - &y)?.sqr()?.mean_all()?;
        if step % 100 == 0 {
            println!("step {step:4}  mse = {:.6}", loss.to_scalar::<f32>()?);
        }
        opt.backward_step(&loss)?;
    }

    let pred = model.forward(&x)?.flatten_all()?;
    println!("predictions: {:?}", pred.to_vec1::<f32>()?);
    println!("targets:     [0.0, 1.0, 1.0, 0.0]");
    Ok(())
}
