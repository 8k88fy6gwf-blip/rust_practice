//! Local submission grader for the 200-project Must-Do Rust Projects Master Catalogue.
//!
//! Compiles each submitted project core module with `rustc --test -O` against its
//! hidden test harness, measures execution time, surfaces compiler/assertion
//! diagnostics, and provides progressive hints, exercises, and references.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

const ALL_TIERS: &[&str] = &[
    "tier0", "tier1", "tier2", "tier3", "tier4", "tier5", "tier_god", "lc", "alg",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Project {
    id: String,
    code: String,
    tier: String,
    #[serde(default)]
    sub_tier: Option<String>,
    title: String,
    summary: String,
    concepts: String,
    stack: String,
    stretch_label: String,
    stretch: String,
    submission: String,
    template: String,
    tests: String,
    solution: String,
    tier_doc: String,
    time_limit_ms: u64,
    hints: Vec<String>,
    exercises: Vec<String>,
    references: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    projects: Vec<Project>,
}

#[derive(Debug, Clone, Serialize)]
struct GradeResult {
    id: String,
    code: String,
    tier: String,
    title: String,
    status: String,
    correct: bool,
    target_met: bool,
    tests_passed: usize,
    tests_total: usize,
    time_limit_ms: u64,
    elapsed_ms: Option<f64>,
    warnings: Vec<String>,
    details: Vec<String>,
    hints: Vec<String>,
}

fn grader_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn catalogue_dir() -> PathBuf {
    grader_dir()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(".."))
}

fn repo_root() -> PathBuf {
    catalogue_dir()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn manifest_path() -> PathBuf {
    grader_dir().join("manifest.json")
}

fn load_manifest() -> Result<Vec<Project>, String> {
    let text =
        fs::read_to_string(manifest_path()).map_err(|e| format!("cannot read manifest: {e}"))?;
    let m: Manifest = serde_json::from_str(&text).map_err(|e| format!("bad manifest: {e}"))?;
    Ok(m.projects)
}

fn submissions_dir(override_dir: Option<&str>) -> PathBuf {
    if let Some(d) = override_dir {
        return PathBuf::from(d);
    }
    if let Ok(d) = env::var("CATALOGUE_SUBMISSIONS") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    repo_root().join("submissions").join("catalogue")
}

fn valid_tier(tier: &str) -> bool {
    tier == "all" || ALL_TIERS.contains(&tier)
}

fn tier_display(tier: &str) -> &'static str {
    match tier {
        "tier0" => "Tier 0 (Fluency Ramp)",
        "tier1" => "Tier 1 (Foundations)",
        "tier2" => "Tier 2 (Production)",
        "tier3" => "Tier 3 (Interop & Domains)",
        "tier4" => "Tier 4 (Unsafe & Internals)",
        "tier5" => "Tier 5 (Grandmaster)",
        "tier_god" => "Tier God (Frontier)",
        "lc" => "LeetCode Tier",
        "alg" => "Algorithms Hall of Fame",
        _ => "Unknown Tier",
    }
}

fn project_submitted(p: &Project, sub_dir: &Path) -> bool {
    sub_dir.join(&p.submission).exists()
}

fn find_projects<'a>(projects: &'a [Project], query: &str) -> Vec<&'a Project> {
    let q = query.trim().to_lowercase();
    let mut exact = Vec::new();
    let mut loose = Vec::new();
    for p in projects {
        let id_l = p.id.to_lowercase();
        let code_l = p.code.to_lowercase();
        let code_no_zero = code_l.trim_start_matches('0');
        let stem = Path::new(&p.submission)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if q == id_l
            || q == code_l
            || (!code_no_zero.is_empty() && q == code_no_zero && !code_l.contains('.'))
            || q == stem
        {
            exact.push(p);
        } else if id_l.contains(&q)
            || code_l.contains(&q)
            || p.title.to_lowercase().contains(&q)
            || p.concepts.to_lowercase().contains(&q)
        {
            loose.push(p);
        }
    }
    if exact.is_empty() {
        loose
    } else {
        exact
    }
}

fn select_projects<'a>(
    projects: &'a [Project],
    tier: &str,
    project_q: Option<&str>,
    include_missing: bool,
    sub_dir: &Path,
) -> Vec<&'a Project> {
    if let Some(q) = project_q {
        let mut selected = Vec::new();
        let mut seen = HashSet::new();
        for part in q.split(',') {
            for p in find_projects(projects, part) {
                if tier != "all" && p.tier != tier {
                    continue;
                }
                if seen.insert(p.id.clone()) {
                    selected.push(p);
                }
            }
        }
        return selected;
    }
    projects
        .iter()
        .filter(|p| tier == "all" || p.tier == tier)
        .filter(|p| include_missing || project_submitted(p, sub_dir))
        .collect()
}

