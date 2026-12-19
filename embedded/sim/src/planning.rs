//! 2D path planning: grid A* (8-connected, no corner cutting) and RRT for
//! continuous space with circular obstacles.

use crate::math;
use crate::noise::Lcg;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Occupancy grid (`false` = free, `true` = occupied).
#[derive(Debug, Clone)]
pub struct GridMap {
    width: usize,
    height: usize,
    occupied: Vec<bool>,
}

impl GridMap {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            occupied: vec![false; width.saturating_mul(height)],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn in_bounds(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }

    pub fn set_occupied(&mut self, x: usize, y: usize, value: bool) {
        if self.in_bounds(x, y) {
            let idx = y * self.width + x;
            self.occupied[idx] = value;
        }
    }

    /// Out-of-bounds cells are treated as occupied.
    pub fn is_occupied(&self, x: usize, y: usize) -> bool {
        if !self.in_bounds(x, y) {
            true
        } else {
            self.occupied[y * self.width + x]
        }
    }

    /// A* search (8-connected; diagonal moves cost 14, orthogonal 10; no corner
    /// cutting; octile heuristic). Returns cells from start to goal inclusive.
    pub fn a_star(
        &self,
        start: (usize, usize),
        goal: (usize, usize),
    ) -> Option<Vec<(usize, usize)>> {
        if self.width == 0
            || self.height == 0
            || !self.in_bounds(start.0, start.1)
            || !self.in_bounds(goal.0, goal.1)
            || self.is_occupied(start.0, start.1)
            || self.is_occupied(goal.0, goal.1)
        {
            return None;
        }
        if start == goal {
            return Some(vec![start]);
        }
        let n = self.width * self.height;
        let idx_of = |x: usize, y: usize| y * self.width + x;
        let start_i = idx_of(start.0, start.1);
        let goal_i = idx_of(goal.0, goal.1);
        let mut dist = vec![u32::MAX; n];
        let mut came = vec![usize::MAX; n];
        let mut heap: BinaryHeap<(Reverse<u32>, u32, usize)> = BinaryHeap::new();
        dist[start_i] = 0;
        heap.push((Reverse(grid_heuristic(start, goal)), 0, start_i));

        const DIRS: [(isize, isize, u32); 8] = [
            (1, 0, 10),
            (-1, 0, 10),
            (0, 1, 10),
            (0, -1, 10),
            (1, 1, 14),
            (1, -1, 14),
            (-1, 1, 14),
            (-1, -1, 14),
        ];

        while let Some((Reverse(_f), g, cur)) = heap.pop() {
            if g != dist[cur] {
                continue;
            }
            if cur == goal_i {
                let mut path = Vec::new();
                let mut c = cur;
                loop {
                    path.push((c % self.width, c / self.width));
                    if c == start_i {
                        break;
                    }
                    c = came[c];
                    if c == usize::MAX {
                        return None;
                    }
                }
                path.reverse();
                return Some(path);
            }
            let cx = (cur % self.width) as isize;
            let cy = (cur / self.width) as isize;
            for &(dx, dy, cost) in &DIRS {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 {
                    continue;
                }
                let (nx, ny) = (nx as usize, ny as usize);
                if self.is_occupied(nx, ny) {
                    continue;
                }
                // Prevent squeezing diagonally between two occupied cells.
                if dx != 0 && dy != 0 {
                    let ox = (cx + dx) as usize;
                    let oy = cy as usize;
                    let px = cx as usize;
                    let py = (cy + dy) as usize;
                    if self.is_occupied(ox, oy) || self.is_occupied(px, py) {
                        continue;
                    }
                }
                let ni = idx_of(nx, ny);
                let ng = g.saturating_add(cost);
                if ng < dist[ni] {
                    dist[ni] = ng;
                    came[ni] = cur;
                    let h = grid_heuristic((nx, ny), goal);
                    heap.push((Reverse(ng.saturating_add(h)), ng, ni));
                }
            }
        }
        None
    }
}

fn grid_heuristic(a: (usize, usize), b: (usize, usize)) -> u32 {
    let dx = a.0.abs_diff(b.0) as u32;
    let dy = a.1.abs_diff(b.1) as u32;
    let (min, max) = if dx < dy { (dx, dy) } else { (dy, dx) };
    10 * max + 4 * min
}

/// Circular obstacle for continuous-space planning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircleObstacle {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

