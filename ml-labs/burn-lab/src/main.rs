//! Burn lab: a backend-generic MLP trained on XOR.
//!
//! CPU:  `cargo run --release --manifest-path ml-labs/burn-lab/Cargo.toml`
//! GPU:  `cargo run --release --manifest-path ml-labs/burn-lab/Cargo.toml --features wgpu`
//!       (switch the backend alias below to `burn::backend::Wgpu`)
//!
//! The same `Model<B: Backend>` code runs unchanged on `NdArray`, `Wgpu`, `Cuda`, or
//! `Candle` backends. That portability is the point of Burn.

use burn::backend::ndarray::NdArray;
use burn::backend::Autodiff;
use burn::module::Module;
use burn::nn::{Linear, LinearConfig};
use burn::optim::{AdamConfig, GradientsParams, Optimizer};
use burn::prelude::*;

type TrainingBackend = Autodiff<NdArray<f32>>;

#[derive(Module, Debug)]
struct Mlp<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
}

impl<B: Backend> Mlp<B> {
    fn new(device: &B::Device) -> Self {
        Self {
            fc1: LinearConfig::new(2, 8).init(device),
            fc2: LinearConfig::new(8, 1).init(device),
        }
    }

    fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let h = self.fc1.forward(x).tanh();
        self.fc2.forward(h)
    }
}

fn main() {
    let device = Default::default();
    let mut model = Mlp::<TrainingBackend>::new(&device);
    let mut optim = AdamConfig::new().init::<TrainingBackend, Mlp<TrainingBackend>>();

    let x: Tensor<TrainingBackend, 2> = Tensor::from_floats(
        [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]],
        &device,
    );
    let y: Tensor<TrainingBackend, 2> =
        Tensor::from_floats([[0.0], [1.0], [1.0], [0.0]], &device);

    for step in 0..1500 {
        let pred = model.forward(x.clone());
        let loss = (pred - y.clone()).powf_scalar(2.0).mean();

        if step % 200 == 0 {
            let l = loss.clone().into_scalar();
            println!("step {step:4}  mse = {l:.6}");
        }

        let grads = loss.backward();
        let grads = GradientsParams::from_grads(grads, &model);
        model = optim.step(0.05, model, grads);
    }

    let preds = model.forward(x).into_data().to_vec::<f32>().unwrap();
    println!("predictions: {preds:?}");
    println!("targets:     [0.0, 1.0, 1.0, 0.0]");
}
