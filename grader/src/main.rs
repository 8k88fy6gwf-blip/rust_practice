//! Local submission grader for the Rust practice repository.
//!
//! Usage:
//!   grader init [--track hard|easy_medium|all] [--problem <id|number|stem>] [--force]
//!   grader list [--track ...]
//!   grader hint <id-or-number>
//!   grader grade [--track ...] [--problem <...>] [--all] [--json]
//!   grader selfcheck
//!
//! See grader/README.md for user instructions and grader/IMPLEMENTATION.md
//! for implementation details.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Problem {
    id: String,
    track: String,
    number: u64,
    title: String,
    #[serde(default)]
    level: Option<String>,
    kind: String,
    #[serde(default)]
    module: Option<String>,
    #[serde(default)]
    function: Option<String>,
    submission: String,
    template: String,
    #[serde(default)]
    tests: Option<String>,
    time_limit_ms: u64,
    target_complexity: String,
    hint: String,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    problems: Vec<Problem>,
}

#[derive(Debug, Clone, Serialize)]
struct GradeResult {
    id: String,
    title: String,
    track: String,
    number: u64,
    time_limit_ms: u64,
    target_complexity: String,
    pattern_hint: String,
    status: String,
    correct: bool,
    target_met: bool,
    tests_passed: usize,
    tests_total: usize,
    elapsed_ms: Option<f64>,
    warnings: Vec<String>,
    clippy_suggestions: Vec<String>,
    details: Vec<String>,
    hints: Vec<String>,
}

fn grader_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_root() -> PathBuf {
    grader_dir()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn manifest_path() -> PathBuf {
    grader_dir().join("manifest.json")
}

fn load_manifest() -> Result<Vec<Problem>, String> {
    let text =
        fs::read_to_string(manifest_path()).map_err(|e| format!("cannot read manifest: {e}"))?;
    let m: Manifest = serde_json::from_str(&text).map_err(|e| format!("bad manifest: {e}"))?;
    Ok(m.problems)
}

fn submissions_dir(override_dir: Option<&str>) -> PathBuf {
    if let Some(d) = override_dir {
        return PathBuf::from(d);
    }
    if let Ok(d) = env::var("GRADER_SUBMISSIONS") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    repo_root().join("submissions")
}

fn problem_submitted(p: &Problem, sub_dir: &Path) -> bool {
    sub_dir.join(&p.submission).exists()
}

fn find_problems<'a>(problems: &'a [Problem], query: &str) -> Vec<&'a Problem> {
    let q = query.trim().to_lowercase();
    let mut exact = Vec::new();
    let mut loose = Vec::new();
    for p in problems {
        let id_l = p.id.to_lowercase();
        let stem = Path::new(&p.submission)
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_lowercase();
        let num = p.number.to_string();
        let pnum = format!("p{:04}", p.number);
        if q == id_l || q == stem || q == num || q == pnum {
            exact.push(p);
        } else if id_l.contains(&q) || p.title.to_lowercase().contains(&q) {
            loose.push(p);
        }
    }
    if exact.is_empty() {
        loose
    } else {
        exact
    }
}

fn select_problems<'a>(
    problems: &'a [Problem],
    track: &str,
    problem_q: Option<&str>,
    include_missing: bool,
    sub_dir: &Path,
) -> Vec<&'a Problem> {
    if let Some(q) = problem_q {
        let mut selected = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for part in q.split(',') {
            for p in find_problems(problems, part) {
                if track != "all" && p.track != track {
                    continue;
                }
                if seen.insert(p.id.clone()) {
                    selected.push(p);
                }
            }
        }
        return selected;
    }
    problems
        .iter()
        .filter(|p| track == "all" || p.track == track)
        .filter(|p| include_missing || problem_submitted(p, sub_dir))
        .collect()
}

// ---------------------------------------------------------------------
// init / list / hint
// ---------------------------------------------------------------------

