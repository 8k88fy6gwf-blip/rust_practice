//! Project 38: Immediate / Retained GPU GUI Framework
//!
//! Implement a single-axis Flexbox layout solver supporting `Row` and `Column`
//! directions, padding, gap, `grow`/`shrink`, min/max clamping, and hit-testing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlexContainer {
    pub direction: Direction,
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub padding: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlexItem {
    pub id: u32,
    pub basis: f32,
    pub grow: f32,
    pub shrink: f32,
    pub cross_size: f32,
    pub min_main: f32,
    pub max_main: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        todo!()
    }
}

/// Lay out `items` inside `container` along the main axis.
pub fn solve_flex(container: &FlexContainer, items: &[FlexItem]) -> Vec<Rect> {
    todo!()
}

/// Return the topmost (last in slice) rect id containing `(px, py)`.
pub fn hit_test(rects: &[Rect], px: f32, py: f32) -> Option<u32> {
    todo!()
}
