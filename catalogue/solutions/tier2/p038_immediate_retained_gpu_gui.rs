//! Project 38: Immediate / Retained GPU GUI Framework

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
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }
}

pub fn solve_flex(container: &FlexContainer, items: &[FlexItem]) -> Vec<Rect> {
    if items.is_empty() {
        return Vec::new();
    }
    let total_gap = container.gap * (items.len() - 1) as f32;
    let inner_main = match container.direction {
        Direction::Row => (container.width - 2.0 * container.padding - total_gap).max(0.0),
        Direction::Column => (container.height - 2.0 * container.padding - total_gap).max(0.0),
    };

    let mut mains: Vec<f32> = items.iter().map(|it| it.basis.clamp(it.min_main, it.max_main)).collect();
    let used: f32 = mains.iter().sum();
    let free = inner_main - used;

    if free > 0.0 {
        let total_grow: f32 = items.iter().map(|it| it.grow.max(0.0)).sum();
        if total_grow > 0.0 {
            for (m, it) in mains.iter_mut().zip(items.iter()) {
                let share = free * (it.grow.max(0.0) / total_grow);
                *m = (*m + share).clamp(it.min_main, it.max_main);
            }
        }
    } else if free < 0.0 {
        let overflow = -free;
        let total_weight: f32 = items.iter().zip(mains.iter()).map(|(it, &m)| it.shrink.max(0.0) * m).sum();
        if total_weight > 0.0 {
            for (m, it) in mains.iter_mut().zip(items.iter()) {
                let share = overflow * ((it.shrink.max(0.0) * *m) / total_weight);
                *m = (*m - share).clamp(it.min_main, it.max_main);
            }
        }
    }

    let mut cursor = container.padding;
    let mut out = Vec::with_capacity(items.len());
    for (it, main_size) in items.iter().zip(mains.into_iter()) {
        let rect = match container.direction {
            Direction::Row => Rect {
                id: it.id,
                x: cursor,
                y: container.padding,
                width: main_size,
                height: it.cross_size,
            },
            Direction::Column => Rect {
                id: it.id,
                x: container.padding,
                y: cursor,
                width: it.cross_size,
                height: main_size,
            },
        };
        cursor += main_size + container.gap;
        out.push(rect);
    }
    out
}

pub fn hit_test(rects: &[Rect], px: f32, py: f32) -> Option<u32> {
    rects.iter().rev().find(|r| r.contains(px, py)).map(|r| r.id)
}
