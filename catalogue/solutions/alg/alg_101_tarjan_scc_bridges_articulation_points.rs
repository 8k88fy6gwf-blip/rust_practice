//! Tarjan strongly connected components for directed graphs and bridge /
//! articulation-point detection for undirected graphs.

pub fn tarjan_scc(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &(u, v) in edges { assert!(u < n && v < n); adj[u].push(v); }
    let mut index = 0usize;
    let mut indices = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut comps = Vec::new();
    fn dfs(u: usize, adj: &[Vec<usize>], index: &mut usize, indices: &mut [usize], low: &mut [usize],
           on_stack: &mut [bool], stack: &mut Vec<usize>, comps: &mut Vec<Vec<usize>>) {
        indices[u] = *index;
        low[u] = *index;
        *index += 1;
        stack.push(u);
        on_stack[u] = true;
        for &v in &adj[u] {
            if indices[v] == usize::MAX {
                dfs(v, adj, index, indices, low, on_stack, stack, comps);
                low[u] = low[u].min(low[v]);
            } else if on_stack[v] {
                low[u] = low[u].min(indices[v]);
            }
        }
        if low[u] == indices[u] {
            let mut comp = Vec::new();
            loop {
                let w = stack.pop().unwrap();
                on_stack[w] = false;
                comp.push(w);
                if w == u { break; }
            }
            comp.sort_unstable();
            comps.push(comp);
        }
    }
    for v in 0..n {
        if indices[v] == usize::MAX {
            dfs(v, &adj, &mut index, &mut indices, &mut low, &mut on_stack, &mut stack, &mut comps);
        }
    }
    comps.sort_by_key(|c| c[0]);
    comps
}

pub fn bridges_and_articulation_points(n: usize, edges: &[(usize, usize)]) -> (Vec<(usize, usize)>, Vec<usize>) {
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (id, &(u, v)) in edges.iter().enumerate() {
        assert!(u < n && v < n);
        if u == v { continue; }
        adj[u].push((v, id));
        adj[v].push((u, id));
    }
    let mut disc = vec![0usize; n];
    let mut low = vec![0usize; n];
    let mut timer = 0usize;
    let mut bridges = Vec::new();
    let mut art = vec![false; n];
    fn dfs(u: usize, parent_edge: usize, adj: &[Vec<(usize, usize)>], disc: &mut [usize], low: &mut [usize],
           timer: &mut usize, bridges: &mut Vec<(usize, usize)>, art: &mut [bool]) {
        *timer += 1;
        disc[u] = *timer;
        low[u] = *timer;
        let mut children = 0usize;
        for &(v, eid) in &adj[u] {
            if eid == parent_edge { continue; }
            if disc[v] == 0 {
                children += 1;
                dfs(v, eid, adj, disc, low, timer, bridges, art);
                low[u] = low[u].min(low[v]);
                if low[v] > disc[u] { bridges.push((u.min(v), u.max(v))); }
                if parent_edge != usize::MAX && low[v] >= disc[u] { art[u] = true; }
            } else {
                low[u] = low[u].min(disc[v]);
            }
        }
        if parent_edge == usize::MAX && children > 1 { art[u] = true; }
    }
    for v in 0..n {
        if disc[v] == 0 { dfs(v, usize::MAX, &adj, &mut disc, &mut low, &mut timer, &mut bridges, &mut art); }
    }
    bridges.sort_unstable();
    let articulations = (0..n).filter(|&v| art[v]).collect();
    (bridges, articulations)
}