/// RRT configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RrtConfig {
    pub step_size: f32,
    pub max_iterations: usize,
    pub goal_radius: f32,
    /// Probability of sampling the exact goal each iteration.
    pub goal_sample_rate: f32,
    pub x_bounds: (f32, f32),
    pub y_bounds: (f32, f32),
}

impl Default for RrtConfig {
    fn default() -> Self {
        Self {
            step_size: 0.25,
            max_iterations: 3000,
            goal_radius: 0.25,
            goal_sample_rate: 0.1,
            x_bounds: (0.0, 10.0),
            y_bounds: (0.0, 10.0),
        }
    }
}

fn dist2(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    dx * dx + dy * dy
}

/// True if segment `a`–`b` does not intersect any circular obstacle.
pub fn segment_clear(a: (f32, f32), b: (f32, f32), obstacles: &[CircleObstacle]) -> bool {
    if !a.0.is_finite() || !a.1.is_finite() || !b.0.is_finite() || !b.1.is_finite() {
        return false;
    }
    for o in obstacles {
        if !o.x.is_finite() || !o.y.is_finite() || !o.radius.is_finite() {
            continue;
        }
        let abx = b.0 - a.0;
        let aby = b.1 - a.1;
        let len2 = abx * abx + aby * aby;
        let t = if len2 > 1e-12 {
            (((o.x - a.0) * abx + (o.y - a.1) * aby) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cx = a.0 + t * abx;
        let cy = a.1 + t * aby;
        let d2 = (o.x - cx) * (o.x - cx) + (o.y - cy) * (o.y - cy);
        if d2 <= o.radius * o.radius {
            return false;
        }
    }
    true
}

/// Rapidly-exploring Random Tree path planner in 2D with circular obstacles.
/// Deterministic for a given `seed`. Returns waypoints from start to goal.
pub fn rrt_plan(
    start: (f32, f32),
    goal: (f32, f32),
    obstacles: &[CircleObstacle],
    config: RrtConfig,
    seed: u64,
) -> Option<Vec<(f32, f32)>> {
    if !start.0.is_finite()
        || !start.1.is_finite()
        || !goal.0.is_finite()
        || !goal.1.is_finite()
        || !config.step_size.is_finite()
        || config.step_size <= 0.0
        || !config.goal_radius.is_finite()
        || config.goal_radius <= 0.0
        || !config.x_bounds.0.is_finite()
        || !config.x_bounds.1.is_finite()
        || config.x_bounds.1 <= config.x_bounds.0
        || !config.y_bounds.0.is_finite()
        || !config.y_bounds.1.is_finite()
        || config.y_bounds.1 <= config.y_bounds.0
    {
        return None;
    }
    if segment_clear(start, goal, obstacles) {
        return Some(vec![start, goal]);
    }
    if config.max_iterations == 0 {
        return None;
    }
    let mut rng = Lcg::new(seed);
    let mut nodes: Vec<(f32, f32)> = vec![start];
    let mut parents: Vec<usize> = vec![usize::MAX];
    let goal_sample_rate = if config.goal_sample_rate.is_finite() {
        config.goal_sample_rate.clamp(0.0, 1.0)
    } else {
        0.0
    };
    for _ in 0..config.max_iterations {
        let sample = if rng.uniform01() < goal_sample_rate {
            goal
        } else {
            (
                rng.range(config.x_bounds.0, config.x_bounds.1),
                rng.range(config.y_bounds.0, config.y_bounds.1),
            )
        };
        // Nearest node.
        let mut nearest = 0usize;
        let mut best = f32::INFINITY;
        for (i, &n) in nodes.iter().enumerate() {
            let d = dist2(n, sample);
            if d < best {
                best = d;
                nearest = i;
            }
        }
        let base = nodes[nearest];
        let dx = sample.0 - base.0;
        let dy = sample.1 - base.1;
        let d = math::sqrt(dx * dx + dy * dy);
        if d < 1e-9 {
            continue;
        }
        let new_point = if d <= config.step_size {
            sample
        } else {
            let scale = config.step_size / d;
            (base.0 + dx * scale, base.1 + dy * scale)
        };
        if !segment_clear(base, new_point, obstacles) {
            continue;
        }
        let new_idx = nodes.len();
        nodes.push(new_point);
        parents.push(nearest);
        let gr = config.goal_radius;
        if dist2(new_point, goal) <= gr * gr && segment_clear(new_point, goal, obstacles) {
            let mut path = vec![goal];
            let mut c = new_idx;
            while c != usize::MAX {
                path.push(nodes[c]);
                c = parents[c];
            }
            path.reverse();
            return Some(path);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_astar_open_space_and_obstacle_detour() {
        let grid = GridMap::new(10, 10);
        let path = grid.a_star((0, 0), (9, 0)).unwrap();
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(9, 0)));
        assert_eq!(path.len(), 10);
        for w in path.windows(2) {
            let dx = w[0].0.abs_diff(w[1].0);
            let dy = w[0].1.abs_diff(w[1].1);
            assert!(dx <= 1 && dy <= 1 && dx + dy > 0);
        }

        let mut grid = GridMap::new(7, 5);
        // Vertical wall at x=3 with a gap at y=4.
        for y in 0..4 {
            grid.set_occupied(3, y, true);
        }
        let path = grid.a_star((0, 0), (6, 0)).unwrap();
        assert!(path.iter().any(|&(x, y)| x == 3 && y == 4));
        for &(x, y) in &path {
            assert!(!grid.is_occupied(x, y));
        }
    }

    #[test]
    fn grid_astar_blocked_and_edge_cases() {
        let mut grid = GridMap::new(5, 5);
        for y in 0..5 {
            grid.set_occupied(2, y, true);
        }
        assert!(grid.a_star((0, 0), (4, 0)).is_none());
        assert_eq!(grid.a_star((1, 1), (1, 1)), Some(vec![(1, 1)]));
        assert!(grid.a_star((5, 0), (1, 1)).is_none());
        grid.set_occupied(1, 1, true);
        assert!(grid.a_star((1, 1), (3, 3)).is_none());
        assert!(grid.is_occupied(99, 99));
        assert!(!grid.in_bounds(5, 0));
    }

    #[test]
    fn grid_astar_does_not_cut_blocked_corners() {
        let mut grid = GridMap::new(3, 3);
        grid.set_occupied(1, 0, true);
        grid.set_occupied(0, 1, true);
        // Direct diagonal (0,0)->(1,1) would squeeze between two blocked cells;
        // with both orthogonal neighbors blocked there is no legal move.
        assert!(grid.a_star((0, 0), (1, 1)).is_none());
    }

    #[test]
    fn rrt_direct_and_with_obstacle() {
        let cfg = RrtConfig {
            step_size: 0.3,
            max_iterations: 4000,
            goal_radius: 0.25,
            goal_sample_rate: 0.1,
            x_bounds: (-1.0, 6.0),
            y_bounds: (-2.0, 2.0),
        };
        let direct = rrt_plan((0.0, 0.0), (5.0, 0.0), &[], cfg, 1).unwrap();
        assert_eq!(direct.first().copied(), Some((0.0, 0.0)));
        assert_eq!(direct.last().copied(), Some((5.0, 0.0)));
        assert_eq!(direct.len(), 2);

        let obstacles = [CircleObstacle {
            x: 2.5,
            y: 0.0,
            radius: 0.9,
        }];
        let path =
            rrt_plan((0.0, 0.0), (5.0, 0.0), &obstacles, cfg, 7).expect("path around obstacle");
        assert_eq!(path.first().copied(), Some((0.0, 0.0)));
        assert_eq!(path.last().copied(), Some((5.0, 0.0)));
        for w in path.windows(2) {
            assert!(segment_clear(w[0], w[1], &obstacles), "collision {w:?}");
        }
        assert!(path.len() >= 3);
    }

    #[test]
    fn rrt_invalid_config_and_blocked_goal() {
        let cfg = RrtConfig::default();
        assert!(rrt_plan((f32::NAN, 0.0), (1.0, 1.0), &[], cfg, 1).is_none());
        let bad = RrtConfig {
            step_size: 0.0,
            ..cfg
        };
        assert!(rrt_plan((0.0, 0.0), (1.0, 1.0), &[], bad, 1).is_none());
        // Goal enclosed in a large obstacle: segments near goal collide.
        let obstacles = [CircleObstacle {
            x: 1.0,
            y: 1.0,
            radius: 2.0,
        }];
        let enclosed = RrtConfig {
            max_iterations: 200,
            x_bounds: (0.0, 2.0),
            y_bounds: (0.0, 2.0),
            ..cfg
        };
        assert!(rrt_plan((0.0, 0.0), (1.0, 1.0), &obstacles, enclosed, 3).is_none());
        assert!(!segment_clear(
            (0.0, 0.0),
            (3.0, 0.0),
            &[CircleObstacle {
                x: 1.5,
                y: 0.0,
                radius: 0.5
            }]
        ));
    }
}