fn cmd_list(projects: &[Project], tier: &str, only_submitted: bool, sub_dir: &Path) -> i32 {
    let mut count = 0;
    for p in projects {
        if tier != "all" && p.tier != tier {
            continue;
        }
        let sub = project_submitted(p, sub_dir);
        if only_submitted && !sub {
            continue;
        }
        let mark = if sub { "x" } else { " " };
        let sub_tag = p
            .sub_tier
            .as_deref()
            .map(|s| format!(" [{s}]"))
            .unwrap_or_default();
        println!(
            "[{}] {:<7} {:<9} {:<56} {}{}",
            mark, p.code, p.tier, p.id, p.title, sub_tag
        );
        count += 1;
    }
    println!("\n{count} project(s) listed.");
    0
}

fn cmd_info(projects: &[Project], query: &str) -> i32 {
    let found = find_projects(projects, query);
    if found.is_empty() {
        eprintln!("no project matched {query:?}");
        return 1;
    }
    for p in found {
        println!("[{}] {} — {}", p.code, p.title, tier_display(&p.tier));
        if let Some(st) = &p.sub_tier {
            println!("  Sub-tier:    {st}");
        }
        println!("  ID:          {}", p.id);
        println!("  Summary:     {}", p.summary);
        println!("  Concepts:    {}", p.concepts);
        println!("  Stack:       {}", p.stack);
        println!("  {}: {}", p.stretch_label, p.stretch);
        println!("  Guide:       catalogue/{}", p.tier_doc);
        println!("  Template:    catalogue/{}", p.template);
        println!("  Submission:  submissions/catalogue/{}", p.submission);
        println!("  Time budget: {} ms", p.time_limit_ms);
        println!("  Exercises:");
        for (i, ex) in p.exercises.iter().enumerate() {
            println!("    {}. {ex}", i + 1);
        }
        println!("  References:");
        for r in &p.references {
            println!("    - {r}");
        }
        println!();
    }
    0
}

fn cmd_hint(projects: &[Project], query: &str, level: &str) -> i32 {
    let found = find_projects(projects, query);
    if found.is_empty() {
        eprintln!("no project matched {query:?}");
        return 1;
    }
    for p in found {
        println!("[{}] {} ({})", p.code, p.title, p.id);
        match level {
            "1" | "2" | "3" => {
                let idx = level.parse::<usize>().unwrap_or(1) - 1;
                if let Some(h) = p.hints.get(idx) {
                    println!("  Hint {level}: {h}");
                } else {
                    println!("  Hint {level}: (not available)");
                }
            }
            "all" => {
                for (i, h) in p.hints.iter().enumerate() {
                    println!("  Hint {}: {h}", i + 1);
                }
            }
            _ => {
                eprintln!("invalid --level {level:?} (expected 1, 2, 3, or all)");
                return 2;
            }
        }
        println!("  Guide: catalogue/{}", p.tier_doc);
        println!();
    }
    0
}

fn cmd_init(
    projects: &[Project],
    tier: &str,
    project_q: Option<&str>,
    force: bool,
    sub_dir: &Path,
) -> i32 {
    let selected = select_projects(projects, tier, project_q, true, sub_dir);
    if selected.is_empty() {
        eprintln!("no project matched selection");
        return 1;
    }
    let mut created = 0;
    let mut skipped = 0;
    for p in selected {
        let tpl = catalogue_dir().join(&p.template);
        let dest = sub_dir.join(&p.submission);
        if let Some(parent) = dest.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("error creating {}: {e}", parent.display());
                return 1;
            }
        }
        if dest.exists() && !force {
            skipped += 1;
            continue;
        }
        if let Err(e) = fs::copy(&tpl, &dest) {
            eprintln!("error copying {} -> {}: {e}", tpl.display(), dest.display());
            return 1;
        }
        created += 1;
        let shown = dest.strip_prefix(repo_root()).unwrap_or(&dest);
        println!("created {}", shown.display());
    }
    println!("init done: {created} created, {skipped} existing skipped");
    0
}

struct CmdOutput {
    status: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
}

fn read_pipe<R: Read + Send + 'static>(mut pipe: R) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut buf = String::new();
        let _ = pipe.read_to_string(&mut buf);
        buf
    })
}

