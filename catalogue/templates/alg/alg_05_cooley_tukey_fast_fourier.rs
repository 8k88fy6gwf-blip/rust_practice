//! ALG-05: Cooley-Tukey Fast Fourier Transform (FFT).
//!
//! Iterative radix-2 Cooley-Tukey forward and inverse FFT using bit-reversal
//! permutation and butterfly stages in pure `std`.

/// Double-precision complex number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };

    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    pub fn add(self, rhs: Self) -> Self {
        let _ = rhs;
        todo!()
    }

    pub fn sub(self, rhs: Self) -> Self {
        let _ = rhs;
        todo!()
    }

    pub fn mul(self, rhs: Self) -> Self {
        let _ = rhs;
        todo!()
    }

    pub fn conj(self) -> Self {
        let _ = self;
        todo!()
    }

    pub fn norm_sq(self) -> f64 {
        let _ = self;
        todo!()
    }
}

/// Errors returned by the radix-2 FFT routines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FftError {
    NotPowerOfTwo(usize),
}

/// Compute the forward radix-2 Cooley-Tukey FFT in place.
pub fn fft_in_place(buf: &mut [Complex]) -> Result<(), FftError> {
    let _ = buf;
    todo!()
}

/// Compute the inverse radix-2 Cooley-Tukey FFT in place (scaled by `1/N`).
pub fn ifft_in_place(buf: &mut [Complex]) -> Result<(), FftError> {
    let _ = buf;
    todo!()
}

/// Return a new vector containing the forward FFT of `input`.
pub fn fft(input: &[Complex]) -> Result<Vec<Complex>, FftError> {
    let _ = input;
    todo!()
}

/// Return a new vector containing the inverse FFT of `input`.
pub fn ifft(input: &[Complex]) -> Result<Vec<Complex>, FftError> {
    let _ = input;
    todo!()
}
