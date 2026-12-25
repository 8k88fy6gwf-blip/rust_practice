//! Project 105: Real-Time 4D Gaussian Splatting & Differentiable GPU Renderer
//!
//! Pure-`std` 2D isotropic Gaussian splat alpha-blending compositor with
//! front-to-back transmittance tracking and analytical color gradients.

/// An isotropic 2D Gaussian splat ordered by camera-space `depth` (smaller is closer).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Splat2D {
    pub x: f32,
    pub y: f32,
    pub sigma: f32,
    pub depth: f32,
    pub color: [f32; 3],
    pub opacity: f32,
}

/// Evaluates the clamped alpha contribution of `splat` at pixel `(px, py)`.
pub fn eval_alpha(splat: &Splat2D, px: f32, py: f32) -> f32 {
    let dx = px - splat.x;
    let dy = py - splat.y;
    let s2 = splat.sigma * splat.sigma;
    let g = (-0.5 * (dx * dx + dy * dy) / s2).exp();
    (splat.opacity * g).clamp(0.0, 0.99)
}

fn sorted_indices(splats: &[Splat2D]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..splats.len()).collect();
    order.sort_by(|&a, &b| splats[a].depth.total_cmp(&splats[b].depth));
    order
}

/// Front-to-back Porter-Duff compositor returning `(rgb, remaining_transmittance)`.
pub fn composite_pixel(splats: &[Splat2D], px: f32, py: f32, bg: [f32; 3]) -> ([f32; 3], f32) {
    let order = sorted_indices(splats);
    let mut rgb = [0.0f32; 3];
    let mut t = 1.0f32;

    for idx in order {
        let s = &splats[idx];
        let alpha = eval_alpha(s, px, py);
        let w = t * alpha;
        rgb[0] += w * s.color[0];
        rgb[1] += w * s.color[1];
        rgb[2] += w * s.color[2];
        t *= 1.0 - alpha;
    }

    rgb[0] += t * bg[0];
    rgb[1] += t * bg[1];
    rgb[2] += t * bg[2];
    (rgb, t)
}

/// Renders a `width x height` tile sampled at pixel centers `(x + 0.5, y + 0.5)`.
pub fn render_tile(splats: &[Splat2D], width: usize, height: usize, bg: [f32; 3]) -> Vec<[f32; 3]> {
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let (rgb, _) = composite_pixel(splats, x as f32 + 0.5, y as f32 + 0.5, bg);
            pixels.push(rgb);
        }
    }
    pixels
}

/// Analytical backward pass returning `dL / d(splat.color)` in the input slice order.
pub fn color_grad(splats: &[Splat2D], px: f32, py: f32, grad_out: [f32; 3]) -> Vec<[f32; 3]> {
    let order = sorted_indices(splats);
    let mut grads = vec![[0.0f32; 3]; splats.len()];
    let mut t = 1.0f32;

    for idx in order {
        let alpha = eval_alpha(&splats[idx], px, py);
        let w = t * alpha;
        grads[idx] = [w * grad_out[0], w * grad_out[1], w * grad_out[2]];
        t *= 1.0 - alpha;
    }
    grads
}
