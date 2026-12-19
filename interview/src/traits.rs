//! Traits, generics, dynamic dispatch, object safety, and operator traits.

use std::fmt;

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

pub struct Circle {
    pub r: f64,
}
pub struct Rect {
    pub w: f64,
    pub h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn name(&self) -> &'static str {
        "circle"
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn name(&self) -> &'static str {
        "rect"
    }
}

/// Static dispatch: monomorphized for each concrete `T`.
pub fn total_area_generic<T: Shape>(shapes: &[T]) -> f64 {
    shapes.iter().map(Shape::area).sum()
}

/// Dynamic dispatch: one function handles heterogeneous shapes.
pub fn total_area_dyn(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Trait objects can be stored behind references/boxes; `impl Trait` in
/// return position hides the concrete iterator type.
pub fn make_shapes() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Circle { r: 1.0 }),
        Box::new(Rect { w: 2.0, h: 3.0 }),
    ]
}

/// A trait with a provided method and a required method.
pub trait Describable {
    fn label(&self) -> String;
    fn describe(&self) -> String {
        format!("[{}]", self.label())
    }
}

impl Describable for Rect {
    fn label(&self) -> String {
        format!("{}x{}", self.w, self.h)
    }
}

/// Operator overloading via `std::ops::Add`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Blanket-like extension trait example.
pub trait Squared: Copy + std::ops::Mul<Output = Self> {
    fn squared(self) -> Self {
        self * self
    }
}
impl Squared for i32 {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_and_dynamic_dispatch() {
        let rects = vec![Rect { w: 2.0, h: 4.0 }, Rect { w: 1.0, h: 1.0 }];
        assert_eq!(total_area_generic(&rects), 9.0);

        let shapes = make_shapes();
        let total = total_area_dyn(&shapes);
        assert!((total - (std::f64::consts::PI + 6.0)).abs() < 1e-9);
        assert_eq!(shapes[1].name(), "rect");
    }

    #[test]
    fn provided_trait_method() {
        let r = Rect { w: 2.0, h: 3.0 };
        assert_eq!(r.describe(), "[2x3]");
    }

    #[test]
    fn operator_and_display() {
        let a = Vec2 { x: 1.0, y: 2.0 };
        let b = Vec2 { x: 3.0, y: -1.0 };
        assert_eq!(a + b, Vec2 { x: 4.0, y: 1.0 });
        assert_eq!(format!("{}", a + b), "(4, 1)");
    }

    #[test]
    fn extension_trait() {
        assert_eq!(7i32.squared(), 49);
    }
}