fn run_with_timeout(mut cmd: Command, timeout: Duration) -> Result<CmdOutput, String> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("failed to spawn: {e}"))?;
    let out_handle = child.stdout.take().map(read_pipe);
    let err_handle = child.stderr.take().map(read_pipe);
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code(),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(e) => return Err(format!("wait failed: {e}")),
        }
    };
    let stdout = out_handle.and_then(|h| h.join().ok()).unwrap_or_default();
    let stderr = err_handle.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok(CmdOutput {
        status,
        stdout,
        stderr,
        timed_out,
    })
}

fn make_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = env::temp_dir().join(format!("{prefix}_{pid}_{n}"));
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create temp dir: {e}"))?;
    Ok(dir)
}

fn parse_test_counts(output: &str) -> (usize, usize) {
    let mut passed = 0usize;
    let mut failed = 0usize;
    for line in output.lines() {
        let t = line.trim();
        if t.starts_with("test ") && t.ends_with("... ok") {
            passed += 1;
        } else if t.starts_with("test ") && t.ends_with("... FAILED") {
            failed += 1;
        }
    }
    (passed, passed + failed)
}

fn extract_warnings(stderr: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in stderr.lines() {
        if line.starts_with("warning:") && !line.contains("generated ") {
            out.push(line.to_string());
        }
    }
    out
}

fn build_harness(user_src: &str, test_src: &str) -> String {
    format!(
        "{user_src}\n\n#[cfg(test)]\nmod __catalogue_grader_tests {{\n    use super::*;\n{test_src}\n}}\n"
    )
}

