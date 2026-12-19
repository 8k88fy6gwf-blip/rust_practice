#!/usr/bin/env python3
"""Submission grader for the Rust practice repository.

Usage:
  python3 grader/grade.py init [--track hard|easy_medium|all] [--force]
  python3 grader/grade.py list [--track ...]
  python3 grader/grade.py hint <id-or-number>
  python3 grader/grade.py grade [--track ...] [--problem <id|number|stem>] [--all] [--json]
  python3 grader/grade.py selfcheck

Submissions live under submissions/:
  submissions/hard/p0004_median_of_two_sorted_arrays.rs
  submissions/easy_medium/p0001_two_sum.rs
  ...
Use `init` to copy skeletons into submissions/. The grader compiles each
submitted solution against hidden tests, reports correctness, checks the
time budget (and shows the complexity target), and gives improvement hints.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

GRADER = Path(__file__).resolve().parent
ROOT = GRADER.parent
MANIFEST_PATH = GRADER / "manifest.json"
LIB_RS = ROOT / "leetcode" / "easy_medium" / "src" / "lib.rs"


def load_manifest() -> list[dict[str, Any]]:
    data = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    return data["problems"]


def submissions_dir() -> Path:
    override = os.environ.get("GRADER_SUBMISSIONS")
    return Path(override) if override else ROOT / "submissions"


def find_problems(problems: list[dict[str, Any]], query: str) -> list[dict[str, Any]]:
    q = query.strip().lower()
    exact = []
    loose = []
    for p in problems:
        id_l = p["id"].lower()
        stem = Path(p["submission"]).stem.lower()
        num = str(p["number"])
        if q in (id_l, stem, num, f"p{int(p['number']):04d}"):
            exact.append(p)
        elif q in id_l or q in p["title"].lower():
            loose.append(p)
    return exact if exact else loose


def status_of(p: dict[str, Any], sub_dir: Path) -> str:
    return "submitted" if (sub_dir / p["submission"]).exists() else "not submitted"


def cmd_init(problems: list[dict[str, Any]], track: str, force: bool, problem_q: str | None) -> int:
    sub_dir = submissions_dir()
    selected = select_problems(problems, track, problem_q, include_missing=True)
    created = skipped = 0
    for p in selected:
        tpl = GRADER / p["template"]
        dest = sub_dir / p["submission"]
        dest.parent.mkdir(parents=True, exist_ok=True)
        if dest.exists() and not force:
            skipped += 1
            continue
        shutil.copyfile(tpl, dest)
        created += 1
        print(f"created {dest.relative_to(ROOT) if ROOT in dest.parents else dest}")
    print(f"init done: {created} created, {skipped} existing skipped")
    return 0


def select_problems(
    problems: list[dict[str, Any]], track: str, problem_q: str | None, include_missing: bool
) -> list[dict[str, Any]]:
    selected = [p for p in problems if track == "all" or p["track"] == track]
    if problem_q:
        selected = []
        for q in problem_q.split(","):
            selected.extend(find_problems(problems, q))
        # dedupe preserving order
        seen: set[str] = set()
        selected = [p for p in selected if not (p["id"] in seen or seen.add(p["id"]))]
    sub_dir = submissions_dir()
    if not include_missing and not problem_q:
        selected = [p for p in selected if (sub_dir / p["submission"]).exists()]
    return selected


def cmd_list(problems: list[dict[str, Any]], track: str) -> int:
    sub_dir = submissions_dir()
    for p in problems:
        if track != "all" and p["track"] != track:
            continue
        mark = "x" if status_of(p, sub_dir) == "submitted" else " "
        print(f"[{mark}] {p['id']:<55} {p['title']}")
    return 0


def cmd_hint(problems: list[dict[str, Any]], query: str) -> int:
    found = find_problems(problems, query)
    if not found:
        print(f"no problem matched {query!r}")
        return 1
    for p in found:
        print(f"{p['id']} — {p['title']}")
        print(f"  Template:    {p['template']}")
        print(f"  Submission:  submissions/{p['submission']}")
        print(f"  Time budget: {p['time_limit_ms']} ms")
        print(f"  Target:      {p['target_complexity']}")
        print(f"  Hint:        {p['hint']}")
        print()
    return 0


def match_brace(src: str, open_idx: int) -> int:
    """Return index of the `}` matching `{` at open_idx, skipping strings/comments."""
    depth = 0
    i = open_idx
    n = len(src)
    while i < n:
        c = src[i]
        if c == "/" and i + 1 < n and src[i + 1] == "/":
            nl = src.find("\n", i + 2)
            i = n if nl < 0 else nl + 1
            continue
        if c == "/" and i + 1 < n and src[i + 1] == "*":
            end = src.find("*/", i + 2)
            i = n if end < 0 else end + 2
            continue
        if c == '"':
            i += 1
            while i < n:
                if src[i] == "\\":
                    i += 2
                    continue
                if src[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if c == "'":
            # Char literal vs lifetime: skip literal if a closing quote follows.
            if i + 2 < n and src[i + 2] == "'":
                i += 3
                continue
            if i + 3 < n and src[i + 1] == "\\" and src[i + 3] == "'":
                i += 4
                continue
            i += 1
            continue
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unmatched brace")


def replace_function(module_src: str, name: str, user_src: str) -> str:
    m = re.search(r"(?m)^pub fn\s+" + re.escape(name) + r"\s*(?:<[^>]*>)?\s*\(", module_src)
    if not m:
        raise ValueError(f"function {name} not found in reference module")
    start = m.start()
    brace = module_src.find("{", m.end())
    if brace < 0:
        raise ValueError(f"opening brace for {name} not found")
    end = match_brace(module_src, brace)
    return module_src[:start] + user_src.rstrip() + "\n" + module_src[end + 1 :]


def lib_types_source() -> str:
    src = LIB_RS.read_text(encoding="utf-8")
    return "\n".join(
        line for line in src.splitlines() if not re.match(r"^\s*pub mod \w+;\s*$", line)
    )


def build_harness(entry: dict[str, Any], user_src: str) -> str:
    allow = (
        "#![allow(dead_code, unused_imports, unused_variables, unused_mut, "
        "unreachable_code, unused_braces)]\n"
    )
    kind = entry["kind"]
    if kind == "module":  # Hard problem
        tests = (GRADER / entry["tests"]).read_text(encoding="utf-8")
        return allow + "mod solution {\n" + user_src + "\n" + tests + "\n}\nfn main() {}\n"
    if kind == "special":
        tests = (GRADER / entry["tests"]).read_text(encoding="utf-8")
        return allow + lib_types_source() + "\n" + user_src + "\n" + tests + "\nfn main() {}\n"
    # easy_medium function: substitute into reference module and run module tests.
    module = entry["module"]
    ref = (ROOT / "leetcode" / "easy_medium" / "src" / f"{module}.rs").read_text(encoding="utf-8")
    modified = replace_function(ref, entry["function"], user_src)
    return allow + lib_types_source() + f"\nmod {module} {{\n" + modified + "\n}\nfn main() {}\n"


def grade_one(entry: dict[str, Any], sub_dir: Path, rustc: str) -> dict[str, Any]:
    sub_path = sub_dir / entry["submission"]
    result: dict[str, Any] = {
        "id": entry["id"],
        "title": entry["title"],
        "track": entry["track"],
        "number": entry["number"],
        "time_limit_ms": entry["time_limit_ms"],
        "target_complexity": entry["target_complexity"],
        "pattern_hint": entry["hint"],
        "status": "MISSING",
        "correct": False,
        "target_met": False,
        "tests_passed": 0,
        "tests_total": 0,
        "elapsed_ms": None,
        "warnings": [],
        "details": [],
        "hints": [],
    }
    if not sub_path.exists():
        result["details"].append(f"No submission found at submissions/{entry['submission']}. Run `init --problem {entry['number']}` to get the skeleton.")
        return result

    user_src = sub_path.read_text(encoding="utf-8")
    try:
        harness = build_harness(entry, user_src)
    except Exception as exc:  # noqa: BLE001
        result["status"] = "HARNESS_ERROR"
        result["details"].append(str(exc))
        return result

    with tempfile.TemporaryDirectory(prefix="rust_grade_") as td:
        td_path = Path(td)
        harness_path = td_path / "harness.rs"
        bin_path = td_path / "tests_bin"
        harness_path.write_text(harness, encoding="utf-8")
        compile_cmd = [rustc, "--edition", "2021", "-O", "--test", str(harness_path), "-o", str(bin_path)]
        try:
            comp = subprocess.run(compile_cmd, capture_output=True, text=True, timeout=90)
        except subprocess.TimeoutExpired:
            result["status"] = "COMPILE_TIMEOUT"
            result["details"].append("Compilation timed out after 90s.")
            return result
        warnings = [l for l in comp.stderr.splitlines() if l.startswith("warning:")]
        result["warnings"] = warnings[:5]
        if comp.returncode != 0:
            result["status"] = "COMPILE_ERROR"
            err_lines = [l for l in comp.stderr.splitlines() if l.startswith("error")]
            result["details"].extend(err_lines[:8] or ["Compilation failed."])
            result["details"].append("Compile command: rustc --edition 2021 -O --test")
            return result

        t0 = time.perf_counter()
        timeout_s = max(5.0, entry["time_limit_ms"] * 3 / 1000.0)
        try:
            run = subprocess.run([str(bin_path), "--test-threads=1"], capture_output=True, text=True, timeout=timeout_s)
        except subprocess.TimeoutExpired:
            result["status"] = "TIMEOUT"
            result["elapsed_ms"] = timeout_s * 1000
            result["details"].append(f"Tests timed out after {timeout_s:.1f}s (budget {entry['time_limit_ms']} ms).")
            return result
        result["elapsed_ms"] = (time.perf_counter() - t0) * 1000
        out = run.stdout + "\n" + run.stderr
        test_lines = re.findall(r"^test (.*?) \.\.\. (ok|FAILED)", out, flags=re.M)
        result["tests_passed"] = sum(1 for _, s in test_lines if s == "ok")
        result["tests_total"] = len(test_lines)
        result["correct"] = run.returncode == 0 and result["tests_passed"] > 0 and result["tests_passed"] == result["tests_total"]

        if result["correct"]:
            result["status"] = "PASS"
            result["target_met"] = result["elapsed_ms"] <= entry["time_limit_ms"]
        else:
            result["status"] = "FAIL"
            result["details"].append(
                f"Tests passed: {result['tests_passed']}/{result['tests_total']}"
            )
            failed_names = [name for name, s in test_lines if s == "FAILED"]
            if failed_names:
                result["details"].append("Failed tests: " + ", ".join(failed_names[:6]))
            panic_lines = [l.strip() for l in out.splitlines() if "panicked at" in l or "assertion" in l or "left:" in l or "right:" in l]
            result["details"].extend(panic_lines[:8])

    # Improvement hints
    hints = result["hints"]
    if entry.get("hint"):
        hints.append(entry["hint"])
    if entry.get("target_complexity"):
        hints.append("Target: " + entry["target_complexity"])
    if result["status"] == "COMPILE_ERROR":
        hints.append(
            "Fix compiler errors first. Check signatures/types/borrows against the skeleton; "
            "see interview/RUST_LANGUAGE_GUIDE.md and leetcode/docs/rust_patterns.md."
        )
    elif result["status"] == "FAIL":
        hints.append(
            "Compare with the failing test/edge case: empty/single inputs, duplicates, overflow, tie-breaking. "
            "Re-read the pattern hint and the matching walkthrough/deep dive in leetcode/walkthroughs or leetcode/docs."
        )
    elif result["status"] == "PASS" and not result["target_met"]:
        hints.append(
            f"Correct but slow ({result['elapsed_ms']:.1f} ms > {entry['time_limit_ms']} ms budget): "
            "reduce asymptotic work (see target) and avoid unnecessary allocations/clones."
        )
    if result["warnings"]:
        hints.append(f"Clean up {len(result['warnings'])} compiler warning(s) for more idiomatic Rust.")
    return result


def print_result(r: dict[str, Any], show_detail: bool = True) -> None:
    tag = {
        "PASS": "PASS",
        "FAIL": "FAIL",
        "MISSING": "MISSING",
        "COMPILE_ERROR": "COMPILE_ERR",
        "TIMEOUT": "TIMEOUT",
        "COMPILE_TIMEOUT": "COMPILE_ERR",
        "HARNESS_ERROR": "HARNESS_ERR",
    }.get(r["status"], r["status"])
    elapsed = f"{r['elapsed_ms']:.1f} ms" if r["elapsed_ms"] is not None else "-"
    target = "target met" if r["target_met"] else ("target missed" if r["status"] == "PASS" else "target not met")
    print(f"[{tag}] {r['id']} — {r['title']}")
    if r["status"] != "MISSING":
        print(
            f"       correctness: {r['tests_passed']}/{r['tests_total']} tests | time: {elapsed} / {r['time_limit_ms']} ms | {target}"
        )
        if r["target_complexity"]:
            print(f"       target complexity: {r['target_complexity']}")
    else:
        print("       not submitted")
    if show_detail and r["details"]:
        for line in r["details"][:10]:
            print("       ! " + line)
    if show_detail and r["status"] != "PASS" and r["hints"]:
        for line in r["hints"][:3]:
            print("       hint: " + line)
    if show_detail and r["status"] == "PASS":
        if r["warnings"]:
            print("       note: " + f"{len(r['warnings'])} compiler warning(s); clean them up for polish.")
        if r["target_met"]:
            print("       ✓ correct and within time budget")
        else:
            print("       hint: " + (r["hints"][-1] if r["hints"] else "optimize further"))


def cmd_grade(
    problems: list[dict[str, Any]], track: str, problem_q: str | None, include_all: bool, as_json: bool, rustc: str
) -> int:
    if problem_q is None and not include_all:
        # Default: grade only submitted problems in selected track.
        selected = select_problems(problems, track, None, include_missing=False)
    else:
        selected = select_problems(problems, track, problem_q, include_missing=True)
    if not selected:
        print("No submissions found. Run `python3 grader/grade.py init --track hard` to create skeletons.")
        return 1
    sub_dir = submissions_dir()
    results = []
    for p in selected:
        r = grade_one(p, sub_dir, rustc)
        results.append(r)
        if not as_json:
            print_result(r)
            print()
    if as_json:
        print(json.dumps(results, indent=2))
    else:
        passed = sum(1 for r in results if r["status"] == "PASS")
        failed = sum(1 for r in results if r["status"] in ("FAIL", "TIMEOUT"))
        errs = sum(1 for r in results if r["status"] in ("COMPILE_ERROR", "COMPILE_TIMEOUT", "HARNESS_ERROR"))
        missing = sum(1 for r in results if r["status"] == "MISSING")
        target_met = sum(1 for r in results if r["target_met"])
        print("Summary:")
        print(f"  passed: {passed}/{len(results)}  (correct and within budget: {target_met})")
        print(f"  failed tests/timeout: {failed}  compile errors: {errs}  missing: {missing}")
        if failed or errs:
            print("  Focus on compile errors first, then failing edge cases, then time budgets.")
    return 0 if all(r["status"] == "PASS" for r in results) else 1


def cmd_selfcheck(rustc: str) -> int:
    """Internal check: verify grader produces PASS for reference solutions."""
    problems = load_manifest()
    checks = [
        ("easy_medium", 1),   # two_sum
        ("easy_medium", 98),  # validate bst
        ("easy_medium", 146), # LRU design (special)
        ("easy_medium", 173), # BSTIterator (special)
        ("hard", 4),          # median of two arrays
        ("hard", 42),         # trapping rain water
    ]
    with tempfile.TemporaryDirectory(prefix="grader_selfcheck_") as td:
        sub = Path(td)
        for track, num in checks:
            p = next((x for x in problems if x["track"] == track and x["number"] == num), None)
            if p is None:
                print(f"selfcheck: problem {track}/{num} not found")
                return 1
            dest = sub / p["submission"]
            dest.parent.mkdir(parents=True, exist_ok=True)
            if p["kind"] == "module":
                src = (ROOT / "leetcode/src" / f"{Path(p['submission']).stem}.rs").read_text(encoding="utf-8")
                # Strip the embedded #[cfg(test)] module so hidden tests don't duplicate.
                src = re.sub(r"(?ms)^#\[cfg\(test\)\]\s*mod tests\s*\{.*\Z", "", src)
                dest.write_text(src, encoding="utf-8")
            elif p["kind"] == "special":
                if num == 146:
                    dest.write_text(
                        "use std::collections::{BTreeMap, HashMap};\n"
                        "pub struct LruCache { cap: usize, tick: u64, map: HashMap<i32,(i32,u64)>, order: BTreeMap<u64,i32> }\n"
                        "impl LruCache {\n"
                        " pub fn new(capacity: i32) -> Self { Self { cap: capacity.max(0) as usize, tick: 0, map: HashMap::new(), order: BTreeMap::new() } }\n"
                        " pub fn get(&mut self, key: i32) -> i32 { if let Some(&(v,t)) = self.map.get(&key) { self.order.remove(&t); self.tick += 1; self.map.insert(key,(v,self.tick)); self.order.insert(self.tick,key); v } else { -1 } }\n"
                        " pub fn put(&mut self, key: i32, value: i32) { if self.cap == 0 { return; } if let Some(&(_,t)) = self.map.get(&key) { self.order.remove(&t); } else if self.map.len() >= self.cap { if let Some((&ot,&ok)) = self.order.iter().next() { self.order.remove(&ot); self.map.remove(&ok); } } self.tick += 1; self.map.insert(key,(value,self.tick)); self.order.insert(self.tick,key); }\n"
                        "}\n",
                        encoding="utf-8",
                    )
                elif num == 173:
                    dest.write_text(
                        "pub struct BSTIterator { vals: Vec<i32>, idx: usize }\n"
                        "impl BSTIterator {\n"
                        " pub fn new(root: &Option<Box<TreeNode>>) -> Self { fn go(n: &Option<Box<TreeNode>>, out: &mut Vec<i32>) { if let Some(x) = n.as_deref() { go(&x.left, out); out.push(x.val); go(&x.right, out); } } let mut v = Vec::new(); go(root, &mut v); Self { vals: v, idx: 0 } }\n"
                        " pub fn next(&mut self) -> i32 { let v = self.vals[self.idx]; self.idx += 1; v }\n"
                        " pub fn has_next(&self) -> bool { self.idx < self.vals.len() }\n"
                        "}\n",
                        encoding="utf-8",
                    )
                else:
                    continue
            else:
                # easy_medium function: pull reference function definition via regex/brace match.
                mod_src = (ROOT / "leetcode/easy_medium/src" / f"{p['module']}.rs").read_text(encoding="utf-8")
                m = re.search(r"(?m)^pub fn\s+" + re.escape(p["function"]) + r"\s*(?:<[^>]*>)?\s*\(", mod_src)
                assert m, p["id"]
                brace = mod_src.find("{", m.end())
                end = match_brace(mod_src, brace)
                dest.write_text(mod_src[m.start() : end + 1] + "\n", encoding="utf-8")
            r = grade_one(p, sub, rustc)
            ok = r["status"] == "PASS"
            print(f"selfcheck {p['id']}: {r['status']} ({r['tests_passed']}/{r['tests_total']} tests, {r['elapsed_ms']:.1f} ms)")
            if not ok:
                print("  details:", r["details"])
                return 1
    print("selfcheck: OK")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Grade Rust practice submissions")
    parser.add_argument("--submissions", help="override submissions directory (or GRADER_SUBMISSIONS)")
    parser.add_argument("--rustc", default="rustc", help="rustc executable")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_init = sub.add_parser("init", help="copy problem skeletons into submissions/")
    p_init.add_argument("--track", choices=["hard", "easy_medium", "all"], default="all")
    p_init.add_argument("--problem", help="comma-separated id/number/stem")
    p_init.add_argument("--force", action="store_true")

    p_list = sub.add_parser("list", help="list problems and submission status")
    p_list.add_argument("--track", choices=["hard", "easy_medium", "all"], default="all")

    p_hint = sub.add_parser("hint", help="show hints/targets for a problem")
    p_hint.add_argument("query")

    p_grade = sub.add_parser("grade", help="compile and grade submissions")
    p_grade.add_argument("--track", choices=["hard", "easy_medium", "all"], default="all")
    p_grade.add_argument("--problem", help="comma-separated id/number/stem")
    p_grade.add_argument("--all", action="store_true", help="include missing submissions in report")
    p_grade.add_argument("--json", action="store_true")

    sub.add_parser("selfcheck", help="verify grader against reference solutions")

    args = parser.parse_args()
    if args.submissions:
        os.environ["GRADER_SUBMISSIONS"] = args.submissions
    problems = load_manifest()
    if args.cmd == "init":
        return cmd_init(problems, args.track, args.force, args.problem)
    if args.cmd == "list":
        return cmd_list(problems, args.track)
    if args.cmd == "hint":
        return cmd_hint(problems, args.query)
    if args.cmd == "grade":
        return cmd_grade(problems, args.track, args.problem, args.all, args.json, args.rustc)
    if args.cmd == "selfcheck":
        return cmd_selfcheck(args.rustc)
    return 2


if __name__ == "__main__":
    sys.exit(main())
