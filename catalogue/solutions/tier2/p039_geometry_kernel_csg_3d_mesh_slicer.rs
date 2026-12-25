//! Project 39: Geometry Kernel, CSG & 3D Mesh Slicer

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sdf {
    Sphere { center: Vec3, radius: f32 },
    Box { center: Vec3, half: Vec3 },
    Union(Box<Sdf>, Box<Sdf>),
    Intersect(Box<Sdf>, Box<Sdf>),
    Subtract(Box<Sdf>, Box<Sdf>),
}

pub fn eval_sdf(sdf: &Sdf, p: Vec3) -> f32 {
    match sdf {
        Sdf::Sphere { center, radius } => {
            let dx = p.x - center.x;
            let dy = p.y - center.y;
            let dz = p.z - center.z;
            (dx * dx + dy * dy + dz * dz).sqrt() - *radius
        }
        Sdf::Box { center, half } => {
            let qx = (p.x - center.x).abs() - half.x;
            let qy = (p.y - center.y).abs() - half.y;
            let qz = (p.z - center.z).abs() - half.z;
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let oz = qz.max(0.0);
            let outside = (ox * ox + oy * oy + oz * oz).sqrt();
            let inside = qx.max(qy.max(qz)).min(0.0);
            outside + inside
        }
        Sdf::Union(a, b) => eval_sdf(a, p).min(eval_sdf(b, p)),
        Sdf::Intersect(a, b) => eval_sdf(a, p).max(eval_sdf(b, p)),
        Sdf::Subtract(a, b) => eval_sdf(a, p).max(-eval_sdf(b, p)),
    }
}

pub fn sdf_normal(sdf: &Sdf, p: Vec3) -> Vec3 {
    let e = 1e-4;
    let nx = eval_sdf(sdf, Vec3::new(p.x + e, p.y, p.z)) - eval_sdf(sdf, Vec3::new(p.x - e, p.y, p.z));
    let ny = eval_sdf(sdf, Vec3::new(p.x, p.y + e, p.z)) - eval_sdf(sdf, Vec3::new(p.x, p.y - e, p.z));
    let nz = eval_sdf(sdf, Vec3::new(p.x, p.y, p.z + e)) - eval_sdf(sdf, Vec3::new(p.x, p.y, p.z - e));
    let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-8);
    Vec3::new(nx / len, ny / len, nz / len)
}

pub fn marching_squares_case(bl: f32, br: f32, tr: f32, tl: f32, iso: f32) -> u8 {
    (if bl < iso { 1 } else { 0 })
        | (if br < iso { 2 } else { 0 })
        | (if tr < iso { 4 } else { 0 })
        | (if tl < iso { 8 } else { 0 })
}

fn interp(a: f32, b: f32, iso: f32) -> f32 {
    let denom = b - a;
    if denom.abs() < 1e-8 {
        0.5
    } else {
        ((iso - a) / denom).clamp(0.0, 1.0)
    }
}

pub fn marching_squares_segments(
    bl: f32,
    br: f32,
    tr: f32,
    tl: f32,
    iso: f32,
) -> Vec<((f32, f32), (f32, f32))> {
    let bottom = (interp(bl, br, iso), 0.0);
    let right = (1.0, interp(br, tr, iso));
    let top = (interp(tl, tr, iso), 1.0);
    let left = (0.0, interp(bl, tl, iso));

    match marching_squares_case(bl, br, tr, tl, iso) {
        0 | 15 => vec![],
        1 | 14 => vec![(left, bottom)],
        2 | 13 => vec![(bottom, right)],
        3 | 12 => vec![(left, right)],
        4 | 11 => vec![(top, right)],
        5 => vec![(left, top), (bottom, right)],
        6 | 9 => vec![(bottom, top)],
        7 | 8 => vec![(left, top)],
        10 => vec![(left, bottom), (top, right)],
        _ => unreachable!(),
    }
}
