//! Job-shop scheduling model, schedule verifier, lower bounds, and exact
//! branch-and-bound over Giffler-Thompson active schedules.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobShop { pub jobs: Vec<Vec<(usize, u32)>> }

impl JobShop {
    pub fn new(jobs: Vec<Vec<(usize, u32)>>) -> Self { Self { jobs } }
    pub fn num_jobs(&self) -> usize { self.jobs.len() }
    pub fn num_machines(&self) -> usize {
        self.jobs.iter().flatten().map(|&(m, _)| m + 1).max().unwrap_or(0)
    }
    pub fn total_operations(&self) -> usize { self.jobs.iter().map(|j| j.len()).sum() }
    pub fn lower_bound(&self) -> u32 {
        let m = self.num_machines();
        let mut machine_work = vec![0u32; m];
        for job in &self.jobs {
            for &(machine, dur) in job { machine_work[machine] += dur; }
        }
        let job_max = self.jobs.iter().map(|j| j.iter().map(|&(_, d)| d).sum::<u32>()).max().unwrap_or(0);
        let machine_max = machine_work.into_iter().max().unwrap_or(0);
        job_max.max(machine_max)
    }
    pub fn verify_schedule(&self, starts: &[Vec<u32>]) -> bool {
        if starts.len() != self.jobs.len() { return false; }
        let mut by_machine: Vec<Vec<(u32, u32)>> = vec![Vec::new(); self.num_machines()];
        for (j, job) in self.jobs.iter().enumerate() {
            if starts[j].len() != job.len() { return false; }
            for (k, &(machine, dur)) in job.iter().enumerate() {
                let s = starts[j][k];
                if k > 0 {
                    let &(_, prev_d) = &job[k - 1];
                    if s < starts[j][k - 1].saturating_add(prev_d) { return false; }
                }
                by_machine[machine].push((s, s.saturating_add(dur)));
            }
        }
        for intervals in &mut by_machine {
            intervals.sort_unstable();
            for w in intervals.windows(2) {
                if w[1].0 < w[0].1 { return false; }
            }
        }
        true
    }
    pub fn makespan(&self, starts: &[Vec<u32>]) -> Option<u32> {
        if !self.verify_schedule(starts) { return None; }
        let mut best = 0u32;
        for (j, job) in self.jobs.iter().enumerate() {
            for (k, &(_, dur)) in job.iter().enumerate() {
                best = best.max(starts[j][k] + dur);
            }
        }
        Some(best)
    }
    pub fn solve(&self) -> (u32, Vec<Vec<u32>>) {
        if self.jobs.is_empty() { return (0, Vec::new()); }
        let n = self.jobs.len();
        let m = self.num_machines();
        let mut solver = Solver {
            inst: self,
            best: u32::MAX,
            best_starts: vec![Vec::new(); n],
            starts: self.jobs.iter().map(|j| vec![0u32; j.len()]).collect(),
            next_op: vec![0usize; n],
            job_ready: vec![0u32; n],
            machine_ready: vec![0u32; m],
        };
        solver.search();
        (solver.best, solver.best_starts)
    }
}

struct Solver<'a> {
    inst: &'a JobShop,
    best: u32,
    best_starts: Vec<Vec<u32>>,
    starts: Vec<Vec<u32>>,
    next_op: Vec<usize>,
    job_ready: Vec<u32>,
    machine_ready: Vec<u32>,
}

impl<'a> Solver<'a> {
    fn all_done(&self) -> bool {
        (0..self.inst.num_jobs()).all(|j| self.next_op[j] >= self.inst.jobs[j].len())
    }
    fn lower_bound(&self) -> u32 {
        let mut lb = 0u32;
        for j in 0..self.inst.num_jobs() {
            let rem: u32 = self.inst.jobs[j][self.next_op[j]..].iter().map(|&(_, d)| d).sum();
            lb = lb.max(self.job_ready[j] + rem);
        }
        let m = self.inst.num_machines();
        let mut machine_rem = vec![0u32; m];
        for j in 0..self.inst.num_jobs() {
            for &(machine, dur) in &self.inst.jobs[j][self.next_op[j]..] {
                machine_rem[machine] += dur;
            }
        }
        for machine in 0..m {
            lb = lb.max(self.machine_ready[machine] + machine_rem[machine]);
        }
        lb
    }
    fn search(&mut self) {
        if self.all_done() {
            let makespan = self.job_ready.iter().copied().max().unwrap_or(0)
                .max(self.machine_ready.iter().copied().max().unwrap_or(0));
            if makespan < self.best {
                self.best = makespan;
                self.best_starts = self.starts.clone();
            }
            return;
        }
        if self.lower_bound() >= self.best { return; }
        // Available next operation of each unfinished job: (job, machine, dur, est, ect).
        let mut available: Vec<(usize, usize, u32, u32, u32)> = Vec::new();
        for j in 0..self.inst.num_jobs() {
            let op = self.next_op[j];
            if op < self.inst.jobs[j].len() {
                let (machine, dur) = self.inst.jobs[j][op];
                let est = self.job_ready[j];
                available.push((j, machine, dur, est, est + dur));
            }
        }
        // Giffler-Thompson: pick operation with earliest completion, branch over
        // the conflict set on its machine (operations that could start before it finishes).
        let pivot = *available.iter().min_by_key(|x| (x.4, x.0)).unwrap();
        let pivot_machine = pivot.1;
        let min_ect = pivot.4;
        let mut conflict: Vec<usize> = available.iter()
            .filter(|x| x.1 == pivot_machine && x.3 < min_ect)
            .map(|x| x.0)
            .collect();
        conflict.sort_unstable();
        for &j in &conflict {
            let op = self.next_op[j];
            let (machine, dur) = self.inst.jobs[j][op];
            let start = self.job_ready[j].max(self.machine_ready[machine]);
            let end = start + dur;
            let old_job = self.job_ready[j];
            let old_machine = self.machine_ready[machine];
            self.next_op[j] += 1;
            self.job_ready[j] = end;
            self.machine_ready[machine] = end;
            self.starts[j][op] = start;
            self.search();
            self.next_op[j] -= 1;
            self.job_ready[j] = old_job;
            self.machine_ready[machine] = old_machine;
        }
    }
}