fn grade_source(p: &Project, user_src: &str, rustc: &str) -> GradeResult {
    let test_path = catalogue_dir().join(&p.tests);
    let test_src = match fs::read_to_string(&test_path) {
        Ok(s) => s,
        Err(e) => {
            return GradeResult {
                id: p.id.clone(),
                code: p.code.clone(),
                tier: p.tier.clone(),
                title: p.title.clone(),
                status: "HARNESS_ERROR".to_string(),
                correct: false,
                target_met: false,
                tests_passed: 0,
                tests_total: 0,
                time_limit_ms: p.time_limit_ms,
                elapsed_ms: None,
                warnings: Vec::new(),
                details: vec![format!("missing hidden tests {}: {e}", test_path.display())],
                hints: p.hints.clone(),
            };
        }
    };

    let td = match make_temp_dir("cat_grade") {
        Ok(d) => d,
        Err(e) => {
            return GradeResult {
                id: p.id.clone(),
                code: p.code.clone(),
                tier: p.tier.clone(),
                title: p.title.clone(),
                status: "HARNESS_ERROR".to_string(),
                correct: false,
                target_met: false,
                tests_passed: 0,
                tests_total: 0,
                time_limit_ms: p.time_limit_ms,
                elapsed_ms: None,
                warnings: Vec::new(),
                details: vec![e],
                hints: p.hints.clone(),
            };
        }
    };

    let harness_path = td.join("harness.rs");
    let bin_path = td.join("harness_bin");
    let harness_src = build_harness(user_src, &test_src);
    if let Err(e) = fs::write(&harness_path, harness_src) {
        let _ = fs::remove_dir_all(&td);
        return GradeResult {
            id: p.id.clone(),
            code: p.code.clone(),
            tier: p.tier.clone(),
            title: p.title.clone(),
            status: "HARNESS_ERROR".to_string(),
            correct: false,
            target_met: false,
            tests_passed: 0,
            tests_total: 0,
            time_limit_ms: p.time_limit_ms,
            elapsed_ms: None,
            warnings: Vec::new(),
            details: vec![format!("failed writing harness: {e}")],
            hints: p.hints.clone(),
        };
    }

    let mut compile_cmd = Command::new(rustc);
    compile_cmd
        .arg("--edition")
        .arg("2021")
        .arg("--test")
        .arg("-O")
        .arg(&harness_path)
        .arg("-o")
        .arg(&bin_path);
    let comp = match run_with_timeout(compile_cmd, Duration::from_secs(30)) {
        Ok(c) => c,
        Err(e) => {
            let _ = fs::remove_dir_all(&td);
            return GradeResult {
                id: p.id.clone(),
                code: p.code.clone(),
                tier: p.tier.clone(),
                title: p.title.clone(),
                status: "HARNESS_ERROR".to_string(),
                correct: false,
                target_met: false,
                tests_passed: 0,
                tests_total: 0,
                time_limit_ms: p.time_limit_ms,
                elapsed_ms: None,
                warnings: Vec::new(),
                details: vec![e],
                hints: p.hints.clone(),
            };
        }
    };

    if comp.timed_out {
        let _ = fs::remove_dir_all(&td);
        return GradeResult {
            id: p.id.clone(),
            code: p.code.clone(),
            tier: p.tier.clone(),
            title: p.title.clone(),
            status: "COMPILE_TIMEOUT".to_string(),
            correct: false,
            target_met: false,
            tests_passed: 0,
            tests_total: 0,
            time_limit_ms: p.time_limit_ms,
            elapsed_ms: None,
            warnings: Vec::new(),
            details: vec!["rustc timed out after 30s".to_string()],
            hints: p.hints.clone(),
        };
    }

    let warnings = extract_warnings(&comp.stderr);
    if comp.status != Some(0) {
        let _ = fs::remove_dir_all(&td);
        let excerpt: Vec<String> = comp.stderr.lines().take(25).map(String::from).collect();
        let mut hints = p.hints.clone();
        hints.push(
            "Check that all required public types/function signatures match the template."
                .to_string(),
        );
        return GradeResult {
            id: p.id.clone(),
            code: p.code.clone(),
            tier: p.tier.clone(),
            title: p.title.clone(),
            status: "COMPILE_ERROR".to_string(),
            correct: false,
            target_met: false,
            tests_passed: 0,
            tests_total: 0,
            time_limit_ms: p.time_limit_ms,
            elapsed_ms: None,
            warnings,
            details: excerpt,
            hints,
        };
    }

    let mut run_cmd = Command::new(&bin_path);
    run_cmd.arg("--test-threads=1").arg("--nocapture");
    let start = Instant::now();
    let run_timeout = Duration::from_millis(p.time_limit_ms.max(2000) * 3);
    let run = run_with_timeout(run_cmd, run_timeout);
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let _ = fs::remove_dir_all(&td);

    let run = match run {
        Ok(r) => r,
        Err(e) => {
            return GradeResult {
                id: p.id.clone(),
                code: p.code.clone(),
                tier: p.tier.clone(),
                title: p.title.clone(),
                status: "HARNESS_ERROR".to_string(),
                correct: false,
                target_met: false,
                tests_passed: 0,
                tests_total: 0,
                time_limit_ms: p.time_limit_ms,
                elapsed_ms: None,
                warnings,
                details: vec![e],
                hints: p.hints.clone(),
            };
        }
    };

    if run.timed_out {
        return GradeResult {
            id: p.id.clone(),
            code: p.code.clone(),
            tier: p.tier.clone(),
            title: p.title.clone(),
            status: "TIMEOUT".to_string(),
            correct: false,
            target_met: false,
            tests_passed: 0,
            tests_total: 0,
            time_limit_ms: p.time_limit_ms,
            elapsed_ms: Some(elapsed_ms),
            warnings,
            details: vec![format!("test binary timed out after {:?}", run_timeout)],
            hints: p.hints.clone(),
        };
    }

    let (passed, total) = parse_test_counts(&run.stdout);
    let correct = run.status == Some(0) && total > 0 && passed == total;
    let target_met = correct && elapsed_ms <= p.time_limit_ms as f64;
    let status = if correct { "PASS" } else { "FAIL" }.to_string();
    let mut details = Vec::new();
    if !correct {
        for line in run.stdout.lines().chain(run.stderr.lines()) {
            let t = line.trim();
            if t.contains("FAILED")
                || t.contains("panicked at")
                || t.starts_with("left:")
                || t.starts_with("right:")
                || t.starts_with("assertion")
                || t.contains("not yet implemented")
            {
                details.push(t.to_string());
            }
        }
        if details.is_empty() {
            details = run.stdout.lines().take(20).map(String::from).collect();
        }
    }
    let mut hints = Vec::new();
    if !correct {
        hints.extend(p.hints.iter().cloned());
    } else if !target_met {
        hints.push(format!(
            "Correct, but {elapsed_ms:.1} ms exceeded budget {} ms. Reduce allocations or tighten complexity.",
            p.time_limit_ms
        ));
    }

    GradeResult {
        id: p.id.clone(),
        code: p.code.clone(),
        tier: p.tier.clone(),
        title: p.title.clone(),
        status,
        correct,
        target_met,
        tests_passed: passed,
        tests_total: total,
        time_limit_ms: p.time_limit_ms,
        elapsed_ms: Some(elapsed_ms),
        warnings,
        details,
        hints,
    }
}

