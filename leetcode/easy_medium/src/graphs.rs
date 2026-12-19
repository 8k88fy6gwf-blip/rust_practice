//! Graph & grid problems: BFS/DFS, topological sort, DSU, Dijkstra/MST.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::rc::Rc;

#[derive(Default)]
pub struct Dsu {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl Dsu {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }
    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else if self.rank[ra] > self.rank[rb] {
            self.parent[rb] = ra;
        } else {
            self.parent[rb] = ra;
            self.rank[ra] += 1;
        }
        true
    }
}

pub fn solve_surrounded(board: &mut [Vec<char>]) {
    fn push(
        board: &[Vec<char>],
        visited: &mut [Vec<bool>],
        q: &mut VecDeque<(usize, usize)>,
        r: usize,
        c: usize,
    ) {
        if !visited[r][c] && board[r][c] == 'O' {
            visited[r][c] = true;
            q.push_back((r, c));
        }
    }
    let (rows, cols) = (
        board.len(),
        if board.is_empty() { 0 } else { board[0].len() },
    );
    let mut q = VecDeque::new();
    let mut visited = vec![vec![false; cols]; rows];
    for r in 0..rows {
        push(board, &mut visited, &mut q, r, 0);
        push(board, &mut visited, &mut q, r, cols - 1);
    }
    for c in 0..cols {
        push(board, &mut visited, &mut q, 0, c);
        push(board, &mut visited, &mut q, rows - 1, c);
    }
    while let Some((r, c)) = q.pop_front() {
        board[r][c] = '#';
        for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                push(board, &mut visited, &mut q, nr as usize, nc as usize);
            }
        }
    }
    for r in 0..rows {
        for c in 0..cols {
            board[r][c] = match board[r][c] {
                '#' => 'O',
                'O' => 'X',
                other => other,
            };
        }
    }
}

#[derive(Debug)]
pub struct GraphNode {
    pub val: i32,
    pub neighbors: Vec<Rc<RefCell<GraphNode>>>,
}

pub fn clone_graph(node: Option<Rc<RefCell<GraphNode>>>) -> Option<Rc<RefCell<GraphNode>>> {
    let start = node?;
    let mut map: HashMap<*const RefCell<GraphNode>, Rc<RefCell<GraphNode>>> = HashMap::new();
    let mut stack = vec![start.clone()];
    while let Some(n) = stack.pop() {
        let key = Rc::as_ptr(&n);
        if map.contains_key(&key) {
            continue;
        }
        let clone = Rc::new(RefCell::new(GraphNode {
            val: n.borrow().val,
            neighbors: Vec::new(),
        }));
        map.insert(key, clone);
        for nb in &n.borrow().neighbors {
            stack.push(nb.clone());
        }
    }
    let mut visited: HashSet<*const RefCell<GraphNode>> = HashSet::new();
    let mut stack = vec![start.clone()];
    while let Some(n) = stack.pop() {
        let key = Rc::as_ptr(&n);
        if !visited.insert(key) {
            continue;
        }
        let nb_clones: Vec<_> = n
            .borrow()
            .neighbors
            .iter()
            .map(|nb| map[&Rc::as_ptr(nb)].clone())
            .collect();
        map[&key].borrow_mut().neighbors = nb_clones;
        for nb in &n.borrow().neighbors {
            stack.push(nb.clone());
        }
    }
    Some(map[&Rc::as_ptr(&start)].clone())
}

pub fn num_islands(mut grid: Vec<Vec<char>>) -> i32 {
    let (rows, cols) = (grid.len(), if grid.is_empty() { 0 } else { grid[0].len() });
    let mut count = 0;
    let mut q = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != '1' {
                continue;
            }
            count += 1;
            grid[r][c] = '0';
            q.push_back((r, c));
            while let Some((cr, cc)) = q.pop_front() {
                for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let nr = cr as i32 + dr;
                    let nc = cc as i32 + dc;
                    if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if grid[nr][nc] == '1' {
                            grid[nr][nc] = '0';
                            q.push_back((nr, nc));
                        }
                    }
                }
            }
        }
    }
    count
}

pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
    let n = num_courses as usize;
    let mut adj = vec![Vec::new(); n];
    let mut indeg = vec![0i32; n];
    for p in prerequisites {
        let (course, pre) = (p[0] as usize, p[1] as usize);
        adj[pre].push(course);
        indeg[course] += 1;
    }
    let mut q: VecDeque<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut seen = 0;
    while let Some(u) = q.pop_front() {
        seen += 1;
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    seen == n
}

pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
    let n = num_courses as usize;
    let mut adj = vec![Vec::new(); n];
    let mut indeg = vec![0i32; n];
    for p in prerequisites {
        let (course, pre) = (p[0] as usize, p[1] as usize);
        adj[pre].push(course);
        indeg[course] += 1;
    }
    let mut q: VecDeque<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut out = Vec::new();
    while let Some(u) = q.pop_front() {
        out.push(u as i32);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    if out.len() == n {
        out
    } else {
        Vec::new()
    }
}

pub fn valid_tree(n: i32, edges: Vec<Vec<i32>>) -> bool {
    let n = n as usize;
    if edges.len() != n.saturating_sub(1) {
        return false;
    }
    let mut dsu = Dsu::new(n);
    for e in edges {
        if !dsu.union(e[0] as usize, e[1] as usize) {
            return false;
        }
    }
    true
}

pub fn alien_order(words: Vec<String>) -> String {
    let mut indeg = [0i32; 26];
    let mut graph: HashMap<u8, HashSet<u8>> = HashMap::new();
    let mut present = [false; 26];
    for w in &words {
        for &b in w.as_bytes() {
            present[(b - b'a') as usize] = true;
        }
    }
    for pair in words.windows(2) {
        let (a, b) = (pair[0].as_bytes(), pair[1].as_bytes());
        let mut found = false;
        for (&ca, &cb) in a.iter().zip(b.iter()) {
            if ca != cb {
                if graph.entry(ca).or_default().insert(cb) {
                    indeg[(cb - b'a') as usize] += 1;
                }
                found = true;
                break;
            }
        }
        if !found && a.len() > b.len() {
            return String::new();
        }
    }
    let mut q: VecDeque<u8> = (0..26)
        .filter(|&i| present[i] && indeg[i] == 0)
        .map(|i| b'a' + i as u8)
        .collect();
    let mut out = String::new();
    while let Some(c) = q.pop_front() {
        out.push(c as char);
        if let Some(nexts) = graph.get(&c) {
            let mut sorted: Vec<u8> = nexts.iter().copied().collect();
            sorted.sort_unstable();
            for n in sorted {
                indeg[(n - b'a') as usize] -= 1;
                if indeg[(n - b'a') as usize] == 0 {
                    q.push_back(n);
                }
            }
        }
    }
    let total = present.iter().filter(|&&b| b).count();
    if out.len() == total {
        out
    } else {
        String::new()
    }
}

pub fn walls_and_gates(rooms: &mut [Vec<i32>]) {
    let (rows, cols) = (
        rooms.len(),
        if rooms.is_empty() { 0 } else { rooms[0].len() },
    );
    let inf = i32::MAX;
    let mut q = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if rooms[r][c] == 0 {
                q.push_back((r, c));
            }
        }
    }
    while let Some((r, c)) = q.pop_front() {
        for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                let (nr, nc) = (nr as usize, nc as usize);
                if rooms[nr][nc] == inf {
                    rooms[nr][nc] = rooms[r][c] + 1;
                    q.push_back((nr, nc));
                }
            }
        }
    }
}

pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
    let mut dsu = Dsu::new(n as usize);
    let mut comps = n;
    for e in edges {
        if dsu.union(e[0] as usize, e[1] as usize) {
            comps -= 1;
        }
    }
    comps
}

