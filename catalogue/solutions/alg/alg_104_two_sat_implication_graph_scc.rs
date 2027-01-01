//! 2-SAT solver via implication graph and Kosaraju SCC decomposition.

fn node(lit: i32) -> usize {
    let v = lit.unsigned_abs() as usize - 1;
    if lit > 0 { 2 * v } else { 2 * v + 1 }
}

fn add_implication(g: &mut Vec<Vec<usize>>, from: i32, to: i32) {
    g[node(from)].push(node(to));
}

fn kosaraju(g: &[Vec<usize>], rg: &[Vec<usize>]) -> Vec<usize> {
    let n = g.len();
    let mut used = vec![false; n];
    let mut order = Vec::with_capacity(n);
    fn dfs1(u: usize, g: &[Vec<usize>], used: &mut [bool], order: &mut Vec<usize>) {
        used[u] = true;
        for &v in &g[u] { if !used[v] { dfs1(v, g, used, order); } }
        order.push(u);
    }
    for v in 0..n { if !used[v] { dfs1(v, g, &mut used, &mut order); } }
    let mut comp = vec![usize::MAX; n];
    fn dfs2(u: usize, cid: usize, rg: &[Vec<usize>], comp: &mut [usize]) {
        comp[u] = cid;
        for &v in &rg[u] { if comp[v] == usize::MAX { dfs2(v, cid, rg, comp); } }
    }
    let mut cid = 0usize;
    for &v in order.iter().rev() {
        if comp[v] == usize::MAX {
            dfs2(v, cid, rg, &mut comp);
            cid += 1;
        }
    }
    comp
}

pub fn solve_2sat(num_vars: usize, clauses: &[(i32, i32)]) -> Option<Vec<bool>> {
    for &(a, b) in clauses {
        assert!(a != 0 && b != 0 && a.unsigned_abs() as usize <= num_vars && b.unsigned_abs() as usize <= num_vars);
    }
    let n = 2 * num_vars;
    let mut g = vec![Vec::new(); n];
    let mut rg = vec![Vec::new(); n];
    for &(a, b) in clauses {
        add_implication(&mut g, -a, b);
        add_implication(&mut g, -b, a);
    }
    for u in 0..n { for &v in &g[u] { rg[v].push(u); } }
    let comp = kosaraju(&g, &rg);
    let mut assign = vec![false; num_vars];
    for v in 0..num_vars {
        if comp[2 * v] == comp[2 * v + 1] { return None; }
        assign[v] = comp[2 * v] > comp[2 * v + 1];
    }
    Some(assign)
}

pub fn satisfies(clauses: &[(i32, i32)], assignment: &[bool]) -> bool {
    clauses.iter().all(|&(a, b)| {
        let val = |lit: i32| {
            let x = assignment[lit.unsigned_abs() as usize - 1];
            if lit > 0 { x } else { !x }
        };
        val(a) || val(b)
    })
}