fn grade_one(p: &Project, sub_dir: &Path, rustc: &str) -> GradeResult {
    let path = sub_dir.join(&p.submission);
    let Ok(src) = fs::read_to_string(&path) else {
        return GradeResult {
            id: p.id.clone(),
            code: p.code.clone(),
            tier: p.tier.clone(),
            title: p.title.clone(),
            status: "MISSING".to_string(),
            correct: false,
            target_met: false,
            tests_passed: 0,
            tests_total: 0,
            time_limit_ms: p.time_limit_ms,
            elapsed_ms: None,
            warnings: Vec::new(),
            details: vec![format!("missing submission {}", path.display())],
            hints: vec![format!(
                "Run `./catalogue/project_grader/pgrade init --project {}` to scaffold.",
                p.code
            )],
        };
    };
    grade_source(p, &src, rustc)
}

fn grade_many(
    selected: &[&Project],
    jobs: usize,
    eval: impl Fn(&Project) -> GradeResult + Sync,
) -> Vec<GradeResult> {
    let n = selected.len();
    let workers = jobs.max(1).min(n.max(1));
    if workers <= 1 {
        return selected.iter().map(|p| eval(p)).collect();
    }
    let next_idx = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<GradeResult>>> = Mutex::new(vec![None; n]);
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                if idx >= n {
                    break;
                }
                let res = eval(selected[idx]);
                if let Ok(mut guard) = slots.lock() {
                    guard[idx] = Some(res);
                }
            });
        }
    });
    slots
        .into_inner()
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .collect()
}

fn print_result(r: &GradeResult) {
    let time_s = r
        .elapsed_ms
        .map(|ms| format!("{ms:.1} ms / {} ms", r.time_limit_ms))
        .unwrap_or_else(|| "-".to_string());
    let warn_s = if r.warnings.is_empty() {
        String::new()
    } else {
        format!(" [{} warn]", r.warnings.len())
    };
    println!(
        "[{:<13}] {:<7} {:<56} ({}/{}) {}{}",
        r.status, r.code, r.id, r.tests_passed, r.tests_total, time_s, warn_s
    );
    if r.status != "PASS" {
        for d in r.details.iter().take(6) {
            println!("    ! {d}");
        }
        if let Some(h) = r.hints.first() {
            println!("    hint: {h}");
        }
    }
}

fn progress_bar(frac: f64, width: usize) -> String {
    let filled = ((frac.clamp(0.0, 1.0)) * width as f64).round() as usize;
    format!("{}{}", "#".repeat(filled), ".".repeat(width - filled))
}

struct GradeOpts<'a> {
    tier: &'a str,
    project_q: Option<&'a str>,
    include_all: bool,
    as_json: bool,
    jobs: usize,
    rustc: &'a str,
    sub_dir: &'a Path,
}

fn cmd_grade(projects: &[Project], opts: GradeOpts<'_>) -> i32 {
    let GradeOpts {
        tier,
        project_q,
        include_all,
        as_json,
        jobs,
        rustc,
        sub_dir,
    } = opts;
    let selected = if project_q.is_none() && !include_all {
        select_projects(projects, tier, None, false, sub_dir)
    } else {
        select_projects(projects, tier, project_q, true, sub_dir)
    };
    if selected.is_empty() {
        println!(
            "No submissions found. Run `./catalogue/project_grader/pgrade init --tier {tier}` to start."
        );
        return 1;
    }
    let results = grade_many(&selected, jobs, |p| grade_one(p, sub_dir, rustc));
    if as_json {
        println!("{}", serde_json::to_string_pretty(&results).unwrap());
    } else {
        for r in &results {
            print_result(r);
        }
        let passed = results.iter().filter(|r| r.status == "PASS").count();
        let targets = results.iter().filter(|r| r.target_met).count();
        println!(
            "\nSummary: {passed}/{} passed ({targets} within time budget)",
            results.len()
        );
    }
    if results.iter().all(|r| r.status == "PASS") {
        0
    } else {
        1
    }
}

