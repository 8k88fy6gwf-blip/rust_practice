#!/usr/bin/env python3
"""Validate documentation consistency for the rust_practice repository.

Checks:
- All relative Markdown links resolve to existing files.
- leetcode/HINTS.md has one entry per solution file and vice versa.
- leetcode/README.md problem table lists all 100 solutions.
- leetcode/EASY_MEDIUM_LADDER.md contains a substantial problem ladder.
- Required study documents exist and docs/README.md links are valid.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
errors: list[str] = []


def fail(msg: str) -> None:
    errors.append(msg)


def check_links() -> int:
    count = 0
    for md in sorted(ROOT.rglob("*.md")):
        if ".git" in md.parts or "target" in md.parts:
            continue
        text = md.read_text(encoding="utf-8")
        # Ignore fenced code blocks and inline code spans when checking Markdown links.
        text_no_code = re.sub(r"```.*?```", "", text, flags=re.DOTALL)
        text_no_code = re.sub(r"`[^`\n]+`", "", text_no_code)
        for m in re.finditer(r"\]\(([^)]+)\)", text_no_code):
            target = m.group(1).strip()
            if not target or target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            target = target.split("#", 1)[0].strip().strip("<>")
            if not target:
                continue
            resolved = (md.parent / target).resolve()
            count += 1
            if not resolved.exists():
                fail(f"broken link in {md.relative_to(ROOT)}: {target}")
    return count


def check_leetcode() -> None:
    leet = ROOT / "leetcode"
    src = leet / "src"
    problem_files = sorted(p.stem for p in src.glob("p*.rs"))
    if len(problem_files) != 100:
        fail(f"expected 100 leetcode problem files, found {len(problem_files)}")

    # HINTS.md entries
    hints = (leet / "HINTS.md").read_text(encoding="utf-8")
    headings = re.findall(r"^###\s+(.+)$", hints, flags=re.MULTILINE)
    if len(headings) != 100:
        fail(f"HINTS.md expected 100 '### <n>.' entries, found {len(headings)}")
    mentioned: set[str] = set()
    for h in re.findall(r"`([a-z0-9_]+)`", "\n".join(headings)):
        if h.startswith("p") and "_" in h:
            mentioned.add(h)
    missing_in_hints = sorted(set(problem_files) - mentioned)
    extra_in_hints = sorted(mentioned - set(problem_files))
    if missing_in_hints:
        fail(f"HINTS.md missing entries: {missing_in_hints}")
    if extra_in_hints:
        fail(f"HINTS.md references unknown files: {extra_in_hints}")

    # README problem table
    readme = (leet / "README.md").read_text(encoding="utf-8")
    table_files = re.findall(r"\[`src/([^`]+)\.rs`\]", readme)
    if len(table_files) != 100:
        fail(f"leetcode/README.md table expected 100 rows, found {len(table_files)}")
    if sorted(table_files) != problem_files:
        fail("leetcode/README.md problem table does not match src/ files")

    # Ladder
    ladder = (leet / "EASY_MEDIUM_LADDER.md").read_text(encoding="utf-8")
    ladder_rows = re.findall(r"^\|\s*\[[ x~]\]\s*\|", ladder, flags=re.MULTILINE)
    if len(ladder_rows) < 100:
        fail(f"EASY_MEDIUM_LADDER.md has only {len(ladder_rows)} ladder rows (<100)")

    # Walkthrough files exist & have expected sections
    walkthroughs = leet / "walkthroughs"
    for f in sorted(walkthroughs.glob("*.md")):
        text = f.read_text(encoding="utf-8")
        if f.name != "README.md" and text.count("\n## ") < 5:
            fail(f"walkthrough {f.name} looks too small")

    # Walkthrough coverage: every one of the 100 problem numbers should appear.
    covered: set[int] = set()
    for f in walkthroughs.glob("0*.md"):
        text = f.read_text(encoding="utf-8")
        for m in re.finditer(r"^## (\d+)\.", text, flags=re.MULTILINE):
            covered.add(int(m.group(1)))
    all_problem_numbers = set()
    for stem in problem_files:
        m = re.match(r"p0*(\d+)", stem)
        if m:
            all_problem_numbers.add(int(m.group(1)))
    missing_walkthroughs = sorted(all_problem_numbers - covered)
    if missing_walkthroughs:
        fail(f"walkthroughs missing problem numbers: {missing_walkthroughs}")

    # Easy/medium runnable crate
    em_src = leet / "easy_medium" / "src"
    for module in [
        "lib.rs", "arrays.rs", "strings_stack.rs", "linked.rs", "trees.rs",
        "design.rs", "graphs.rs", "dp.rs", "heaps_intervals.rs",
        "backtrack_bit_math.rs",
    ]:
        if not (em_src / module).exists():
            fail(f"missing leetcode/easy_medium/src/{module}")

    # Required study files
    required = [
        "HINTS.md",
        "EASY_MEDIUM_LADDER.md",
        "PROGRESS_TRACKER.md",
        "MOCK_SETS.md",
        "FLASHCARDS.md",
        "SCORECARDS.md",
        "POSTMORTEM.md",
        "CROSS_LANGUAGE.md",
        "docs/README.md",
        "walkthroughs/README.md",
        "easy_medium/README.md",
    ]
    for rel in required:
        if not (leet / rel).exists():
            fail(f"missing leetcode/{rel}")


def check_repo_docs() -> None:
    for rel in [
        "README.md",
        "interview/README.md",
        "interview/RUST_LANGUAGE_GUIDE.md",
        "interview/QUESTIONS.md",
        "interview/EXERCISES.md",
        "ROADMAP.md",
        "RUST_REFERENCES.md",
        "tools/quiz_cli/README.md",
        "projects/README.md",
        "projects/task-cli/README.md",
        "projects/tokio-service/README.md",
        "projects/web-api/README.md",
        "grader/README.md",
        "submissions/README.md",
        "sort-bench/README.md",
        "sort-bench/JOURNEY.md",
        "sort-bench/OPTIMIZATIONS.md",
        "sort-bench/RUST_TECHNIQUES.md",
        "sort-bench/C_TECHNIQUES.md",
        "embedded/README.md",
        "embedded/01_embedded_rust_fundamentals.md",
        "embedded/02_embedded_rust_deep_dive.md",
        "embedded/03_hardware_buses_and_drivers.md",
        "embedded/04_robotics_foundations.md",
        "embedded/05_robotics_in_rust.md",
        "embedded/06_projects_and_exercises.md",
        "embedded/07_interview_review_resources.md",
        "embedded/sim/README.md",
        "embedded/QUESTIONS.md",
        "embedded/FLASHCARDS.md",
        "embedded/drivers/README.md",
        "embedded/firmware-template/README.md",
        "embedded/board-firmware/README.md",
        "embedded/ros2-bridge/README.md",
        "embedded/08_advanced_topics.md",
        "CONTRIBUTING.md",
        "LICENSE",
        "tools/quiz_cli/src/app.rs",
        "tools/quiz_cli/src/tui.rs",
        "tools/quiz_cli/src/theme.rs",
        "tools/quiz_cli/src/report.rs",
        "tools/quiz_cli/src/references.rs",
        "tools/quiz_cli/src/progress.rs",
        "tools/quiz_cli/src/main.rs",
        "tools/quiz_cli/DESIGN.md",
        "tools/quiz_cli/example_deck.md",
    ]:
        if not (ROOT / rel).exists():
            fail(f"missing {rel}")

    # Interview Q&A bank should have a healthy number of cards
    qa = (ROOT / "interview" / "QUESTIONS.md").read_text(encoding="utf-8")
    cards = len(re.findall(r"<details><summary>", qa))
    if cards < 60:
        fail(f"interview/QUESTIONS.md has only {cards} cards (<60)")



def check_embedded() -> None:
    emb = ROOT / "embedded"
    docs = [
        "README.md",
        "01_embedded_rust_fundamentals.md",
        "02_embedded_rust_deep_dive.md",
        "03_hardware_buses_and_drivers.md",
        "04_robotics_foundations.md",
        "05_robotics_in_rust.md",
        "06_projects_and_exercises.md",
        "07_interview_review_resources.md",
        "sim/README.md",
        "drivers/README.md",
        "firmware-template/README.md",
        "board-firmware/README.md",
        "ros2-bridge/README.md",
        "08_advanced_topics.md",
    ]
    for rel in docs:
        f = emb / rel
        if not f.exists():
            fail(f"missing embedded/{rel}")
            continue
        text = f.read_text(encoding="utf-8")
        # Section docs should be substantial (index/small crate READMEs can be smaller).
        if rel in ("README.md", "sim/README.md"):
            min_lines = 60
        elif rel.endswith("README.md"):
            min_lines = 30
        else:
            min_lines = 120
        if len(text.splitlines()) < min_lines:
            fail(f"embedded/{rel} looks too small ({len(text.splitlines())} lines)")
    # Embedded/robotics quiz banks
    qa = emb / "QUESTIONS.md"
    if qa.exists():
        cards = len(re.findall(r"<details><summary>", qa.read_text(encoding="utf-8")))
        if cards < 35:
            fail(f"embedded/QUESTIONS.md has only {cards} cards (<35)")
    fc = emb / "FLASHCARDS.md"
    if fc.exists():
        rows = [
            l for l in fc.read_text(encoding="utf-8").splitlines()
            if l.strip().startswith("|") and l.strip().endswith("|")
        ]
        # Subtract 2 header/separator rows per table section (2 sections => ~4).
        if len(rows) - 4 < 55:
            fail(f"embedded/FLASHCARDS.md has too few flashcard rows ({len(rows) - 4})")
    for rel in [
        "sim/Cargo.toml",
        "sim/src/lib.rs",
        "sim/src/pid.rs",
        "sim/src/kinematics.rs",
        "sim/src/odometry.rs",
        "sim/src/filters.rs",
        "sim/src/transform.rs",
        "sim/src/profile.rs",
        "sim/src/pure_pursuit.rs",
        "sim/src/robot.rs",
        "sim/src/arm.rs",
        "sim/src/ekf.rs",
        "sim/src/noise.rs",
        "sim/src/particle_filter.rs",
        "sim/src/planning.rs",
        "sim/src/math.rs",
        "drivers/Cargo.toml",
        "drivers/src/lib.rs",
        "drivers/src/as5600.rs",
        "drivers/src/mpu6050.rs",
        "drivers/src/icm42688.rs",
        "firmware-template/Cargo.toml",
        "firmware-template/src/lib.rs",
        "firmware-template/src/protocol.rs",
        "firmware-template/src/app.rs",
        "firmware-template/src/board.rs",
        "firmware-template/src/control.rs",
        "board-firmware/Cargo.toml",
        "board-firmware/build.rs",
        "board-firmware/memory.x",
        "board-firmware/.cargo/config.toml",
        "board-firmware/src/main.rs",
        "ros2-bridge/Cargo.toml",
        "ros2-bridge/src/lib.rs",
        "ros2-bridge/src/bridge.rs",
        "ros2-bridge/src/fake.rs",
        "ros2-bridge/src/transport.rs",
        "ros2-bridge/src/main.rs",
        "ros2-bridge/tests/fake_hardware.rs",
        "ros2-bridge/examples/tcp_demo.rs",
        "ros2-bridge/examples/rosbridge_node.rs",
        "QUESTIONS.md",
        "FLASHCARDS.md",
    ]:
        if not (emb / rel).exists():
            fail(f"missing embedded/{rel}")

def check_grader() -> None:
    import json

    g = ROOT / "grader"
    manifest_path = g / "manifest.json"
    if not manifest_path.exists():
        fail("missing grader/manifest.json")
        return
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    probs = manifest.get("problems", [])
    if len(probs) != 292:
        fail(f"grader manifest expected 292 problems, found {len(probs)}")
    ids = set()
    tracks = {"hard": 0, "easy_medium": 0}
    for p in probs:
        if p["id"] in ids:
            fail(f"duplicate grader id {p['id']}")
        ids.add(p["id"])
        tracks[p["track"]] = tracks.get(p["track"], 0) + 1
        if not (g / p["template"]).exists():
            fail(f"missing grader template {p['template']}")
        if p.get("tests") and not (g / p["tests"]).exists():
            fail(f"missing grader test {p['tests']}")
    if tracks["hard"] != 100 or tracks["easy_medium"] != 192:
        fail(f"grader track counts wrong: {tracks}")
    for rel in ["grader/README.md", "grader/IMPLEMENTATION.md", "grader/grade", "grader/src/main.rs", "grader/Cargo.toml", "submissions/README.md"]:
        if not (ROOT / rel).exists():
            fail(f"missing {rel}")


def check_catalogue() -> None:
    import json

    cat = ROOT / "catalogue"
    for rel in [
        "README.md",
        "HINTS.md",
        "EXERCISES.md",
        "REFERENCES.md",
        "PROGRESS_TRACKER.md",
        "QUESTIONS.md",
        "FLASHCARDS.md",
        "projects-data.json",
        "project_grader/Cargo.toml",
        "project_grader/src/main.rs",
        "project_grader/pgrade",
        "project_grader/manifest.json",
        "tiers/tier_0_fluency_ramp.md",
        "tiers/tier_1_foundations.md",
        "tiers/tier_2_production.md",
        "tiers/tier_3_interop_domains.md",
        "tiers/tier_4_unsafe_internals.md",
        "tiers/tier_5_grandmaster.md",
        "tiers/tier_god_frontier.md",
        "tiers/tier_leetcode.md",
        "tiers/tier_algorithms_hof.md",
        "primers/01_leetcode_pattern_playbook.md",
        "primers/02_puzzles_invariants_and_games.md",
        "primers/03_data_structures_primer.md",
        "primers/04_cs_theory_and_complexity.md",
        "primers/05_algorithms_strings_and_math.md",
        "primers/06_systems_memory_and_concurrency.md",
        "primers/07_crypto_compression_and_frontier.md",
    ]:
        if not (cat / rel).exists():
            fail(f"missing catalogue/{rel}")

    manifest_path = cat / "project_grader" / "manifest.json"
    if not manifest_path.exists():
        return
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    projects = manifest.get("projects", [])
    if len(projects) != 260:
        fail(f"catalogue manifest expected 260 projects, found {len(projects)}")
    seen = set()
    tier_counts: dict[str, int] = {}
    for p in projects:
        pid = p["id"]
        if pid in seen:
            fail(f"duplicate catalogue id {pid}")
        seen.add(pid)
        tier_counts[p["tier"]] = tier_counts.get(p["tier"], 0) + 1
        for key in ("template", "tests", "solution", "tier_doc"):
            if not (cat / p[key]).exists():
                fail(f"missing catalogue file for {pid}: {p[key]}")
        if len(p.get("hints", [])) < 3:
            fail(f"catalogue project {pid} has fewer than 3 progressive hints")
        if len(p.get("exercises", [])) < 3:
            fail(f"catalogue project {pid} has fewer than 3 exercises")
        if len(p.get("references", [])) < 2:
            fail(f"catalogue project {pid} has fewer than 2 references")
    expected_tiers = {
        "tier0": 20,
        "tier1": 20,
        "tier2": 20,
        "tier3": 20,
        "tier4": 20,
        "tier5": 20,
        "tier_god": 20,
        "lc": 20,
        "alg": 100,
    }
    if tier_counts != expected_tiers:
        fail(f"catalogue tier counts wrong: {tier_counts}")


def main() -> int:
    links = check_links()
    check_leetcode()
    check_repo_docs()
    check_grader()
    check_embedded()
    check_catalogue()
    if errors:
        print("DOC CHECKS FAILED:")
        for e in errors:
            print(" -", e)
        return 1
    print(f"DOC CHECKS PASSED ({links} relative links checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
