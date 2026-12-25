//! Project 117: Photonic & Analog In-Memory Compute Graph Compiler
//!
//! Pure-`std` symmetric DAC/ADC quantization, noisy resistive-crossbar matvec
//! simulation, and accuracy/SNR error analysis.

/// Uniform symmetric signed quantization parameters for `bits`-bit precision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuantParams {
    pub bits: u8,
    pub max_abs: f64,
}

impl QuantParams {
    /// Maximum integer magnitude `2^(bits - 1) - 1`.
    pub fn qmax(&self) -> i64 {
        assert!((2..=32).contains(&self.bits), "bits must be in 2..=32");
        (1i64 << (self.bits - 1)) - 1
    }

    /// Quantization step size `max_abs / qmax`.
    pub fn scale(&self) -> f64 {
        if self.max_abs == 0.0 {
            1.0
        } else {
            self.max_abs / self.qmax() as f64
        }
    }
}

/// Summary error metrics comparing noisy analog output against FP64 reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossbarStats {
    pub max_error: f64,
    pub rmse: f64,
    pub snr_db: f64,
}

/// Quantizes a floating-point scalar to `[-qmax, qmax]`.
pub fn quantize_scalar(x: f64, params: &QuantParams) -> i64 {
    let qmax = params.qmax();
    let scaled = (x / params.scale()).round() as i64;
    scaled.clamp(-qmax, qmax)
}

/// Reconstructs an approximate floating-point scalar from a quantized integer.
pub fn dequantize_scalar(q: i64, params: &QuantParams) -> f64 {
    q as f64 * params.scale()
}

/// Quantizes a row-major weight matrix using a single symmetric scale factor.
pub fn quantize_matrix(mat: &[Vec<f64>], bits: u8) -> (Vec<Vec<i64>>, QuantParams) {
    let max_abs = mat
        .iter()
        .flat_map(|row| row.iter())
        .fold(0.0f64, |m, &v| m.max(v.abs()));
    let params = QuantParams { bits, max_abs };
    let qmat = mat
        .iter()
        .map(|row| row.iter().map(|&v| quantize_scalar(v, &params)).collect())
        .collect();
    (qmat, params)
}

/// Simulates an analog crossbar `y = W x + noise` with quantized weights,
/// quantized inputs, additive per-row analog noise, and ADC output quantization.
pub fn analog_matvec(
    mat: &[Vec<f64>],
    input: &[f64],
    weight_bits: u8,
    adc_bits: u8,
    noise: &[f64],
) -> Vec<f64> {
    assert_eq!(mat.len(), noise.len());
    let (qw, w_params) = quantize_matrix(mat, weight_bits);
    let x_max = input.iter().fold(0.0f64, |m, &v| m.max(v.abs()));
    let x_params = QuantParams {
        bits: weight_bits,
        max_abs: x_max,
    };
    let qx: Vec<i64> = input.iter().map(|&v| quantize_scalar(v, &x_params)).collect();

    let mut analog_out = Vec::with_capacity(mat.len());
    for (row_idx, qrow) in qw.iter().enumerate() {
        assert_eq!(qrow.len(), qx.len());
        let acc: i64 = qrow.iter().zip(qx.iter()).map(|(&w, &x)| w * x).sum();
        let val = acc as f64 * w_params.scale() * x_params.scale() + noise[row_idx];
        analog_out.push(val);
    }

    let y_max = analog_out.iter().fold(0.0f64, |m, &v| m.max(v.abs()));
    let adc_params = QuantParams {
        bits: adc_bits,
        max_abs: y_max,
    };
    analog_out
        .into_iter()
        .map(|v| dequantize_scalar(quantize_scalar(v, &adc_params), &adc_params))
        .collect()
}

/// Computes `max_error`, `rmse`, and `snr_db` between `reference` and `noisy`.
pub fn evaluate_error(reference: &[f64], noisy: &[f64]) -> CrossbarStats {
    assert_eq!(reference.len(), noisy.len());
    if reference.is_empty() {
        return CrossbarStats {
            max_error: 0.0,
            rmse: 0.0,
            snr_db: f64::INFINITY,
        };
    }
    let mut max_error = 0.0f64;
    let mut err_pow = 0.0f64;
    let mut sig_pow = 0.0f64;
    for (&r, &n) in reference.iter().zip(noisy.iter()) {
        let e = (r - n).abs();
        max_error = max_error.max(e);
        err_pow += e * e;
        sig_pow += r * r;
    }
    let rmse = (err_pow / reference.len() as f64).sqrt();
    let snr_db = if err_pow == 0.0 {
        f64::INFINITY
    } else {
        10.0 * (sig_pow / err_pow).log10()
    };
    CrossbarStats {
        max_error,
        rmse,
        snr_db,
    }
}