fn cmd_dashboard(
    projects: &[Project],
    tier: &str,
    as_json: bool,
    jobs: usize,
    rustc: &str,
    sub_dir: &Path,
) -> i32 {
    let tiers_to_show: Vec<&str> = if tier == "all" {
        ALL_TIERS.to_vec()
    } else {
        vec![tier]
    };
    let submitted: Vec<&Project> = select_projects(projects, tier, None, false, sub_dir);
    let results = grade_many(&submitted, jobs, |p| grade_one(p, sub_dir, rustc));
    let mut by_id: BTreeMap<&str, &GradeResult> = BTreeMap::new();
    for r in &results {
        by_id.insert(r.id.as_str(), r);
    }

    let mut summary_json = BTreeMap::new();
    let mut total_all = 0usize;
    let mut sub_all = 0usize;
    let mut pass_all = 0usize;

    if !as_json {
        println!("Must-Do Rust Projects — 200-Project Catalogue Dashboard\n");
    }
    for t in &tiers_to_show {
        let t_projects: Vec<&Project> = projects.iter().filter(|p| p.tier == *t).collect();
        let total = t_projects.len();
        let sub = t_projects
            .iter()
            .filter(|p| project_submitted(p, sub_dir))
            .count();
        let passed = t_projects
            .iter()
            .filter(|p| by_id.get(p.id.as_str()).is_some_and(|r| r.status == "PASS"))
            .count();
        total_all += total;
        sub_all += sub;
        pass_all += passed;
        let frac = if total > 0 {
            passed as f64 / total as f64
        } else {
            0.0
        };
        if !as_json {
            println!(
                "{:<28} {:>3}/{:<3} sub  {:>3}/{:<3} pass ({:>3.0}%)  [{}]",
                tier_display(t),
                sub,
                total,
                passed,
                total,
                frac * 100.0,
                progress_bar(frac, 20)
            );
        }
        summary_json.insert(
            (*t).to_string(),
            serde_json::json!({
                "total": total,
                "submitted": sub,
                "passed": passed,
            }),
        );
    }

    if as_json {
        let payload = serde_json::json!({
            "tiers": summary_json,
            "total": total_all,
            "submitted": sub_all,
            "passed": pass_all,
            "results": results,
        });
        println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    } else if tiers_to_show.len() > 1 {
        let frac = if total_all > 0 {
            pass_all as f64 / total_all as f64
        } else {
            0.0
        };
        println!(
            "\n{:<28} {:>3}/{:<3} sub  {:>3}/{:<3} pass ({:>3.0}%)  [{}]",
            "Total",
            sub_all,
            total_all,
            pass_all,
            total_all,
            frac * 100.0,
            progress_bar(frac, 20)
        );
    }
    0
}

fn cmd_selfcheck(projects: &[Project], tier: &str, quick: bool, jobs: usize, rustc: &str) -> i32 {
    let selected: Vec<&Project> = if quick {
        let mut picks = Vec::new();
        for t in ALL_TIERS {
            if tier != "all" && *t != tier {
                continue;
            }
            if let Some(p) = projects.iter().find(|p| p.tier == *t) {
                picks.push(p);
            }
        }
        picks
    } else {
        projects
            .iter()
            .filter(|p| tier == "all" || p.tier == tier)
            .collect()
    };

    let results = grade_many(&selected, jobs, |p| {
        let sol_path = catalogue_dir().join(&p.solution);
        match fs::read_to_string(&sol_path) {
            Ok(src) => grade_source(p, &src, rustc),
            Err(e) => GradeResult {
                id: p.id.clone(),
                code: p.code.clone(),
                tier: p.tier.clone(),
                title: p.title.clone(),
                status: "MISSING".to_string(),
                correct: false,
                target_met: false,
                tests_passed: 0,
                tests_total: 0,
                time_limit_ms: p.time_limit_ms,
                elapsed_ms: None,
                warnings: Vec::new(),
                details: vec![format!("missing solution {}: {e}", sol_path.display())],
                hints: Vec::new(),
            },
        }
    });

    let mut failed = 0usize;
    for r in &results {
        if r.status != "PASS" {
            failed += 1;
            print_result(r);
        }
    }
    println!(
        "selfcheck: {}/{} reference solutions PASSED (failed: {failed})",
        results.len() - failed,
        results.len()
    );
    if failed == 0 {
        0
    } else {
        1
    }
}

fn take_opt(args: &[String], i: &mut usize, name: &str) -> Option<Option<String>> {
    let a = &args[*i];
    if a == name {
        if *i + 1 < args.len() {
            *i += 1;
            return Some(Some(args[*i].clone()));
        }
        return Some(None);
    }
    if let Some(v) = a.strip_prefix(&format!("{name}=")) {
        return Some(Some(v.to_string()));
    }
    None
}