pub fn pacific_atlantic(heights: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let (rows, cols) = (
        heights.len(),
        if heights.is_empty() {
            0
        } else {
            heights[0].len()
        },
    );
    fn bfs(
        heights: &[Vec<i32>],
        starts: Vec<(usize, usize)>,
        rows: usize,
        cols: usize,
    ) -> Vec<Vec<bool>> {
        let mut vis = vec![vec![false; cols]; rows];
        let mut q = VecDeque::new();
        for (r, c) in starts {
            if !vis[r][c] {
                vis[r][c] = true;
                q.push_back((r, c));
            }
        }
        while let Some((r, c)) = q.pop_front() {
            for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                    let (nr, nc) = (nr as usize, nc as usize);
                    if !vis[nr][nc] && heights[nr][nc] >= heights[r][c] {
                        vis[nr][nc] = true;
                        q.push_back((nr, nc));
                    }
                }
            }
        }
        vis
    }
    let mut pac_starts = Vec::new();
    let mut atl_starts = Vec::new();
    for r in 0..rows {
        pac_starts.push((r, 0));
        atl_starts.push((r, cols - 1));
    }
    for c in 0..cols {
        pac_starts.push((0, c));
        atl_starts.push((rows - 1, c));
    }
    let pac = bfs(&heights, pac_starts, rows, cols);
    let atl = bfs(&heights, atl_starts, rows, cols);
    let mut out = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            if pac[r][c] && atl[r][c] {
                out.push(vec![r as i32, c as i32]);
            }
        }
    }
    out
}

pub fn update_matrix(mat: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let (rows, cols) = (mat.len(), if mat.is_empty() { 0 } else { mat[0].len() });
    let mut dist = vec![vec![-1; cols]; rows];
    let mut q = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if mat[r][c] == 0 {
                dist[r][c] = 0;
                q.push_back((r, c));
            }
        }
    }
    while let Some((r, c)) = q.pop_front() {
        for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                let (nr, nc) = (nr as usize, nc as usize);
                if dist[nr][nc] == -1 {
                    dist[nr][nc] = dist[r][c] + 1;
                    q.push_back((nr, nc));
                }
            }
        }
    }
    dist
}

pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
    let n = edges.len();
    let mut dsu = Dsu::new(n + 1);
    for e in edges {
        let (u, v) = (e[0] as usize, e[1] as usize);
        if !dsu.union(u, v) {
            return vec![u as i32, v as i32];
        }
    }
    vec![]
}

pub fn max_area_of_island(mut grid: Vec<Vec<i32>>) -> i32 {
    let (rows, cols) = (grid.len(), if grid.is_empty() { 0 } else { grid[0].len() });
    let mut best = 0;
    let mut q = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != 1 {
                continue;
            }
            grid[r][c] = 0;
            q.push_back((r, c));
            let mut area = 0;
            while let Some((cr, cc)) = q.pop_front() {
                area += 1;
                for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let nr = cr as i32 + dr;
                    let nc = cc as i32 + dc;
                    if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if grid[nr][nc] == 1 {
                            grid[nr][nc] = 0;
                            q.push_back((nr, nc));
                        }
                    }
                }
            }
            best = best.max(area);
        }
    }
    best
}

pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
    let n = n as usize;
    let mut adj = vec![Vec::new(); n + 1];
    for t in times {
        adj[t[0] as usize].push((t[1] as usize, t[2]));
    }
    let mut dist = vec![i32::MAX; n + 1];
    let mut heap = BinaryHeap::new();
    dist[k as usize] = 0;
    heap.push(Reverse((0i32, k as usize)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    let ans = dist[1..].iter().copied().max().unwrap_or(0);
    if ans == i32::MAX {
        -1
    } else {
        ans
    }
}

pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
    let n = n as usize;
    let inf = i32::MAX / 4;
    let mut dist = vec![inf; n];
    dist[src as usize] = 0;
    for _ in 0..=k {
        let mut next = dist.clone();
        for f in &flights {
            let (u, v, w) = (f[0] as usize, f[1] as usize, f[2]);
            if dist[u] != inf && dist[u] + w < next[v] {
                next[v] = dist[u] + w;
            }
        }
        dist = next;
    }
    if dist[dst as usize] >= inf {
        -1
    } else {
        dist[dst as usize]
    }
}

pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
    let (rows, cols) = (grid.len(), if grid.is_empty() { 0 } else { grid[0].len() });
    let mut q = VecDeque::new();
    let mut fresh = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == 2 {
                q.push_back((r, c));
            } else if grid[r][c] == 1 {
                fresh += 1;
            }
        }
    }
    let mut minutes = 0;
    while !q.is_empty() && fresh > 0 {
        minutes += 1;
        for _ in 0..q.len() {
            let (r, c) = q.pop_front().unwrap();
            for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                    let (nr, nc) = (nr as usize, nc as usize);
                    if grid[nr][nc] == 1 {
                        grid[nr][nc] = 2;
                        fresh -= 1;
                        q.push_back((nr, nc));
                    }
                }
            }
        }
    }
    if fresh == 0 {
        minutes
    } else {
        -1
    }
}

pub fn find_judge(n: i32, trust: Vec<Vec<i32>>) -> i32 {
    let n = n as usize;
    let mut score = vec![0i32; n + 1];
    for t in trust {
        score[t[0] as usize] -= 1;
        score[t[1] as usize] += 1;
    }
    for i in 1..=n {
        if score[i] == n as i32 - 1 {
            return i as i32;
        }
    }
    -1
}

pub fn shortest_path_binary_matrix(grid: Vec<Vec<i32>>) -> i32 {
    let n = grid.len();
    if grid[0][0] == 1 || grid[n - 1][n - 1] == 1 {
        return -1;
    }
    let mut dist = vec![vec![-1; n]; n];
    let mut q = VecDeque::from([(0usize, 0usize)]);
    dist[0][0] = 1;
    while let Some((r, c)) = q.pop_front() {
        if r == n - 1 && c == n - 1 {
            return dist[r][c];
        }
        for dr in -1i32..=1 {
            for dc in -1i32..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr >= 0 && nc >= 0 && (nr as usize) < n && (nc as usize) < n {
                    let (nr, nc) = (nr as usize, nc as usize);
                    if grid[nr][nc] == 0 && dist[nr][nc] == -1 {
                        dist[nr][nc] = dist[r][c] + 1;
                        q.push_back((nr, nc));
                    }
                }
            }
        }
    }
    -1
}

pub fn min_cost_connect_points(points: Vec<Vec<i32>>) -> i32 {
    let n = points.len();
    let mut in_mst = vec![false; n];
    let mut dist = vec![i32::MAX; n];
    dist[0] = 0;
    let mut total = 0;
    for _ in 0..n {
        let mut u = usize::MAX;
        for i in 0..n {
            if !in_mst[i] && (u == usize::MAX || dist[i] < dist[u]) {
                u = i;
            }
        }
        in_mst[u] = true;
        total += dist[u];
        for v in 0..n {
            if !in_mst[v] {
                let d = (points[u][0] - points[v][0]).abs() + (points[u][1] - points[v][1]).abs();
                dist[v] = dist[v].min(d);
            }
        }
    }
    total
}

pub fn minimum_effort_path(heights: Vec<Vec<i32>>) -> i32 {
    let (rows, cols) = (heights.len(), heights[0].len());
    let mut best = vec![vec![i32::MAX; cols]; rows];
    best[0][0] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0i32, 0usize, 0usize)));
    while let Some(Reverse((cost, r, c))) = heap.pop() {
        if r == rows - 1 && c == cols - 1 {
            return cost;
        }
        if cost > best[r][c] {
            continue;
        }
        for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols {
                let (nr, nc) = (nr as usize, nc as usize);
                let diff = (heights[nr][nc] - heights[r][c]).abs();
                let nc_cost = cost.max(diff);
                if nc_cost < best[nr][nc] {
                    best[nr][nc] = nc_cost;
                    heap.push(Reverse((nc_cost, nr, nc)));
                }
            }
        }
    }
    0
}

pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
    let n = edges.len();
    let mut deg = vec![0i32; n + 2];
    for e in edges {
        deg[e[0] as usize] += 1;
        deg[e[1] as usize] += 1;
    }
    (1..=n + 1).find(|&i| deg[i] == n as i32).unwrap_or(0) as i32
}

pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
    let mut dsu = Dsu::new(n as usize);
    for e in edges {
        dsu.union(e[0] as usize, e[1] as usize);
    }
    dsu.find(source as usize) == dsu.find(destination as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_algorithms() {
        let mut b = vec![
            vec!['X', 'X', 'X', 'X'],
            vec!['X', 'O', 'O', 'X'],
            vec!['X', 'X', 'O', 'X'],
            vec!['X', 'O', 'X', 'X'],
        ];
        solve_surrounded(&mut b);
        assert_eq!(b[3][1], 'O');
        assert_eq!(b[1][1], 'X');
        assert_eq!(
            num_islands(vec![
                vec!['1', '1', '0'],
                vec!['0', '1', '0'],
                vec!['0', '0', '1']
            ]),
            2
        );
        assert!(can_finish(2, vec![vec![1, 0]]));
        assert!(!can_finish(2, vec![vec![1, 0], vec![0, 1]]));
        assert_eq!(
            find_order(4, vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]]).len(),
            4
        );
        assert!(valid_tree(
            5,
            vec![vec![0, 1], vec![0, 2], vec![0, 3], vec![1, 4]]
        ));
        assert_eq!(
            alien_order(vec![
                "wrt".into(),
                "wrf".into(),
                "er".into(),
                "ett".into(),
                "rftt".into()
            ]),
            "wertf"
        );
        let mut rooms = vec![
            vec![i32::MAX, -1, 0, i32::MAX],
            vec![i32::MAX, i32::MAX, i32::MAX, -1],
            vec![i32::MAX, -1, i32::MAX, -1],
            vec![0, -1, i32::MAX, i32::MAX],
        ];
        walls_and_gates(&mut rooms);
        assert_eq!(rooms[0][0], 3);
        assert_eq!(rooms[2][0], 1);
        assert_eq!(
            count_components(5, vec![vec![0, 1], vec![1, 2], vec![3, 4]]),
            2
        );
        assert_eq!(
            update_matrix(vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]])[1][1],
            1
        );
        assert_eq!(
            find_redundant_connection(vec![vec![1, 2], vec![1, 3], vec![2, 3]]),
            vec![2, 3]
        );
        assert_eq!(
            max_area_of_island(vec![vec![0, 0, 1, 0], vec![0, 1, 1, 0], vec![0, 0, 0, 0]]),
            3
        );
        assert_eq!(
            network_delay_time(vec![vec![2, 1, 1], vec![2, 3, 1], vec![3, 4, 1]], 4, 2),
            2
        );
        assert_eq!(
            find_cheapest_price(
                4,
                vec![
                    vec![0, 1, 100],
                    vec![1, 2, 100],
                    vec![2, 0, 100],
                    vec![1, 3, 600],
                    vec![2, 3, 200]
                ],
                0,
                3,
                1
            ),
            700
        );
        assert_eq!(
            oranges_rotting(vec![vec![2, 1, 1], vec![1, 1, 0], vec![0, 1, 1]]),
            4
        );
        assert_eq!(find_judge(3, vec![vec![1, 3], vec![2, 3], vec![3, 1]]), -1);
        assert_eq!(find_judge(3, vec![vec![1, 3], vec![2, 3]]), 3);
        assert_eq!(shortest_path_binary_matrix(vec![vec![0, 1], vec![1, 0]]), 2);
        assert_eq!(
            min_cost_connect_points(vec![vec![0, 0], vec![2, 2], vec![3, 3]]),
            6
        );
        assert_eq!(
            minimum_effort_path(vec![vec![1, 2, 2], vec![3, 8, 2], vec![5, 3, 5]]),
            2
        );
        assert_eq!(find_center(vec![vec![1, 2], vec![2, 3], vec![4, 2]]), 2);
        assert!(valid_path(
            3,
            vec![vec![0, 1], vec![1, 2], vec![2, 0]],
            0,
            2
        ));
    }
}
