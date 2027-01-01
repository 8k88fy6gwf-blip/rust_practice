//! CDCL SAT solver with two-watched literals, unit propagation, 1-UIP
//! conflict analysis with backjumping, and a deterministic branching heuristic.

#[derive(Debug, Clone)]
struct Clause { lits: Vec<i32> }

#[derive(Debug, Clone)]
pub struct Cnf { pub num_vars: usize, pub clauses: Vec<Vec<i32>> }

impl Cnf {
    pub fn new(num_vars: usize) -> Self { Self { num_vars, clauses: Vec::new() } }
    pub fn add_clause<I: IntoIterator<Item = i32>>(&mut self, lits: I) {
        self.clauses.push(lits.into_iter().collect());
    }
}

struct Solver {
    n: usize,
    clauses: Vec<Clause>,
    watches: Vec<Vec<usize>>,
    values: Vec<i8>, // -1 unassigned, 0 false, 1 true
    levels: Vec<usize>,
    reasons: Vec<usize>,
    trail: Vec<i32>,
    trail_lim: Vec<usize>,
    qhead: usize,
}

const NO_REASON: usize = usize::MAX;

fn lit_index(lit: i32) -> usize {
    let v = lit.unsigned_abs() as usize;
    if lit > 0 { 2 * v } else { 2 * v + 1 }
}

impl Solver {
    fn current_level(&self) -> usize { self.trail_lim.len() }
    fn lit_val(&self, lit: i32) -> Option<bool> {
        match self.values[lit.unsigned_abs() as usize] {
            -1 => None,
            value => Some((value == 1) == (lit > 0)),
        }
    }
    fn enqueue(&mut self, lit: i32, reason: usize) -> bool {
        let v = lit.unsigned_abs() as usize;
        let desired = if lit > 0 { 1 } else { 0 };
        if self.values[v] != -1 { return self.values[v] == desired; }
        self.values[v] = desired;
        self.levels[v] = self.current_level();
        self.reasons[v] = reason;
        self.trail.push(lit);
        true
    }
    fn add_clause_internal(&mut self, raw: &[i32]) -> Result<usize, bool> {
        let mut lits: Vec<i32> = Vec::new();
        for &lit in raw {
            if lit == 0 { continue; }
            if lits.contains(&-lit) { return Err(true); } // tautology: skip clause
            if !lits.contains(&lit) { lits.push(lit); }
        }
        if lits.is_empty() { return Err(false); } // empty clause => UNSAT
        let cid = self.clauses.len();
        if lits.len() == 1 {
            if !self.enqueue(lits[0], cid) { return Err(false); }
        } else {
            let a = lit_index(lits[0]);
            let b = lit_index(lits[1]);
            self.watches[a].push(cid);
            self.watches[b].push(cid);
        }
        self.clauses.push(Clause { lits });
        Ok(cid)
    }
    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.trail.len() {
            let p = self.trail[self.qhead];
            self.qhead += 1;
            let false_lit = -p;
            let wi = lit_index(false_lit);
            let mut list = std::mem::take(&mut self.watches[wi]);
            let mut i = 0usize;
            while i < list.len() {
                let cid = list[i];
                let pos = if self.clauses[cid].lits[0] == false_lit { Some(0) }
                          else if self.clauses[cid].lits.len() > 1 && self.clauses[cid].lits[1] == false_lit { Some(1) }
                          else { None };
                let Some(pos) = pos else { i += 1; continue; };
                if pos == 0 { self.clauses[cid].lits.swap(0, 1); }
                let other = self.clauses[cid].lits[0];
                let other_val = self.lit_val(other);
                if other_val == Some(true) { i += 1; continue; }
                let mut replacement = None;
                for k in 2..self.clauses[cid].lits.len() {
                    let lit = self.clauses[cid].lits[k];
                    if self.lit_val(lit) != Some(false) { replacement = Some(k); break; }
                }
                if let Some(k) = replacement {
                    self.clauses[cid].lits.swap(1, k);
                    let new_lit = self.clauses[cid].lits[1];
                    self.watches[lit_index(new_lit)].push(cid);
                    list.swap_remove(i);
                } else if other_val == Some(false) {
                    self.watches[wi] = list;
                    return Some(cid);
                } else {
                    let _ = self.enqueue(other, cid);
                    i += 1;
                }
            }
            self.watches[wi] = list;
        }
        None
    }
    fn analyze(&mut self, mut confl: usize) -> (Vec<i32>, usize) {
        let cur = self.current_level();
        let mut learnt = vec![0i32];
        let mut seen = vec![false; self.n + 1];
        let mut path_c = 0usize;
        let mut p: i32 = 0;
        let mut idx = self.trail.len();
        loop {
            let lits = self.clauses[confl].lits.clone();
            let p_var = if p == 0 { 0 } else { p.unsigned_abs() as usize };
            for q in lits {
                let v = q.unsigned_abs() as usize;
                if v == p_var { continue; }
                if !seen[v] && self.levels[v] > 0 {
                    seen[v] = true;
                    if self.levels[v] == cur { path_c += 1; } else { learnt.push(q); }
                }
            }
            p = loop {
                idx -= 1;
                let lit = self.trail[idx];
                if seen[lit.unsigned_abs() as usize] { break lit; }
            };
            let v = p.unsigned_abs() as usize;
            seen[v] = false;
            path_c -= 1;
            if path_c == 0 { learnt[0] = -p; break; }
            let r = self.reasons[v];
            if r == NO_REASON { learnt[0] = -p; break; }
            confl = r;
        }
        let mut bt = 0usize;
        let mut best = 1usize;
        for (i, &lit) in learnt.iter().enumerate().skip(1) {
            let lvl = self.levels[lit.unsigned_abs() as usize];
            if lvl > bt { bt = lvl; best = i; }
        }
        if learnt.len() > 1 { learnt.swap(1, best); }
        (learnt, bt)
    }
    fn backtrack(&mut self, level: usize) {
        let cut = if level == 0 { 0 } else {
            self.trail_lim.get(level).copied().unwrap_or(self.trail.len())
        };
        while self.trail.len() > cut {
            let lit = self.trail.pop().unwrap();
            let v = lit.unsigned_abs() as usize;
            self.values[v] = -1;
            self.levels[v] = 0;
            self.reasons[v] = NO_REASON;
        }
        self.trail_lim.truncate(level);
        self.qhead = self.trail.len();
    }
    fn pick_var(&self) -> Option<usize> {
        (1..=self.n).find(|&v| self.values[v] == -1)
    }
    fn solve(mut self) -> Option<Vec<bool>> {
        loop {
            if let Some(confl) = self.propagate() {
                if self.current_level() == 0 { return None; }
                let (learnt, bt) = self.analyze(confl);
                self.backtrack(bt);
                if learnt.len() == 1 {
                    if !self.enqueue(learnt[0], NO_REASON) { return None; }
                } else {
                    let cid = match self.add_clause_internal(&learnt) {
                        Ok(cid) => cid,
                        Err(false) => return None,
                        Err(true) => continue,
                    };
                    if !self.enqueue(learnt[0], cid) { return None; }
                }
            } else if let Some(v) = self.pick_var() {
                self.trail_lim.push(self.trail.len());
                let lit = v as i32; // deterministic positive phase
                self.enqueue(lit, NO_REASON);
            } else {
                break;
            }
        }
        Some((1..=self.n).map(|v| self.values[v] == 1).collect())
    }
}