fn print_help() {
    println!(
        r#"pgrade — local grader for the 200-project Must-Do Rust Projects Master Catalogue

USAGE:
  ./catalogue/project_grader/pgrade <command> [options]

COMMANDS:
  list [--tier TIER] [--submitted]
      List projects across all 9 tiers (tier0, tier1, tier2, tier3, tier4, tier5, tier_god, lc, alg, all).
  info <id|code|query>
      Display full specification, concepts, stack, exercises, and references.
  hint <id|code|query> [--level 1|2|3|all]
      Display progressive hints without spoiling the full solution.
  init [--tier TIER] [--project <id,code,query>] [--force]
      Copy starter skeletons into submissions/catalogue/.
  grade [--tier TIER] [--project <id,code,query>] [--all] [--json] [--jobs N]
      Compile and test submitted project core modules against hidden tests.
  dashboard [--tier TIER] [--json] [--jobs N]
      Show per-tier progress bars and pass counts.
  selfcheck [--tier TIER] [--quick] [--jobs N]
      Verify reference solutions pass their hidden tests (--quick tests 1 per tier).

GLOBAL OPTIONS:
  --submissions DIR   Override submissions directory (or CATALOGUE_SUBMISSIONS env)
  --rustc PATH        rustc executable (default: rustc)
  --help, -h          Show this help"#
    );
}

