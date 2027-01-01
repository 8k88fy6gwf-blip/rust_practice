//! Deterministic seeded Perlin and simplex 2D gradient noise with fBm, and
//! Bridson's Poisson-disk sampling in a bounded rectangle.

use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct Noise2D {
    perm: [u8; 512],
}

fn fade(t: f64) -> f64 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
fn lerp(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
fn grad2(hash: u8, x: f64, y: f64) -> f64 {
    const GRADS: [(f64, f64); 8] = [
        (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0),
        (0.70710678, 0.70710678), (-0.70710678, 0.70710678),
        (0.70710678, -0.70710678), (-0.70710678, -0.70710678),
    ];
    let (gx, gy) = GRADS[(hash & 7) as usize];
    gx * x + gy * y
}

impl Noise2D {
    pub fn new(seed: u64) -> Self {
        let mut p: Vec<u8> = (0..=255u8).collect();
        let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        for i in (1..p.len()).rev() {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = ((state >> 33) as usize) % (i + 1);
            p.swap(i, j);
        }
        let mut perm = [0u8; 512];
        for i in 0..512 { perm[i] = p[i & 255]; }
        Self { perm }
    }

    pub fn perlin(&self, x: f64, y: f64) -> f64 {
        let xi = x.floor() as i64;
        let yi = y.floor() as i64;
        let xf = x - xi as f64;
        let yf = y - yi as f64;
        let xi = (xi & 255) as usize;
        let yi = (yi & 255) as usize;
        let u = fade(xf);
        let v = fade(yf);
        let aa = self.perm[self.perm[xi] as usize + yi];
        let ab = self.perm[self.perm[xi] as usize + yi + 1];
        let ba = self.perm[self.perm[xi + 1] as usize + yi];
        let bb = self.perm[self.perm[xi + 1] as usize + yi + 1];
        let x1 = lerp(grad2(aa, xf, yf), grad2(ba, xf - 1.0, yf), u);
        let x2 = lerp(grad2(ab, xf, yf - 1.0), grad2(bb, xf - 1.0, yf - 1.0), u);
        lerp(x1, x2, v)
    }

    pub fn fbm(&self, x: f64, y: f64, octaves: usize, lacunarity: f64, gain: f64) -> f64 {
        let mut amp = 1.0;
        let mut freq = 1.0;
        let mut sum = 0.0;
        let mut norm = 0.0;
        for _ in 0..octaves {
            sum += amp * self.perlin(x * freq, y * freq);
            norm += amp;
            amp *= gain;
            freq *= lacunarity;
        }
        if norm > 0.0 { sum / norm } else { 0.0 }
    }

    pub fn simplex(&self, x: f64, y: f64) -> f64 {
        let f2 = 0.5 * (3.0f64.sqrt() - 1.0);
        let g2 = (3.0 - 3.0f64.sqrt()) / 6.0;
        let s = (x + y) * f2;
        let i = (x + s).floor() as i64;
        let j = (y + s).floor() as i64;
        let t = (i + j) as f64 * g2;
        let x0 = x - (i as f64 + t);
        let y0 = y - (j as f64 + t);
        let (i1, j1) = if x0 > y0 { (1i64, 0i64) } else { (0i64, 1i64) };
        let x1 = x0 - i1 as f64 + g2;
        let y1 = y0 - j1 as f64 + g2;
        let x2 = x0 - 1.0 + 2.0 * g2;
        let y2 = y0 - 1.0 + 2.0 * g2;
        let ii = (i & 255) as usize;
        let jj = (j & 255) as usize;
        let gi0 = self.perm[self.perm[ii] as usize + jj];
        let gi1 = self.perm[self.perm[ii + i1 as usize] as usize + jj + j1 as usize];
        let gi2 = self.perm[self.perm[ii + 1] as usize + jj + 1];
        let contribution = |gi: u8, x: f64, y: f64| -> f64 {
            let t = 0.5 - x * x - y * y;
            if t < 0.0 { 0.0 } else { t * t * t * t * grad2(gi, x, y) }
        };
        let n0 = contribution(gi0, x0, y0);
        let n1 = contribution(gi1, x1, y1);
        let n2 = contribution(gi2, x2, y2);
        70.0 * (n0 + n1 + n2)
    }
}

#[derive(Debug, Clone)]
struct Lcg { state: u64 }
impl Lcg {
    fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(2862933555777941757).wrapping_add(3037000493) | 1 } }
    fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub fn poisson_disk(width: f64, height: f64, radius: f64, seed: u64) -> Vec<(f64, f64)> {
    assert!(width > 0.0 && height > 0.0 && radius > 0.0);
    let cell = radius / 2f64.sqrt();
    let gw = (width / cell).ceil() as usize + 1;
    let gh = (height / cell).ceil() as usize + 1;
    let mut grid: Vec<Option<(f64, f64)>> = vec![None; gw * gh];
    let mut rng = Lcg::new(seed);
    let mut active: Vec<(f64, f64)> = Vec::new();
    let mut points: Vec<(f64, f64)> = Vec::new();
    let start = (rng.next_f64() * (width - 2.0 * radius) + radius, rng.next_f64() * (height - 2.0 * radius) + radius);
    let start = (start.0.clamp(0.0, width), start.1.clamp(0.0, height));
    points.push(start);
    active.push(start);
    grid[(start.1 / cell) as usize * gw + (start.0 / cell) as usize] = Some(start);
    let k = 30usize;
    while !active.is_empty() {
        let idx = ((rng.next_f64() * active.len() as f64) as usize).min(active.len() - 1);
        let (px, py) = active[idx];
        let mut accepted = false;
        for _ in 0..k {
            let angle = 2.0 * PI * rng.next_f64();
            let dist = radius * (1.0 + rng.next_f64());
            let cx = px + angle.cos() * dist;
            let cy = py + angle.sin() * dist;
            if cx < 0.0 || cx >= width || cy < 0.0 || cy >= height { continue; }
            let gx = (cx / cell) as usize;
            let gy = (cy / cell) as usize;
            let mut ok = true;
            let x0 = gx.saturating_sub(2);
            let x1 = (gx + 2).min(gw - 1);
            let y0 = gy.saturating_sub(2);
            let y1 = (gy + 2).min(gh - 1);
            'check: for yy in y0..=y1 {
                for xx in x0..=x1 {
                    if let Some((qx, qy)) = grid[yy * gw + xx] {
                        let dx = qx - cx;
                        let dy = qy - cy;
                        if dx * dx + dy * dy < radius * radius { ok = false; break 'check; }
                    }
                }
            }
            if ok {
                let pt = (cx, cy);
                points.push(pt);
                active.push(pt);
                grid[gy * gw + gx] = Some(pt);
                accepted = true;
                break;
            }
        }
        if !accepted { active.swap_remove(idx); }
    }
    points
}