pub fn solve_cnf(num_vars: usize, clauses: &[Vec<i32>]) -> Option<Vec<bool>> {
    for c in clauses {
        for &lit in c {
            assert!(lit != 0 && lit.unsigned_abs() as usize <= num_vars, "literals must be in 1..=num_vars");
        }
    }
    let mut solver = Solver {
        n: num_vars,
        clauses: Vec::new(),
        watches: vec![Vec::new(); 2 * (num_vars + 1) + 2],
        values: vec![-1; num_vars + 1],
        levels: vec![0; num_vars + 1],
        reasons: vec![NO_REASON; num_vars + 1],
        trail: Vec::new(),
        trail_lim: Vec::new(),
        qhead: 0,
    };
    for raw in clauses {
        match solver.add_clause_internal(raw) {
            Ok(_) => {}
            Err(true) => continue,
            Err(false) => return None,
        }
    }
    solver.solve()
}

pub fn satisfies(clauses: &[Vec<i32>], model: &[bool]) -> bool {
    clauses.iter().all(|c| c.iter().any(|&lit| {
        let v = lit.unsigned_abs() as usize;
        if v == 0 || v > model.len() { false } else if lit > 0 { model[v - 1] } else { !model[v - 1] }
    }))
}

pub fn cnf_solve(cnf: &Cnf) -> Option<Vec<bool>> { solve_cnf(cnf.num_vars, &cnf.clauses) }