fn main() {
    let raw: Vec<String> = env::args().skip(1).collect();
    if raw
        .iter()
        .any(|a| a == "--help" || a == "-h" || a == "help")
    {
        print_help();
        std::process::exit(0);
    }

    let mut sub_override: Option<String> = None;
    let mut rustc = "rustc".to_string();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if let Some(v) = take_opt(&raw, &mut i, "--submissions") {
            sub_override = v;
        } else if let Some(v) = take_opt(&raw, &mut i, "--rustc") {
            if let Some(r) = v {
                rustc = r;
            }
        } else {
            rest.push(raw[i].clone());
        }
        i += 1;
    }

    if rest.is_empty() {
        print_help();
        std::process::exit(2);
    }

    let projects = match load_manifest() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let sub_dir = submissions_dir(sub_override.as_deref());
    let cmd = rest[0].as_str();
    let args = &rest[1..];

    let code = match cmd {
        "list" => {
            let mut tier = "all".to_string();
            let mut only_sub = false;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--tier") {
                    tier = v;
                } else if args[i] == "--submitted" {
                    only_sub = true;
                }
                i += 1;
            }
            if !valid_tier(&tier) {
                eprintln!("invalid --tier {tier:?}");
                2
            } else {
                cmd_list(&projects, &tier, only_sub, &sub_dir)
            }
        }
        "info" => {
            if args.is_empty() {
                eprintln!("usage: pgrade info <id|code|query>");
                2
            } else {
                cmd_info(&projects, &args[0])
            }
        }
        "hint" => {
            if args.is_empty() {
                eprintln!("usage: pgrade hint <id|code|query> [--level 1|2|3|all]");
                2
            } else {
                let query = &args[0];
                let mut level = "1".to_string();
                let mut i = 1;
                while i < args.len() {
                    if let Some(Some(v)) = take_opt(args, &mut i, "--level") {
                        level = v;
                    }
                    i += 1;
                }
                cmd_hint(&projects, query, &level)
            }
        }
        "init" => {
            let mut tier = "all".to_string();
            let mut project_q: Option<String> = None;
            let mut force = false;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--tier") {
                    tier = v;
                } else if let Some(v) = take_opt(args, &mut i, "--project") {
                    project_q = v;
                } else if args[i] == "--force" {
                    force = true;
                }
                i += 1;
            }
            if !valid_tier(&tier) {
                eprintln!("invalid --tier {tier:?}");
                2
            } else {
                cmd_init(&projects, &tier, project_q.as_deref(), force, &sub_dir)
            }
        }
        "grade" => {
            let mut tier = "all".to_string();
            let mut project_q: Option<String> = None;
            let mut include_all = false;
            let mut as_json = false;
            let mut jobs = 4usize;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--tier") {
                    tier = v;
                } else if let Some(v) = take_opt(args, &mut i, "--project") {
                    project_q = v;
                } else if let Some(Some(v)) = take_opt(args, &mut i, "--jobs") {
                    jobs = v.parse().unwrap_or(1).max(1);
                } else if args[i] == "--all" {
                    include_all = true;
                } else if args[i] == "--json" {
                    as_json = true;
                }
                i += 1;
            }
            if !valid_tier(&tier) {
                eprintln!("invalid --tier {tier:?}");
                2
            } else {
                cmd_grade(
                    &projects,
                    GradeOpts {
                        tier: &tier,
                        project_q: project_q.as_deref(),
                        include_all,
                        as_json,
                        jobs,
                        rustc: &rustc,
                        sub_dir: &sub_dir,
                    },
                )
            }
        }
        "dashboard" => {
            let mut tier = "all".to_string();
            let mut as_json = false;
            let mut jobs = 4usize;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--tier") {
                    tier = v;
                } else if let Some(Some(v)) = take_opt(args, &mut i, "--jobs") {
                    jobs = v.parse().unwrap_or(1).max(1);
                } else if args[i] == "--json" {
                    as_json = true;
                }
                i += 1;
            }
            if !valid_tier(&tier) {
                eprintln!("invalid --tier {tier:?}");
                2
            } else {
                cmd_dashboard(&projects, &tier, as_json, jobs, &rustc, &sub_dir)
            }
        }
        "selfcheck" => {
            let mut tier = "all".to_string();
            let mut quick = false;
            let mut jobs = 4usize;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--tier") {
                    tier = v;
                } else if let Some(Some(v)) = take_opt(args, &mut i, "--jobs") {
                    jobs = v.parse().unwrap_or(1).max(1);
                } else if args[i] == "--quick" {
                    quick = true;
                }
                i += 1;
            }
            if !valid_tier(&tier) {
                eprintln!("invalid --tier {tier:?}");
                2
            } else {
                cmd_selfcheck(&projects, &tier, quick, jobs, &rustc)
            }
        }
        other => {
            eprintln!("unknown command {other:?}");
            2
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project() -> Project {
        Project {
            id: "t0_01_sample".to_string(),
            code: "0.01".to_string(),
            tier: "tier0".to_string(),
            sub_tier: None,
            title: "Sample Project".to_string(),
            summary: "A test project".to_string(),
            concepts: "loops, match".to_string(),
            stack: "std only".to_string(),
            stretch_label: "Stretch".to_string(),
            stretch: "CLI args".to_string(),
            submission: "tier0/t0_01_sample.rs".to_string(),
            template: "templates/tier0/t0_01_sample.rs".to_string(),
            tests: "tests/tier0/t0_01_sample.rs".to_string(),
            solution: "solutions/tier0/t0_01_sample.rs".to_string(),
            tier_doc: "tiers/tier_0_fluency_ramp.md".to_string(),
            time_limit_ms: 1000,
            hints: vec!["h1".to_string(), "h2".to_string(), "h3".to_string()],
            exercises: vec!["ex1".to_string()],
            references: vec!["ref1".to_string()],
        }
    }

    #[test]
    fn find_projects_matches_code_id_and_title() {
        let ps = vec![
            sample_project(),
            Project {
                id: "p005_mini_redis".to_string(),
                code: "05".to_string(),
                tier: "tier1".to_string(),
                title: "Mini-Redis".to_string(),
                ..sample_project()
            },
        ];
        assert_eq!(find_projects(&ps, "0.01")[0].id, "t0_01_sample");
        assert_eq!(find_projects(&ps, "5")[0].id, "p005_mini_redis");
        assert_eq!(find_projects(&ps, "05")[0].id, "p005_mini_redis");
        assert_eq!(find_projects(&ps, "redis")[0].id, "p005_mini_redis");
        assert!(find_projects(&ps, "nope").is_empty());
    }

    #[test]
    fn parse_test_counts_reads_rustc_output() {
        let out = "running 3 tests\ntest a ... ok\ntest b ... FAILED\ntest c ... ok\n";
        assert_eq!(parse_test_counts(out), (2, 3));
    }

    #[test]
    fn progress_bar_bounds() {
        assert_eq!(progress_bar(0.0, 10), "..........");
        assert_eq!(progress_bar(1.0, 10), "##########");
        assert_eq!(progress_bar(0.5, 10), "#####.....");
        assert_eq!(progress_bar(1.5, 10), "##########");
    }

    #[test]
    fn valid_tier_checks_all_nine_tiers() {
        for t in ALL_TIERS {
            assert!(valid_tier(t));
        }
        assert!(valid_tier("all"));
        assert!(!valid_tier("tier99"));
    }

    #[test]
    fn harness_wraps_user_and_tests() {
        let h = build_harness(
            "pub fn add(a: i32, b: i32) -> i32 { a + b }",
            "#[test] fn t() { assert_eq!(add(1, 2), 3); }",
        );
        assert!(h.contains("pub fn add"));
        assert!(h.contains("mod __catalogue_grader_tests"));
        assert!(h.contains("use super::*;"));
    }
}