fn cmd_init(
    problems: &[Problem],
    track: &str,
    force: bool,
    problem_q: Option<&str>,
    sub_dir: &Path,
) -> i32 {
    let selected = select_problems(problems, track, problem_q, true, sub_dir);
    if let Some(q) = problem_q {
        if selected.is_empty() {
            eprintln!("no problem matched {q:?}");
            return 1;
        }
    }
    let mut created = 0;
    let mut skipped = 0;
    for p in selected {
        let tpl = grader_dir().join(&p.template);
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

fn cmd_list(problems: &[Problem], track: &str, sub_dir: &Path) -> i32 {
    for p in problems {
        if track != "all" && p.track != track {
            continue;
        }
        let mark = if problem_submitted(p, sub_dir) {
            "x"
        } else {
            " "
        };
        println!("[{}] {:<55} {}", mark, p.id, p.title);
    }
    0
}

fn cmd_hint(problems: &[Problem], query: &str) -> i32 {
    let found = find_problems(problems, query);
    if found.is_empty() {
        println!("no problem matched {query:?}");
        return 1;
    }
    for p in found {
        println!("{} — {}", p.id, p.title);
        println!("  Template:    {}", p.template);
        println!("  Submission:  submissions/{}", p.submission);
        println!("  Time budget: {} ms", p.time_limit_ms);
        println!("  Target:      {}", p.target_complexity);
        println!("  Hint:        {}", p.hint);
        println!();
    }
    0
}

// ---------------------------------------------------------------------
// Source manipulation / harness generation
// ---------------------------------------------------------------------

/// Find the byte index of the `}` matching `{` at `open_idx`, ignoring
/// braces inside strings, char literals, and comments.
fn match_brace(src: &[u8], open_idx: usize) -> Result<usize, String> {
    let n = src.len();
    let mut depth = 0i32;
    let mut i = open_idx;
    while i < n {
        let c = src[i];
        if c == b'/' && i + 1 < n && src[i + 1] == b'/' {
            while i < n && src[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && i + 1 < n && src[i + 1] == b'*' {
            i += 2;
            while i + 1 < n && !(src[i] == b'*' && src[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(n);
            continue;
        }
        if c == b'"' {
            i += 1;
            while i < n {
                if src[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if src[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == b'\'' {
            // Char literal vs lifetime.
            if i + 2 < n && src[i + 2] == b'\'' {
                i += 3;
                continue;
            }
            if i + 3 < n && src[i + 1] == b'\\' && src[i + 3] == b'\'' {
                i += 4;
                continue;
            }
            i += 1;
            continue;
        }
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return Ok(i);
            }
        }
        i += 1;
    }
    Err("unmatched brace".to_string())
}

/// Locate top-level `pub fn <name>` and return (start, end_exclusive) of the
/// whole function item, supporting optional lifetime generics `<...>`.
fn find_function_span(src: &str, name: &str) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    let needle = format!("pub fn {name}");
    let mut search_from = 0usize;
    while let Some(rel) = src[search_from..].find(&needle) {
        let pos = search_from + rel;
        // Must be at start of a line (after optional whitespace).
        let line_start = src[..pos].rfind('\n').map_or(0, |i| i + 1);
        if src[line_start..pos].trim().is_empty() {
            let after = pos + needle.len();
            let rest = src[after..].trim_start();
            if rest.starts_with('(') || rest.starts_with('<') {
                let brace_rel = src[pos..].find('{')?;
                let brace = pos + brace_rel;
                let end = match_brace(bytes, brace).ok()?;
                return Some((pos, end + 1));
            }
        }
        search_from = pos + needle.len();
    }
    None
}

#[cfg_attr(not(test), allow(dead_code))]
fn replace_function(module_src: &str, name: &str, user_src: &str) -> Result<String, String> {
    let (start, end) = find_function_span(module_src, name)
        .ok_or_else(|| format!("function {name} not found in reference module"))?;
    let mut out = String::new();
    out.push_str(&module_src[..start]);
    out.push_str(user_src.trim_end());
    out.push('\n');
    out.push_str(&module_src[end..]);
    Ok(out)
}

fn lib_types_source() -> String {
    let path = repo_root().join("leetcode/easy_medium/src/lib.rs");
    let src = fs::read_to_string(&path).unwrap_or_default();
    src.lines()
        .filter(|l| {
            let t = l.trim();
            !(t.starts_with("pub mod ") && t.ends_with(';'))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Build the compile harness plus the 1-based inclusive line range occupied by
/// the user's submission (used to attribute panic/clippy locations).
fn build_harness(p: &Problem, user_src: &str) -> Result<(String, usize, usize), String> {
    let allow = "#![allow(dead_code, unreachable_code, unused_braces)]\n";
    match p.kind.as_str() {
        "module" => {
            let tests_rel = p.tests.as_ref().ok_or("missing tests path")?;
            let tests = fs::read_to_string(grader_dir().join(tests_rel))
                .map_err(|e| format!("cannot read hidden tests: {e}"))?;
            let prefix = format!("{allow}mod solution {{\n");
            let start = prefix.matches('\n').count() + 1;
            let end = start + user_src.lines().count().max(1) - 1;
            let harness = format!("{prefix}{user_src}\n{tests}\n}}\nfn main() {{}}\n");
            Ok((harness, start, end))
        }
        "special" => {
            let tests_rel = p.tests.as_ref().ok_or("missing tests path")?;
            let tests = fs::read_to_string(grader_dir().join(tests_rel))
                .map_err(|e| format!("cannot read hidden tests: {e}"))?;
            let prefix = format!("{allow}{}\n", lib_types_source());
            let start = prefix.matches('\n').count() + 1;
            let end = start + user_src.lines().count().max(1) - 1;
            let harness = format!("{prefix}{user_src}\n{tests}\nfn main() {{}}\n");
            Ok((harness, start, end))
        }
        "function" => {
            let module = p.module.as_deref().ok_or("missing module")?;
            let func = p.function.as_deref().ok_or("missing function")?;
            let ref_path = repo_root()
                .join("leetcode/easy_medium/src")
                .join(format!("{module}.rs"));
            let ref_src = fs::read_to_string(&ref_path)
                .map_err(|e| format!("cannot read {ref_path:?}: {e}"))?;
            let (fn_start, fn_end) = find_function_span(&ref_src, func)
                .ok_or_else(|| format!("function {func} not found in reference module"))?;
            let lib = lib_types_source();
            let prefix = format!("{allow}{lib}\nmod {module} {{\n{}", &ref_src[..fn_start]);
            let start = prefix.matches('\n').count() + 1;
            let user_trim = user_src.trim_end();
            let end = start + user_trim.lines().count().max(1) - 1;
            let mut harness = String::new();
            harness.push_str(&prefix);
            harness.push_str(user_trim);
            harness.push('\n');
            harness.push_str(&ref_src[fn_end..]);
            harness.push_str("\n}\nfn main() {}\n");
            Ok((harness, start, end))
        }
        other => Err(format!("unknown problem kind {other}")),
    }
}

// ---------------------------------------------------------------------
// Process execution with timeout
// ---------------------------------------------------------------------

struct CmdOutput {
    status: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
}

fn run_with_timeout(mut cmd: Command, timeout: Duration) -> std::io::Result<CmdOutput> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = out_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let err_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = err_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let start = Instant::now();
    let mut timed_out = false;
    let status: Option<i32> = loop {
        match child.try_wait()? {
            Some(st) => break st.code(),
            None => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
    };
    let stdout = out_handle.join().unwrap_or_default();
    let stderr = err_handle.join().unwrap_or_default();
    Ok(CmdOutput {
        status,
        stdout: String::from_utf8_lossy(&stdout).to_string(),
        stderr: String::from_utf8_lossy(&stderr).to_string(),
        timed_out,
    })
}

fn make_temp_dir(prefix: &str) -> std::io::Result<PathBuf> {
    let base = env::temp_dir();
    for _ in 0..100 {
        let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = base.join(format!(
            "{prefix}_{}_{}_{}",
            std::process::id(),
            n,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not create temp dir",
    ))
}

// ---------------------------------------------------------------------
// Grading
// ---------------------------------------------------------------------

fn grade_one(p: &Problem, sub_dir: &Path, rustc: &str) -> GradeResult {
    let mut r = GradeResult {
        id: p.id.clone(),
        title: p.title.clone(),
        track: p.track.clone(),
        number: p.number,
        time_limit_ms: p.time_limit_ms,
        target_complexity: p.target_complexity.clone(),
        pattern_hint: p.hint.clone(),
        status: "MISSING".to_string(),
        correct: false,
        target_met: false,
        tests_passed: 0,
        tests_total: 0,
        elapsed_ms: None,
        warnings: Vec::new(),
        clippy_suggestions: Vec::new(),
        details: Vec::new(),
        hints: Vec::new(),
    };
    let sub_path = sub_dir.join(&p.submission);
    if !sub_path.exists() {
        r.details.push(format!(
            "No submission found at submissions/{}. Run `grade init --problem {}` to get the skeleton.",
            p.submission, p.number
        ));
        return r;
    }
    let user_src = match fs::read_to_string(&sub_path) {
        Ok(s) => s,
        Err(e) => {
            r.status = "HARNESS_ERROR".to_string();
            r.details.push(format!("cannot read submission: {e}"));
            return r;
        }
    };
    let (harness, user_start, user_end) = match build_harness(p, &user_src) {
        Ok(h) => h,
        Err(e) => {
            r.status = "HARNESS_ERROR".to_string();
            r.details.push(e);
            return r;
        }
    };
    let td = match make_temp_dir("rust_grade") {
        Ok(d) => d,
        Err(e) => {
            r.status = "HARNESS_ERROR".to_string();
            r.details.push(format!("cannot create temp dir: {e}"));
            return r;
        }
    };
    let harness_path = td.join("harness.rs");
    let bin_path = td.join("tests_bin");
    if let Err(e) = fs::write(&harness_path, &harness) {
        r.status = "HARNESS_ERROR".to_string();
        r.details.push(format!("cannot write harness: {e}"));
        let _ = fs::remove_dir_all(&td);
        return r;
    }

    let mut compile = Command::new(rustc);
    compile
        .arg("--edition")
        .arg("2021")
        .arg("-O")
        .arg("--test")
        .arg(&harness_path)
        .arg("-o")
        .arg(&bin_path);
    let comp = match run_with_timeout(compile, Duration::from_secs(90)) {
        Ok(c) => c,
        Err(e) => {
            r.status = "HARNESS_ERROR".to_string();
            r.details.push(format!("cannot run rustc: {e}"));
            let _ = fs::remove_dir_all(&td);
            return r;
        }
    };
    if comp.timed_out {
        r.status = "COMPILE_TIMEOUT".to_string();
        r.details
            .push("Compilation timed out after 90s.".to_string());
        let _ = fs::remove_dir_all(&td);
        return r;
    }
    r.warnings = comp
        .stderr
        .lines()
        .filter(|l| {
            l.starts_with("warning:")
                && !l.contains("warning emitted")
                && !l.contains("warnings emitted")
        })
        .take(5)
        .map(str::to_string)
        .collect();
    if comp.status == Some(0) {
        r.clippy_suggestions =
            collect_clippy_suggestions(&harness_path, &td, (user_start, user_end), &r.warnings);
    }
    if comp.status != Some(0) {
        r.status = "COMPILE_ERROR".to_string();
        let stderr_lines: Vec<&str> = comp.stderr.lines().collect();
        let mut errors: Vec<String> = Vec::new();
        for (idx, line) in stderr_lines.iter().enumerate() {
            if line.starts_with("error") {
                errors.push((*line).to_string());
                if let Some(next) = stderr_lines.get(idx + 1) {
                    let loc = next.trim_start();
                    if loc.starts_with("-->") {
                        errors.push(loc.to_string());
                    }
                }
                if errors.len() >= 8 {
                    break;
                }
            }
        }
        errors.truncate(8);
        if errors.is_empty() {
            r.details.push("Compilation failed.".to_string());
        } else {
            r.details.extend(errors);
        }
        r.details
            .push("Compile command: rustc --edition 2021 -O --test".to_string());
        let _ = fs::remove_dir_all(&td);
        finalize_hints(&mut r);
        return r;
    }

    let timeout_s = (p.time_limit_ms as f64 * 3.0 / 1000.0).max(5.0);
    let mut run = Command::new(&bin_path);
    run.arg("--test-threads=1");
    let t0 = Instant::now();
    let result = run_with_timeout(run, Duration::from_secs_f64(timeout_s));
    let elapsed = t0.elapsed().as_secs_f64() * 1000.0;
    let _ = fs::remove_dir_all(&td);
    match result {
        Err(e) => {
            r.status = "HARNESS_ERROR".to_string();
            r.elapsed_ms = Some(elapsed);
            r.details.push(format!("cannot run tests: {e}"));
        }
        Ok(out) if out.timed_out => {
            r.status = "TIMEOUT".to_string();
            r.elapsed_ms = Some(timeout_s * 1000.0);
            r.details.push(format!(
                "Tests timed out after {timeout_s:.1}s (budget {} ms).",
                p.time_limit_ms
            ));
        }
        Ok(out) => {
            r.elapsed_ms = Some(elapsed);
            let combined = format!("{}\n{}\n", out.stdout, out.stderr);
            let mut failed_names = Vec::new();
            for line in combined.lines() {
                if let Some(rest) = line.strip_prefix("test ") {
                    if let Some((name, status)) = rest.split_once(" ... ") {
                        let st = status.trim();
                        if st.starts_with("ok") {
                            r.tests_total += 1;
                            r.tests_passed += 1;
                        } else if st.starts_with("FAILED") {
                            r.tests_total += 1;
                            failed_names.push(name.to_string());
                        }
                    }
                }
            }
            r.correct =
                out.status == Some(0) && r.tests_passed > 0 && r.tests_passed == r.tests_total;
            if r.correct {
                r.status = "PASS".to_string();
                r.target_met = elapsed <= p.time_limit_ms as f64;
            } else {
                r.status = "FAIL".to_string();
                r.details.push(format!(
                    "Tests passed: {}/{}",
                    r.tests_passed, r.tests_total
                ));
                if !failed_names.is_empty() {
                    let shown: Vec<&str> =
                        failed_names.iter().take(6).map(String::as_str).collect();
                    r.details
                        .push(format!("Failed tests: {}", shown.join(", ")));
                }
                let panic: Vec<String> = combined
                    .lines()
                    .map(str::trim)
                    .filter(|l| {
                        l.contains("panicked at")
                            || l.contains("assertion")
                            || l.starts_with("left:")
                            || l.starts_with("right:")
                    })
                    .take(8)
                    .map(str::to_string)
                    .collect();
                let mut assertion_lines: Vec<String> = Vec::new();
                for line in combined.lines() {
                    if let Some(pos) = line.find("harness.rs:") {
                        let rest = &line[pos + "harness.rs:".len()..];
                        if let Some(num) =
                            rest.split(':').next().and_then(|n| n.parse::<usize>().ok())
                        {
                            if let Some(src_line) = harness.lines().nth(num.saturating_sub(1)) {
                                let snippet = format!("assertion: {}", src_line.trim());
                                if !assertion_lines.contains(&snippet) {
                                    assertion_lines.push(snippet);
                                }
                            }
                        }
                    }
                }
                r.details.extend(assertion_lines.into_iter().take(3));
                r.details.extend(panic);
            }
        }
    }
    finalize_hints(&mut r);
    r
}

/// Run clippy-driver in metadata-only mode and return lint messages whose span
/// falls inside the user's submission lines. Silently skips if unavailable.
fn collect_clippy_suggestions(
    harness_path: &Path,
    td: &Path,
    user_range: (usize, usize),
    existing_warnings: &[String],
) -> Vec<String> {
    let mut cmd = Command::new("clippy-driver");
    cmd.arg("--edition")
        .arg("2021")
        .arg("--test")
        .arg("--emit=metadata")
        .arg("-o")
        .arg(td.join("clippy.rmeta"))
        .arg(harness_path);
    let out = match run_with_timeout(cmd, Duration::from_secs(25)) {
        Ok(o) if !o.timed_out && o.status == Some(0) => o,
        _ => return Vec::new(),
    };
    let warning_bodies: Vec<String> = existing_warnings
        .iter()
        .map(|w| w.trim_start_matches("warning:").trim().to_string())
        .collect();
    let mut pending: Option<String> = None;
    let mut suggestions: Vec<String> = Vec::new();
    for line in out.stderr.lines() {
        if let Some(msg) = line.strip_prefix("warning: ") {
            pending = Some(msg.trim().to_string());
            continue;
        }
        if line.starts_with("error") {
            pending = None;
            continue;
        }
        if let (Some(msg), Some(pos)) = (pending.clone(), line.find("--> ")) {
            let loc = &line[pos + 4..];
            if let Some(rest) = loc.split("harness.rs:").nth(1) {
                if let Some(num) = rest.split(':').next().and_then(|n| n.parse::<usize>().ok()) {
                    if num >= user_range.0 && num <= user_range.1 {
                        let is_duplicate = warning_bodies.iter().any(|w| w == &msg);
                        if !is_duplicate
                            && !suggestions.iter().any(|s| s.starts_with(&msg))
                            && suggestions.len() < 4
                        {
                            suggestions.push(format!("{msg} (line {num})"));
                        }
                    }
                }
            }
            pending = None;
        }
    }
    suggestions
}

fn finalize_hints(r: &mut GradeResult) {
    if !r.pattern_hint.is_empty() {
        r.hints.push(r.pattern_hint.clone());
    }
    if !r.target_complexity.is_empty() {
        r.hints.push(format!("Target: {}", r.target_complexity));
    }
    match r.status.as_str() {
        "COMPILE_ERROR" | "COMPILE_TIMEOUT" => r.hints.push(
            "Fix compiler errors first. Check signatures/types/borrows against the skeleton; see interview/RUST_LANGUAGE_GUIDE.md and leetcode/docs/rust_patterns.md."
                .to_string(),
        ),
        "FAIL" => r.hints.push(
            "Compare with the failing test/edge case: empty/single inputs, duplicates, overflow, tie-breaking. Re-read the pattern hint and the matching walkthrough/deep dive in leetcode/walkthroughs or leetcode/docs."
                .to_string(),
        ),
        "PASS" if !r.target_met => r.hints.push(format!(
            "Correct but slow ({:.1} ms > {} ms budget): reduce asymptotic work (see target) and avoid unnecessary allocations/clones.",
            r.elapsed_ms.unwrap_or(0.0),
            r.time_limit_ms
        )),
        _ => {}
    }
    if !r.warnings.is_empty() {
        r.hints.push(format!(
            "Clean up {} compiler warning(s) for more idiomatic Rust.",
            r.warnings.len()
        ));
    }
    if !r.clippy_suggestions.is_empty() {
        r.hints.push(format!(
            "Consider {} Clippy suggestion(s) for more idiomatic Rust (see clippy lines above).",
            r.clippy_suggestions.len()
        ));
    }
}

fn print_result(r: &GradeResult) {
    let tag = match r.status.as_str() {
        "COMPILE_ERROR" | "COMPILE_TIMEOUT" => "COMPILE_ERR",
        "HARNESS_ERROR" => "HARNESS_ERR",
        other => other,
    };
    println!("[{}] {} — {}", tag, r.id, r.title);
    if r.status == "MISSING" {
        println!("       not submitted");
    } else {
        let elapsed = r
            .elapsed_ms
            .map(|e| format!("{e:.1} ms"))
            .unwrap_or_else(|| "-".to_string());
        let target = if r.target_met {
            "target met"
        } else if r.status == "PASS" {
            "target missed"
        } else {
            "target not met"
        };
        println!(
            "       correctness: {}/{} tests | time: {} / {} ms | {}",
            r.tests_passed, r.tests_total, elapsed, r.time_limit_ms, target
        );
        if !r.target_complexity.is_empty() {
            println!("       target complexity: {}", r.target_complexity);
        }
    }
    for line in r.details.iter().take(10) {
        println!("       ! {line}");
    }
    if !r.clippy_suggestions.is_empty() {
        for suggestion in r.clippy_suggestions.iter().take(2) {
            println!("       clippy: {suggestion}");
        }
    }
    if r.status != "PASS" {
        for line in r.hints.iter().take(3) {
            println!("       hint: {line}");
        }
    } else {
        if r.target_met {
            println!("       ✓ correct and within time budget");
        } else if let Some(h) = r.hints.iter().find(|h| h.contains("Correct but slow")) {
            println!("       hint: {h}");
        }
        if !r.warnings.is_empty() {
            println!(
                "       note: {} compiler warning(s); clean them up for polish.",
                r.warnings.len()
            );
            for w in r.warnings.iter().take(2) {
                println!(
                    "       warning: {}",
                    w.trim_start_matches("warning:").trim()
                );
            }
            if let Some(h) = r.hints.iter().find(|h| h.contains("warning(s)")) {
                println!("       hint: {h}");
            }
        }
    }
    println!();
}

struct GradeOpts<'a> {
    track: &'a str,
    problem_q: Option<&'a str>,
    include_all: bool,
    as_json: bool,
    rustc: &'a str,
    sub_dir: &'a Path,
    jobs: usize,
}

fn grade_many(
    selected: &[&Problem],
    sub_dir: &Path,
    rustc: &str,
    jobs: usize,
    print_each: bool,
) -> Vec<GradeResult> {
    let jobs = jobs.max(1).min(selected.len().max(1));
    if jobs == 1 {
        let mut results = Vec::new();
        for p in selected {
            let r = grade_one(p, sub_dir, rustc);
            if print_each {
                print_result(&r);
            }
            results.push(r);
        }
        return results;
    }
    let next = AtomicUsize::new(0);
    let collected: Mutex<Vec<Option<GradeResult>>> =
        Mutex::new((0..selected.len()).map(|_| None).collect());
    let print_lock = Mutex::new(());
    let nsel = selected.len();
    thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= nsel {
                    break;
                }
                let r = grade_one(selected[i], sub_dir, rustc);
                if print_each {
                    let _guard = print_lock.lock().unwrap();
                    print_result(&r);
                }
                collected.lock().unwrap()[i] = Some(r);
            });
        }
    });
    collected
        .into_inner()
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .collect()
}

fn progress_bar(fraction: f64, width: usize) -> String {
    let clamped = fraction.clamp(0.0, 1.0);
    let filled = ((clamped * width as f64).round() as usize).min(width);
    format!("{}{}", "#".repeat(filled), "-".repeat(width - filled))
}

fn cmd_dashboard(
    problems: &[Problem],
    track: &str,
    jobs: usize,
    as_json: bool,
    rustc: &str,
    sub_dir: &Path,
) -> i32 {
    let selected: Vec<&Problem> = problems
        .iter()
        .filter(|p| track == "all" || p.track == track)
        .filter(|p| problem_submitted(p, sub_dir))
        .collect();
    let results = grade_many(&selected, sub_dir, rustc, jobs, false);
    let tracks_to_show: Vec<&str> = match track {
        "all" => vec!["hard", "easy_medium"],
        other => vec![other],
    };
    let mut track_json = serde_json::Map::new();
    let mut summary_lines = Vec::new();
    let mut total_all = 0usize;
    let mut submitted_all = 0usize;
    let mut passed_all = 0usize;
    let mut graded_all = 0usize;
    let mut target_all = 0usize;
    let width = 22usize;
    summary_lines.push(format!(
        "{:<12} {:>16} {:>7} {:>6} {:>10} {:>8} {:>8}  {}",
        "Track", "Submitted", "Graded", "Passed", "Needs work", "Compile", "Targets", "Progress"
    ));
    for t in &tracks_to_show {
        let total = problems.iter().filter(|p| p.track == *t).count();
        let submitted = problems
            .iter()
            .filter(|p| p.track == *t && problem_submitted(p, sub_dir))
            .count();
        let t_results: Vec<&GradeResult> = results.iter().filter(|r| r.track == *t).collect();
        let passed = t_results.iter().filter(|r| r.status == "PASS").count();
        let failed = t_results
            .iter()
            .filter(|r| r.status == "FAIL" || r.status == "TIMEOUT")
            .count();
        let compile_err = t_results
            .iter()
            .filter(|r| {
                r.status == "COMPILE_ERROR"
                    || r.status == "COMPILE_TIMEOUT"
                    || r.status == "HARNESS_ERROR"
            })
            .count();
        let targets = t_results.iter().filter(|r| r.target_met).count();
        let graded = t_results.len();
        let frac = if total > 0 {
            submitted as f64 / total as f64
        } else {
            0.0
        };
        summary_lines.push(format!(
            "{:<12} {:>7} / {:<3} ({:>3.0}%) {:>7} {:>6} {:>10} {:>8} {:>8}  [{}]",
            t,
            submitted,
            total,
            frac * 100.0,
            graded,
            passed,
            failed,
            compile_err,
            targets,
            progress_bar(frac, width)
        ));
        total_all += total;
        submitted_all += submitted;
        passed_all += passed;
        graded_all += graded;
        target_all += targets;
        track_json.insert(
            (*t).to_string(),
            serde_json::json!({
                "total": total,
                "submitted": submitted,
                "graded": graded,
                "passed": passed,
                "needs_work": failed,
                "compile_errors": compile_err,
                "targets_met": targets,
            }),
        );
    }
    if tracks_to_show.len() > 1 {
        let frac = if total_all > 0 {
            submitted_all as f64 / total_all as f64
        } else {
            0.0
        };
        summary_lines.push(format!(
            "{:<12} {:>7} / {:<3} ({:>3.0}%) {:>7} {:>6} {:>10} {:>8} {:>8}  [{}]",
            "Total",
            submitted_all,
            total_all,
            frac * 100.0,
            graded_all,
            passed_all,
            graded_all - passed_all,
            0,
            target_all,
            progress_bar(frac, width)
        ));
    }
    if as_json {
        let payload = serde_json::json!({
            "tracks": track_json,
            "pass_rate_percent": if graded_all > 0 { 100.0 * passed_all as f64 / graded_all as f64 } else { 0.0 },
            "target_rate_percent": if graded_all > 0 { 100.0 * target_all as f64 / graded_all as f64 } else { 0.0 },
            "results": results,
        });
        println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    } else {
        println!("Rust Practice — Submissions Dashboard\n");
        for line in &summary_lines {
            println!("{line}");
        }
        if graded_all > 0 {
            println!(
                "\nPass rate: {:.1}%   Targets met: {:.1}%   Submitted: {} / {}",
                100.0 * passed_all as f64 / graded_all as f64,
                100.0 * target_all as f64 / graded_all as f64,
                submitted_all,
                total_all
            );
        }
        let needs: Vec<&GradeResult> = results.iter().filter(|r| r.status != "PASS").collect();
        if !needs.is_empty() {
            println!("\nNeeds attention:");
            for r in needs.iter().take(12) {
                let tag = if r.status == "COMPILE_ERROR" {
                    "COMPILE"
                } else {
                    r.status.as_str()
                };
                println!("  [{}] {} — {}", tag, r.id, r.title);
                if let Some(hint) = r.hints.last() {
                    let short: String = hint.chars().take(120).collect();
                    println!("      hint: {short}");
                }
            }
            if needs.len() > 12 {
                println!("  ... and {} more", needs.len() - 12);
            }
        } else if submitted_all > 0 {
            println!("\nAll submitted problems pass. Nice work!");
        } else {
            println!("\nNo submissions yet — run `grader init --track easy_medium` to start.");
        }
    }
    0
}

fn cmd_grade(problems: &[Problem], opts: GradeOpts) -> i32 {
    let GradeOpts {
        track,
        problem_q,
        include_all,
        as_json,
        rustc,
        sub_dir,
        jobs,
    } = opts;
    let selected = if problem_q.is_none() && !include_all {
        select_problems(problems, track, None, false, sub_dir)
    } else {
        select_problems(problems, track, problem_q, true, sub_dir)
    };
    if selected.is_empty() {
        if let Some(q) = problem_q {
            println!("No problems matched {q:?} (track: {track}). Try `grader list`.");
        } else {
            println!(
                "No submissions found. Run `grader init --track {track}` to create skeletons."
            );
        }
        return 1;
    }
    let results = grade_many(&selected, sub_dir, rustc, jobs, !as_json);
    if as_json {
        println!("{}", serde_json::to_string_pretty(&results).unwrap());
    } else {
        let passed = results.iter().filter(|r| r.status == "PASS").count();
        let failed = results
            .iter()
            .filter(|r| r.status == "FAIL" || r.status == "TIMEOUT")
            .count();
        let errs = results
            .iter()
            .filter(|r| {
                r.status == "COMPILE_ERROR"
                    || r.status == "COMPILE_TIMEOUT"
                    || r.status == "HARNESS_ERROR"
            })
            .count();
        let missing = results.iter().filter(|r| r.status == "MISSING").count();
        let targets = results.iter().filter(|r| r.target_met).count();
        println!("Summary:");
        println!(
            "  passed: {}/{}  (correct and within budget: {})",
            passed,
            results.len(),
            targets
        );
        println!(
            "  failed tests/timeout: {}  compile errors: {}  missing: {}",
            failed, errs, missing
        );
        if failed > 0 || errs > 0 {
            println!(
                "  Focus on compile errors first, then failing edge cases, then time budgets."
            );
        }
    }
    if results.iter().all(|r| r.status == "PASS") {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------
// Selfcheck (reference solutions must PASS)
// ---------------------------------------------------------------------

fn strip_tests_from_hard(src: &str) -> String {
    if let Some(idx) = src.find("\n#[cfg(test)]\nmod tests") {
        return src[..idx].to_string();
    }
    if let Some(idx) = src.find("#[cfg(test)]") {
        return src[..idx].to_string();
    }
    src.to_string()
}

fn extend_ref_function(module_src: &str, name: &str) -> Option<String> {
    let (start, end) = find_function_span(module_src, name)?;
    Some(format!("{}\n", &module_src[start..end]))
}

fn cmd_selfcheck(problems: &[Problem], rustc: &str) -> i32 {
    let checks: [(&str, u64); 6] = [
        ("easy_medium", 1),
        ("easy_medium", 98),
        ("easy_medium", 146),
        ("easy_medium", 173),
        ("hard", 4),
        ("hard", 42),
    ];
    let td = match make_temp_dir("grader_selfcheck") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("cannot create temp dir: {e}");
            return 1;
        }
    };
    let mut ok = true;
    for (track, num) in checks {
        let Some(p) = problems
            .iter()
            .find(|p| p.track == track && p.number == num)
        else {
            println!("selfcheck: problem {track}/{num} not found");
            ok = false;
            continue;
        };
        let dest = td.join(&p.submission);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let code = match p.kind.as_str() {
            "module" => {
                let stem = Path::new(&p.submission)
                    .file_stem()
                    .and_then(OsStr::to_str)
                    .unwrap_or("");
                let src =
                    fs::read_to_string(repo_root().join("leetcode/src").join(format!("{stem}.rs")))
                        .unwrap_or_default();
                strip_tests_from_hard(&src)
            }
            "special" => {
                if num == 146 {
                    r#"use std::collections::{BTreeMap, HashMap};
pub struct LruCache { cap: usize, tick: u64, map: HashMap<i32,(i32,u64)>, order: BTreeMap<u64,i32> }
impl LruCache {
    pub fn new(capacity: i32) -> Self { Self { cap: capacity.max(0) as usize, tick: 0, map: HashMap::new(), order: BTreeMap::new() } }
    pub fn get(&mut self, key: i32) -> i32 {
        if let Some(&(v,t)) = self.map.get(&key) { self.order.remove(&t); self.tick += 1; self.map.insert(key,(v,self.tick)); self.order.insert(self.tick,key); v } else { -1 }
    }
    pub fn put(&mut self, key: i32, value: i32) {
        if self.cap == 0 { return; }
        if let Some(&(_,t)) = self.map.get(&key) { self.order.remove(&t); }
        else if self.map.len() >= self.cap {
            if let Some((&ot,&ok)) = self.order.iter().next() { self.order.remove(&ot); self.map.remove(&ok); }
        }
        self.tick += 1; self.map.insert(key,(value,self.tick)); self.order.insert(self.tick,key);
    }
}
"#
                    .to_string()
                } else if num == 173 {
                    r#"pub struct BSTIterator { vals: Vec<i32>, idx: usize }
impl BSTIterator {
    pub fn new(root: &Option<Box<TreeNode>>) -> Self {
        fn go(n: &Option<Box<TreeNode>>, out: &mut Vec<i32>) {
            if let Some(x) = n.as_deref() { go(&x.left, out); out.push(x.val); go(&x.right, out); }
        }
        let mut v = Vec::new(); go(root, &mut v); Self { vals: v, idx: 0 }
    }
    pub fn next(&mut self) -> i32 { let v = self.vals[self.idx]; self.idx += 1; v }
    pub fn has_next(&self) -> bool { self.idx < self.vals.len() }
}
"#
                    .to_string()
                } else {
                    continue;
                }
            }
            _ => {
                let module = p.module.clone().unwrap_or_default();
                let func = p.function.clone().unwrap_or_default();
                let path = repo_root()
                    .join("leetcode/easy_medium/src")
                    .join(format!("{module}.rs"));
                let src = fs::read_to_string(path).unwrap_or_default();
                extend_ref_function(&src, &func).unwrap_or_default()
            }
        };
        let _ = fs::write(&dest, code);
        let r = grade_one(p, &td, rustc);
        println!(
            "selfcheck {}: {} ({}/{} tests, {:.1} ms)",
            p.id,
            r.status,
            r.tests_passed,
            r.tests_total,
            r.elapsed_ms.unwrap_or(0.0)
        );
        if r.status != "PASS" {
            println!("  details: {:?}", r.details);
            ok = false;
        }
    }
    let _ = fs::remove_dir_all(&td);
    if ok {
        println!("selfcheck: OK");
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------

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

fn valid_track(track: &str) -> bool {
    matches!(track, "hard" | "easy_medium" | "all")
}

fn print_help() {
    println!(
        r#"grader — local submission grader (292 problems: 100 hard + 192 easy/medium)

USAGE:
  ./grader/grade <command> [options]

COMMANDS:
  init   [--track hard|easy_medium|all] [--problem <id,num,stem>] [--force]
         Copy problem skeletons into submissions/ (skips existing unless --force).
  list   [--track hard|easy_medium|all]
         List problems with [x] for submitted files.
  dashboard [--track hard|easy_medium|all] [--jobs N] [--json]
         Grade all submitted files and print a per-track progress dashboard.
  hint   <id|number|stem>
         Show skeleton/submission paths, time budget, target complexity and hint.
  grade  [--track ...] [--problem <id,num,stem>] [--all] [--json] [--jobs N]
         Compile and test submitted solutions (or --problem / --all).
         Reports correctness, time vs budget, complexity target, warnings, hints.\n         --jobs N grades N submissions concurrently (default 1).
  selfcheck
         Verify grader against reference solutions.

GLOBAL OPTIONS:
  --submissions DIR   Override submissions directory (or GRADER_SUBMISSIONS env)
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
    let mut submissions_override: Option<String> = None;
    let mut rustc = "rustc".to_string();
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if let Some(v) = take_opt(&raw, &mut i, "--submissions") {
            submissions_override = v;
        } else if let Some(v) = take_opt(&raw, &mut i, "--rustc") {
            if let Some(v) = v {
                rustc = v;
            }
        } else {
            rest.push(raw[i].clone());
        }
        i += 1;
    }
    if rest.is_empty() {
        eprintln!("usage: grader <init|list|hint|grade|dashboard|selfcheck> [options]");
        std::process::exit(2);
    }
    let cmd = rest[0].clone();
    let args = &rest[1..];
    let sub_dir = submissions_dir(submissions_override.as_deref());
    let problems = match load_manifest() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    let code = match cmd.as_str() {
        "init" => {
            let mut track = "all".to_string();
            let mut problem: Option<String> = None;
            let mut force = false;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--track") {
                    track = v;
                } else if let Some(v) = take_opt(args, &mut i, "--problem") {
                    problem = v;
                } else if args[i] == "--force" {
                    force = true;
                }
                i += 1;
            }
            if !valid_track(&track) {
                eprintln!("invalid --track {track:?} (expected hard, easy_medium, or all)");
                std::process::exit(2);
            }
            cmd_init(&problems, &track, force, problem.as_deref(), &sub_dir)
        }
        "list" => {
            let mut track = "all".to_string();
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--track") {
                    track = v;
                }
                i += 1;
            }
            if !valid_track(&track) {
                eprintln!("invalid --track {track:?} (expected hard, easy_medium, or all)");
                std::process::exit(2);
            }
            cmd_list(&problems, &track, &sub_dir)
        }
        "hint" => {
            if args.is_empty() {
                eprintln!("usage: grader hint <id-or-number>");
                2
            } else {
                cmd_hint(&problems, &args[0])
            }
        }
        "grade" => {
            let mut track = "all".to_string();
            let mut problem: Option<String> = None;
            let mut include_all = false;
            let mut as_json = false;
            let mut jobs: usize = 1;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--track") {
                    track = v;
                } else if let Some(v) = take_opt(args, &mut i, "--problem") {
                    problem = v;
                } else if let Some(v) = take_opt(args, &mut i, "--jobs") {
                    match v.and_then(|x| x.parse::<usize>().ok()) {
                        Some(n) if n >= 1 => jobs = n,
                        _ => {
                            eprintln!("invalid --jobs value (expected positive integer)");
                            std::process::exit(2);
                        }
                    }
                } else if args[i] == "--all" {
                    include_all = true;
                } else if args[i] == "--json" {
                    as_json = true;
                }
                i += 1;
            }
            if !valid_track(&track) {
                eprintln!("invalid --track {track:?} (expected hard, easy_medium, or all)");
                std::process::exit(2);
            }
            cmd_grade(
                &problems,
                GradeOpts {
                    track: &track,
                    problem_q: problem.as_deref(),
                    include_all,
                    as_json,
                    rustc: &rustc,
                    sub_dir: &sub_dir,
                    jobs,
                },
            )
        }
        "dashboard" => {
            let mut track = "all".to_string();
            let mut jobs: usize = 1;
            let mut as_json = false;
            let mut i = 0;
            while i < args.len() {
                if let Some(Some(v)) = take_opt(args, &mut i, "--track") {
                    track = v;
                } else if let Some(v) = take_opt(args, &mut i, "--jobs") {
                    match v.and_then(|x| x.parse::<usize>().ok()) {
                        Some(n) if n >= 1 => jobs = n,
                        _ => {
                            eprintln!("invalid --jobs value (expected positive integer)");
                            std::process::exit(2);
                        }
                    }
                } else if args[i] == "--json" {
                    as_json = true;
                }
                i += 1;
            }
            if !valid_track(&track) {
                eprintln!("invalid --track {track:?} (expected hard, easy_medium, or all)");
                std::process::exit(2);
            }
            cmd_dashboard(&problems, &track, jobs, as_json, &rustc, &sub_dir)
        }
        "selfcheck" => cmd_selfcheck(&problems, &rustc),
        other => {
            eprintln!("unknown command {other}");
            2
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem(id: &str, track: &str, number: u64, title: &str, submission: &str) -> Problem {
        Problem {
            id: id.to_string(),
            track: track.to_string(),
            number,
            title: title.to_string(),
            level: None,
            kind: "function".to_string(),
            module: Some("arrays".to_string()),
            function: Some("two_sum".to_string()),
            submission: submission.to_string(),
            template: String::new(),
            tests: None,
            time_limit_ms: 750,
            target_complexity: String::new(),
            hint: String::new(),
        }
    }

    #[test]
    fn brace_matcher_skips_strings_chars_comments_and_nests() {
        let src = br#"fn f() { let s = "}"; let c = '}'; /* { } */ if true { { } } }"#;
        let open = src.iter().position(|&b| b == b'{').unwrap();
        let close = match_brace(src, open).unwrap();
        assert_eq!(close, src.len() - 1);
    }

    #[test]
    fn brace_matcher_handles_char_escapes_and_lifetimes() {
        let src = br#"fn f<'a>(x: &'a str) { let q = '\''; let n = '\n'; { } }"#;
        let open = src.iter().position(|&b| b == b'{').unwrap();
        let close = match_brace(src, open).unwrap();
        assert_eq!(close, src.len() - 1);
    }

    #[test]
    fn find_function_span_handles_generics() {
        let src = r#"
pub fn before(a: i32) -> i32 { a }

pub fn lowest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

pub fn after() {}
"#;
        let (start, end) = find_function_span(src, "lowest").expect("found");
        let item = &src[start..end];
        assert!(item.starts_with("pub fn lowest<'a>"));
        assert!(item.ends_with('}'));
        assert!(!item.contains("before"));
        assert!(!item.contains("after"));
    }

    #[test]
    fn replace_function_keeps_rest_of_module() {
        let src = "pub fn a() -> i32 { 1 }\npub fn b() -> i32 { 2 }\npub fn c() -> i32 { 3 }\n";
        let out = replace_function(src, "b", "pub fn b() -> i32 { 20 }").unwrap();
        assert!(out.contains("pub fn a() -> i32 { 1 }"));
        assert!(out.contains("pub fn b() -> i32 { 20 }"));
        assert!(out.contains("pub fn c() -> i32 { 3 }"));
        assert!(!out.contains("2 }"));
    }

    #[test]
    fn problem_matching_exact_and_loose() {
        let ps = vec![
            problem(
                "easy_medium/p0001_two_sum",
                "easy_medium",
                1,
                "Two Sum",
                "easy_medium/p0001_two_sum.rs",
            ),
            problem(
                "hard/p0042_trapping_rain_water",
                "hard",
                42,
                "Trapping Rain Water",
                "hard/p0042_trapping_rain_water.rs",
            ),
        ];
        assert_eq!(find_problems(&ps, "1")[0].id, "easy_medium/p0001_two_sum");
        assert_eq!(
            find_problems(&ps, "42")[0].id,
            "hard/p0042_trapping_rain_water"
        );
        assert_eq!(
            find_problems(&ps, "p0042")[0].id,
            "hard/p0042_trapping_rain_water"
        );
        assert_eq!(find_problems(&ps, "trapping")[0].number, 42);
        assert!(find_problems(&ps, "does-not-exist").is_empty());
    }

    #[test]
    fn selection_respects_track_with_problem_filter() {
        let ps = vec![
            problem(
                "easy_medium/p0001_two_sum",
                "easy_medium",
                1,
                "Two Sum",
                "easy_medium/p0001_two_sum.rs",
            ),
            problem(
                "hard/p0042_trapping_rain_water",
                "hard",
                42,
                "Trapping Rain Water",
                "hard/p0042_trapping_rain_water.rs",
            ),
        ];
        let sub = Path::new("/nonexistent");
        let sel = select_problems(&ps, "hard", Some("1,42"), true, sub);
        assert_eq!(sel.len(), 1);
        assert_eq!(sel[0].number, 42);
    }

    #[test]
    fn run_with_timeout_captures_success_and_timeout() {
        let mut ok = Command::new("sh");
        ok.arg("-c").arg("printf hello");
        let out = run_with_timeout(ok, Duration::from_secs(2)).unwrap();
        assert!(!out.timed_out);
        assert_eq!(out.status, Some(0));
        assert_eq!(out.stdout, "hello");

        let mut slow = Command::new("sh");
        slow.arg("-c").arg("sleep 2");
        let out = run_with_timeout(slow, Duration::from_millis(50)).unwrap();
        assert!(out.timed_out);
    }
}
