#!/usr/bin/env python3
"""Validate documentation consistency for the rust_practice repository.

Checks:
- All relative Markdown links resolve to existing files.
- leetcode/HINTS.md has one entry per solution file and vice versa.
- leetcode/README.md problem table lists all 100 solutions.
- leetcode/EASY_MEDIUM_LADDER.md contains a substantial problem ladder.
- Required study documents exist and docs/README.md links are valid.
- Catalogue manifest and projects-data.json agree; metadata, tier guides,
  companion indexes, and README matrix cover the same projects.
- Embedded study decks parse into cards, with balanced markup and no empty cards.
- Labs JSON datasets have valid metadata and consistent crate/track/lab links.
- UI learning-path steps and literal hash routes reference known content IDs.
- RUST_REFERENCES.md entries and categories are well formed offline.
- Count claims in docs, catalogue README, and static site match source data.
"""

from __future__ import annotations

import json
import pathlib
import re
import sys
from collections import Counter, defaultdict

ROOT = pathlib.Path(__file__).resolve().parent.parent
errors: list[str] = []
warnings: list[str] = []


def fail(msg: str) -> None:
    errors.append(msg)


def warn(msg: str) -> None:
    warnings.append(msg)


def _read(rel: str) -> str:
    return (ROOT / rel).read_text(encoding="utf-8")


def _load_json(rel: str):
    path = ROOT / rel
    if not path.is_file():
        fail(f"missing {rel}")
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        fail(f"invalid JSON in {rel}: {exc}")
        return None


def _nonempty_str(value) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _to_int(text: str) -> int:
    return int(text.replace(",", ""))


def _paragraph_matching(text: str, predicate) -> str:
    for paragraph in re.split(r"\n\s*\n", text):
        if predicate(paragraph):
            return paragraph
    return ""


def _check_claim_groups(
    rel: str,
    label: str,
    text: str,
    pattern: str,
    expected: list[int],
    flags: int = 0,
) -> None:
    match = re.search(pattern, text, flags)
    if not match:
        warn(f"{rel}: could not locate {label} count claim to verify")
        return
    actual = [_to_int(group) for group in match.groups()]
    if actual != expected:
        fail(f"{rel}: {label} claims {actual}, expected {expected}")


def _extract_js_array(text: str, marker: str) -> str | None:
    """Return the bracketed JS array following marker, respecting strings/comments."""
    marker_pos = text.find(marker)
    if marker_pos < 0:
        return None
    start = text.find("[", marker_pos)
    if start < 0:
        return None
    depth = 0
    quote: str | None = None
    escaped = False
    line_comment = False
    block_comment = False
    i = start
    while i < len(text):
        ch = text[i]
        nxt = text[i + 1] if i + 1 < len(text) else ""
        if line_comment:
            if ch == "\n":
                line_comment = False
        elif block_comment:
            if ch == "*" and nxt == "/":
                block_comment = False
                i += 1
        elif quote:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == quote:
                quote = None
        else:
            if ch in "'\"`":
                quote = ch
            elif ch == "/" and nxt == "/":
                line_comment = True
                i += 1
            elif ch == "/" and nxt == "*":
                block_comment = True
                i += 1
            elif ch == "[":
                depth += 1
            elif ch == "]":
                depth -= 1
                if depth == 0:
                    return text[start + 1 : i]
        i += 1
    return None


def _parse_question_deck(text: str, rel: str) -> int:
    """Parse <details><summary> cards like web/wasm/src/lib.rs and flag malformed markup."""
    lines = text.splitlines()
    cards = 0
    issues: list[str] = []
    i = 0
    while i < len(lines):
        trimmed = lines[i].strip()
        if trimmed.startswith("<details"):
            if (
                not trimmed.startswith("<details><summary>")
                or "</summary>" not in trimmed
            ):
                issues.append(f"line {i + 1}: malformed details/summary opener")
                i += 1
                continue
            rest = trimmed[len("<details><summary>") :]
            front = rest.split("</summary>", 1)[0].strip()
            if not front:
                issues.append(f"line {i + 1}: empty card front")
            answer_parts: list[str] = []
            closed = False
            i += 1
            while i < len(lines):
                t = lines[i].strip()
                if t.endswith("</details>"):
                    closed = True
                    stripped = t[: -len("</details>")].strip()
                    if stripped:
                        answer_parts.append(stripped)
                    break
                if t:
                    answer_parts.append(t)
                i += 1
            if not closed:
                issues.append(f"line {i + 1}: <details> block not closed")
            if not answer_parts:
                issues.append(f"line {i + 1}: empty card answer")
            if front and answer_parts:
                cards += 1
        elif trimmed and any(
            tag in trimmed
            for tag in ("<details", "</details>", "<summary>", "</summary>")
        ):
            issues.append(f"line {i + 1}: stray details/summary tag")
        i += 1

    opens = len(re.findall(r"<details(?=[\s>])", text))
    closes = text.count("</details>")
    summary_opens = text.count("<summary>")
    summary_closes = text.count("</summary>")
    if not (opens == closes == summary_opens == summary_closes):
        issues.append(
            "unbalanced tags "
            f"(details {opens}/{closes}, summary {summary_opens}/{summary_closes})"
        )
    for issue in issues[:5]:
        fail(f"{rel}: {issue}")
    if len(issues) > 5:
        fail(f"{rel}: {len(issues) - 5} more question-card markup issue(s)")
    return cards


def _parse_table_deck(text: str, rel: str) -> int:
    """Count markdown-table flashcards like parse_table_cards and flag malformed rows."""
    cards = 0
    issues: list[str] = []
    for lineno, raw in enumerate(text.splitlines(), 1):
        trimmed = raw.strip()
        if "|" not in trimmed:
            continue
        if trimmed.startswith("|") != trimmed.endswith("|"):
            issues.append(f"line {lineno}: unbalanced table row")
            continue
        if not trimmed.startswith("|"):
            continue
        cells = [cell.strip() for cell in trimmed.strip("|").split("|")]
        if len(cells) < 2:
            issues.append(f"line {lineno}: table row has fewer than 2 cells")
            continue
        front, back = cells[0], cells[1]
        if not front or not back:
            issues.append(f"line {lineno}: empty flashcard cell")
            continue
        if front == "Front" or all(ch in "-:" for ch in front):
            continue
        if front.lower() == "question" or back.lower() == "answer":
            continue
        cards += 1
    if cards == 0:
        issues.append("no flashcard rows found")
    for issue in issues[:5]:
        fail(f"{rel}: {issue}")
    if len(issues) > 5:
        fail(f"{rel}: {len(issues) - 5} more flashcard table issue(s)")
    return cards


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
        "lib.rs",
        "arrays.rs",
        "strings_stack.rs",
        "linked.rs",
        "trees.rs",
        "design.rs",
        "graphs.rs",
        "dp.rs",
        "heaps_intervals.rs",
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
            l
            for l in fc.read_text(encoding="utf-8").splitlines()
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
    g = ROOT / "grader"
    manifest_path = g / "manifest.json"
    if not manifest_path.exists():
        fail("missing grader/manifest.json")
        return
    manifest = _load_json("grader/manifest.json")
    probs = manifest.get("problems") if isinstance(manifest, dict) else None
    if not isinstance(probs, list):
        fail("grader/manifest.json: expected object with 'problems' list")
        return
    if len(probs) != 292:
        fail(f"grader manifest expected 292 problems, found {len(probs)}")
    ids = set()
    tracks = {"hard": 0, "easy_medium": 0}
    for index, p in enumerate(probs):
        if not isinstance(p, dict):
            fail(f"grader manifest problem #{index} is not an object")
            continue
        pid = p.get("id")
        if not _nonempty_str(pid):
            fail(f"grader manifest problem #{index} missing or empty id")
            continue
        if pid in ids:
            fail(f"duplicate grader id {pid}")
        ids.add(pid)
        track = p.get("track")
        if not _nonempty_str(track):
            fail(f"grader problem {pid} missing or empty track")
        else:
            tracks[track] = tracks.get(track, 0) + 1
        template = p.get("template")
        if not _nonempty_str(template):
            fail(f"grader problem {pid} missing or empty template")
        elif not (g / template).exists():
            fail(f"missing grader template {template}")
        tests = p.get("tests")
        if tests:
            if not _nonempty_str(tests):
                fail(f"grader problem {pid} has invalid tests path")
            elif not (g / tests).exists():
                fail(f"missing grader test {tests}")
    if tracks.get("hard") != 100 or tracks.get("easy_medium") != 192:
        fail(f"grader track counts wrong: {tracks}")
    for rel in [
        "grader/README.md",
        "grader/IMPLEMENTATION.md",
        "grader/grade",
        "grader/src/main.rs",
        "grader/Cargo.toml",
        "submissions/README.md",
    ]:
        if not (ROOT / rel).exists():
            fail(f"missing {rel}")


def check_catalogue() -> dict:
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

    info = {
        "project_count": 0,
        "tier_count": 0,
        "project_codes": set(),
        "project_ids": set(),
        "hint_total": 0,
        "exercise_total": 0,
        "tier_doc_ids": {},
    }
    manifest_path = cat / "project_grader" / "manifest.json"
    data_path = cat / "projects-data.json"
    if not manifest_path.exists() or not data_path.exists():
        return info
    manifest_doc = _load_json("catalogue/project_grader/manifest.json")
    data_doc = _load_json("catalogue/projects-data.json")
    if manifest_doc is None or data_doc is None:
        return info

    manifest_projects = (
        manifest_doc.get("projects") if isinstance(manifest_doc, dict) else None
    )
    data_projects = data_doc.get("projects") if isinstance(data_doc, dict) else None
    if not isinstance(manifest_projects, list):
        fail(
            "catalogue/project_grader/manifest.json: expected object with 'projects' list"
        )
        return info
    if not isinstance(data_projects, list):
        fail("catalogue/projects-data.json: expected object with 'projects' list")
        return info

    if manifest_projects != data_projects:
        manifest_ids = [p.get("id") for p in manifest_projects if isinstance(p, dict)]
        data_ids = [p.get("id") for p in data_projects if isinstance(p, dict)]
        only_manifest = sorted(set(manifest_ids) - set(data_ids), key=str)
        only_data = sorted(set(data_ids) - set(manifest_ids), key=str)
        data_by_id = {p.get("id"): p for p in data_projects if isinstance(p, dict)}
        changed: list[str] = []
        for p in manifest_projects:
            if not isinstance(p, dict):
                continue
            pid = p.get("id")
            other = data_by_id.get(pid)
            if other is not None and p != other:
                fields = sorted(
                    key for key in set(p) | set(other) if p.get(key) != other.get(key)
                )
                changed.append(f"{pid}:{','.join(fields)}")
        parts: list[str] = []
        if len(manifest_projects) != len(data_projects):
            parts.append(f"lengths {len(manifest_projects)} vs {len(data_projects)}")
        if only_manifest:
            parts.append(f"only in manifest: {only_manifest[:5]}")
        if only_data:
            parts.append(f"only in projects-data.json: {only_data[:5]}")
        if changed:
            parts.append(f"field differences: {changed[:5]}")
        if not parts:
            parts.append("entry order or content differs")
        fail(
            "catalogue/project_grader/manifest.json and catalogue/projects-data.json "
            f"disagree: {'; '.join(parts)}"
        )

    projects = manifest_projects
    if len(projects) != 300:
        fail(f"catalogue manifest expected 300 projects, found {len(projects)}")

    required_str_fields = (
        "id",
        "code",
        "tier",
        "title",
        "summary",
        "concepts",
        "stack",
        "stretch_label",
        "stretch",
        "submission",
        "template",
        "tests",
        "solution",
        "tier_doc",
        "architecture",
    )
    seen_ids: set[str] = set()
    seen_codes: set[str] = set()
    tier_counts: dict[str, int] = {}
    tier_doc_ids: dict[str, set[str]] = defaultdict(set)
    project_code_to_id: dict[str, str] = {}
    hint_total = 0
    exercise_total = 0
    for index, p in enumerate(projects):
        if not isinstance(p, dict):
            fail(f"catalogue manifest project #{index} is not an object")
            continue
        pid = p.get("id")
        code = p.get("code")
        label = pid if _nonempty_str(pid) else f"#{index}"
        for key in required_str_fields:
            if not _nonempty_str(p.get(key)):
                fail(f"catalogue project {label}: missing or empty {key}")
        if _nonempty_str(pid):
            if pid in seen_ids:
                fail(f"duplicate catalogue id {pid}")
            seen_ids.add(pid)
        if _nonempty_str(code):
            if code in seen_codes:
                fail(f"duplicate catalogue code {code}")
            seen_codes.add(code)
            if _nonempty_str(pid):
                project_code_to_id[code] = pid
        time_limit = p.get("time_limit_ms")
        if (
            not isinstance(time_limit, int)
            or isinstance(time_limit, bool)
            or time_limit <= 0
        ):
            fail(f"catalogue project {label}: time_limit_ms must be a positive integer")
        tier = p.get("tier")
        if _nonempty_str(tier):
            tier_counts[tier] = tier_counts.get(tier, 0) + 1
        tier_doc = p.get("tier_doc")
        if _nonempty_str(tier_doc) and _nonempty_str(pid):
            tier_doc_ids[tier_doc].add(pid)
        for key in ("template", "tests", "solution", "tier_doc"):
            value = p.get(key)
            if _nonempty_str(value) and not (cat / value).exists():
                fail(f"missing catalogue file for {label}: {value}")
        for field, min_len, description in (
            ("hints", 3, "progressive hints"),
            ("exercises", 3, "exercises"),
            ("references", 2, "references"),
        ):
            values = p.get(field)
            if not isinstance(values, list):
                fail(f"catalogue project {label}: {field} must be a list")
                continue
            if len(values) < min_len:
                fail(
                    f"catalogue project {label} has fewer than {min_len} {description}"
                )
            if not all(_nonempty_str(value) for value in values):
                fail(
                    f"catalogue project {label}: {field} contains empty/non-string entries"
                )
            if field == "hints":
                hint_total += len(values)
            elif field == "exercises":
                exercise_total += len(values)

    expected_tiers = {
        "tier0": 20,
        "tier1": 20,
        "tier2": 20,
        "tier3": 20,
        "tier4": 20,
        "tier5": 20,
        "tier_god": 20,
        "lc": 20,
        "alg": 140,
    }
    if tier_counts != expected_tiers:
        fail(f"catalogue tier counts wrong: {tier_counts}")

    info.update(
        project_count=len(projects),
        tier_count=len(tier_counts),
        project_codes=seen_codes,
        project_ids=seen_ids,
        hint_total=hint_total,
        exercise_total=exercise_total,
        tier_doc_ids=dict(tier_doc_ids),
    )

    # Template/test/solution directories must contain exactly the manifest files.
    for subdir, key in (
        ("templates", "template"),
        ("tests", "tests"),
        ("solutions", "solution"),
    ):
        actual = {p.relative_to(cat).as_posix() for p in (cat / subdir).rglob("*.rs")}
        listed = {
            p[key]
            for p in projects
            if isinstance(p, dict) and _nonempty_str(p.get(key))
        }
        missing = sorted(listed - actual)
        extra = sorted(actual - listed)
        if missing:
            fail(
                f"catalogue/{subdir} missing manifest files: {missing[:5]}"
                + (f" (+{len(missing) - 5} more)" if len(missing) > 5 else "")
            )
        if extra:
            fail(
                f"catalogue/{subdir} has unlisted files: {extra[:5]}"
                + (f" (+{len(extra) - 5} more)" if len(extra) > 5 else "")
            )

    # Each tier guide must document exactly the projects assigned to it.
    for doc_path in sorted((cat / "tiers").glob("*.md")):
        rel = doc_path.relative_to(cat).as_posix()
        expected_ids = tier_doc_ids.get(rel, set())
        if not expected_ids:
            fail(f"catalogue/{rel} is not referenced by any project tier_doc")
            continue
        found_ids = set(
            re.findall(r"\*\*ID:\*\*\s*`([^`]+)`", doc_path.read_text(encoding="utf-8"))
        )
        missing = sorted(expected_ids - found_ids)
        extra = sorted(found_ids - expected_ids)
        if missing:
            fail(f"catalogue/{rel} missing project IDs: {missing[:5]}")
        if extra:
            fail(f"catalogue/{rel} has unexpected project IDs: {extra[:5]}")

    # Companion Markdown indexes must cover the same projects as the manifest.
    hints_path = cat / "HINTS.md"
    if hints_path.exists():
        found_hints = set(
            re.findall(
                r"^### .+? \(`([^`]+)`\)", hints_path.read_text(encoding="utf-8"), re.M
            )
        )
        missing = sorted(seen_ids - found_hints)
        extra = sorted(found_hints - seen_ids)
        if missing:
            fail(f"catalogue/HINTS.md missing project IDs: {missing[:5]}")
        if extra:
            fail(f"catalogue/HINTS.md references unknown project IDs: {extra[:5]}")

    exercises_path = cat / "EXERCISES.md"
    if exercises_path.exists():
        found_codes = set(
            re.findall(
                r"^### ((?:\d+(?:\.\d+)?|(?:LC|ALG)-\d+))\s+—",
                exercises_path.read_text(encoding="utf-8"),
                re.M,
            )
        )
        missing = sorted(seen_codes - found_codes)
        extra = sorted(found_codes - seen_codes)
        if missing:
            fail(f"catalogue/EXERCISES.md missing project codes: {missing[:5]}")
        if extra:
            fail(
                f"catalogue/EXERCISES.md references unknown project codes: {extra[:5]}"
            )

    progress_path = cat / "PROGRESS_TRACKER.md"
    if progress_path.exists():
        progress_text = progress_path.read_text(encoding="utf-8")
        rows = re.findall(
            r"^\|\s*\[[ x~]\]\s*\|\s*`([^`]+)`\s*\|.*\|\s*`([^`]+)`\s*\|\s*$",
            progress_text,
            re.M,
        )
        found_map: dict[str, str] = {}
        for code, pid in rows:
            if code in found_map and found_map[code] != pid:
                fail(f"catalogue/PROGRESS_TRACKER.md conflicting row for code {code}")
            found_map[code] = pid
        missing = sorted(seen_codes - set(found_map))
        extra = sorted(set(found_map) - seen_codes)
        if missing:
            fail(f"catalogue/PROGRESS_TRACKER.md missing project codes: {missing[:5]}")
        if extra:
            fail(
                f"catalogue/PROGRESS_TRACKER.md references unknown project codes: {extra[:5]}"
            )
        mismatched = [
            f"{code} -> {found_map[code]} (expected {project_code_to_id[code]})"
            for code in sorted(set(found_map) & seen_codes)
            if code in project_code_to_id
            and found_map[code] != project_code_to_id[code]
        ]
        if mismatched:
            fail(f"catalogue/PROGRESS_TRACKER.md grader IDs mismatch: {mismatched[:5]}")

    readme_path = cat / "README.md"
    if readme_path.exists():
        readme = readme_path.read_text(encoding="utf-8")
        marker = "## Full Quick-Reference Matrix"
        if marker not in readme:
            fail(
                "catalogue/README.md: missing '## Full Quick-Reference Matrix' section"
            )
        else:
            matrix = readme.split(marker, 1)[1]
            matrix_codes = re.findall(r"^\| `([^`]+)` \|", matrix, re.M)
            duplicate_codes = [
                code for code, count in Counter(matrix_codes).items() if count > 1
            ]
            if duplicate_codes:
                fail(
                    "catalogue/README.md quick-reference matrix has duplicate codes: "
                    f"{sorted(duplicate_codes)[:5]}"
                )
            matrix_set = set(matrix_codes)
            missing = sorted(seen_codes - matrix_set)
            extra = sorted(matrix_set - seen_codes)
            if missing:
                fail(f"catalogue/README.md matrix missing project codes: {missing[:5]}")
            if extra:
                fail(
                    f"catalogue/README.md matrix references unknown codes: {extra[:5]}"
                )

    return info


def check_web_decks() -> dict:
    """Validate WASM-embedded articles/banks and parse all study cards."""
    info = {
        "articles": 0,
        "article_ids": set(),
        "decks": 0,
        "bank_ids": set(),
        "cards": 0,
    }
    lib_path = ROOT / "web" / "wasm" / "src" / "lib.rs"
    if not lib_path.is_file():
        fail("missing web/wasm/src/lib.rs")
        return info
    lib = lib_path.read_text(encoding="utf-8")

    include_pattern = r'include_str!\("\.\./\.\./\.\./([^"]+)"\)'
    for rel in sorted(set(re.findall(include_pattern, lib))):
        if not (ROOT / rel).is_file():
            fail(f"web/wasm/src/lib.rs includes missing asset: {rel}")

    const_sources = dict(
        re.findall(
            r'const\s+(\w+)\s*:\s*&str\s*=\s*include_str!\("\.\./\.\./\.\./([^"]+)"\)\s*;',
            lib,
        )
    )

    try:
        articles_src = lib[
            lib.index("pub fn articles()") : lib.index("pub fn parse_questions")
        ]
    except ValueError:
        fail("web/wasm/src/lib.rs: could not locate articles() section")
        articles_src = ""
    if articles_src:
        article_count = len(re.findall(r"\bArticle\s*\{", articles_src))
        article_ids = re.findall(r'\bid:\s*"([^"]+)"', articles_src)
        duplicate_article_ids = sorted(
            key for key, count in Counter(article_ids).items() if count > 1
        )
        if duplicate_article_ids:
            fail(f"web/wasm/src/lib.rs: duplicate article IDs {duplicate_article_ids}")
        if any(not article_id.strip() for article_id in article_ids):
            fail("web/wasm/src/lib.rs: empty article ID")
        for field in ("category", "title", "subtitle", "tags", "content"):
            field_count = len(re.findall(rf"\b{field}:\s*", articles_src))
            if field_count != article_count:
                fail(
                    f"web/wasm/src/lib.rs: {field_count} Article {field} fields "
                    f"for {article_count} articles"
                )
        try:
            cats_src = lib[
                lib.index("const ARTICLE_CATEGORIES") : lib.index("pub struct Article")
            ]
        except ValueError:
            fail("web/wasm/src/lib.rs: could not locate ARTICLE_CATEGORIES")
            cats_src = ""
        declared_categories = set(re.findall(r'"([^"]+)"', cats_src))
        used_categories = re.findall(r'\bcategory:\s*"([^"]+)"', articles_src)
        unknown_categories = sorted(set(used_categories) - declared_categories)
        if unknown_categories:
            fail(
                "web/wasm/src/lib.rs: articles use undeclared categories "
                f"{unknown_categories}"
            )
        article_paths = re.findall(include_pattern, articles_src)
        if len(article_paths) != article_count:
            fail(
                "web/wasm/src/lib.rs: expected one content include per article "
                f"({len(article_paths)} includes for {article_count} articles)"
            )
        duplicate_article_paths = sorted(
            path for path, count in Counter(article_paths).items() if count > 1
        )
        if duplicate_article_paths:
            fail(
                "web/wasm/src/lib.rs: duplicate article content includes "
                f"{duplicate_article_paths[:5]}"
            )
        primer_files = {
            p.relative_to(ROOT).as_posix()
            for p in (ROOT / "catalogue" / "primers").glob("*.md")
        }
        unwired_primers = sorted(primer_files - set(article_paths))
        if unwired_primers:
            fail(f"primers not wired into web/wasm articles: {unwired_primers[:5]}")
        info["articles"] = article_count
        info["article_ids"] = set(article_ids)

    try:
        banks_src = lib[lib.index("fn study_banks()") : lib.index("pub fn labs()")]
    except ValueError:
        fail("web/wasm/src/lib.rs: could not locate study_banks() section")
        banks_src = ""
    bank_starts = [m.start() for m in re.finditer(r"\bStudyBank\s*\{", banks_src)]
    bank_count = len(bank_starts)
    bank_ids: list[str] = []
    total_cards = 0
    parse_cache: dict[str, int] = {}

    def cards_for(kind: str, rel: str) -> int:
        cache_key = f"{kind}:{rel}"
        if cache_key in parse_cache:
            return parse_cache[cache_key]
        path = ROOT / rel
        if not path.is_file():
            cards = 0
        elif kind == "questions":
            cards = _parse_question_deck(path.read_text(encoding="utf-8"), rel)
        else:
            cards = _parse_table_deck(path.read_text(encoding="utf-8"), rel)
        parse_cache[cache_key] = cards
        return cards

    if bank_count:
        for index, start in enumerate(bank_starts):
            end = bank_starts[index + 1] if index + 1 < bank_count else len(banks_src)
            chunk = banks_src[start:end]
            bank_id_match = re.search(r'\bid:\s*"([^"]+)"', chunk)
            if not bank_id_match:
                fail(f"web/wasm/src/lib.rs: StudyBank #{index} missing id")
                continue
            bank_id = bank_id_match.group(1)
            bank_ids.append(bank_id)
            question_refs = re.findall(r"parse_questions\(\s*(\w+)\s*,", chunk)
            table_refs = re.findall(r"parse_table_cards\(\s*(\w+)\s*,", chunk)
            if not question_refs and not table_refs:
                fail(f"web/wasm/src/lib.rs: StudyBank {bank_id} has no card source")
            bank_cards = 0
            for const_name in question_refs:
                rel = const_sources.get(const_name)
                if rel is None:
                    fail(
                        f"web/wasm/src/lib.rs: StudyBank {bank_id} references "
                        f"unknown constant {const_name}"
                    )
                    continue
                bank_cards += cards_for("questions", rel)
            for const_name in table_refs:
                rel = const_sources.get(const_name)
                if rel is None:
                    fail(
                        f"web/wasm/src/lib.rs: StudyBank {bank_id} references "
                        f"unknown constant {const_name}"
                    )
                    continue
                bank_cards += cards_for("tables", rel)
            if bank_cards <= 0:
                fail(f"web/wasm/src/lib.rs: StudyBank {bank_id} has no cards")
            total_cards += bank_cards

    duplicate_bank_ids = sorted(
        key for key, count in Counter(bank_ids).items() if count > 1
    )
    if duplicate_bank_ids:
        fail(f"web/wasm/src/lib.rs: duplicate study bank IDs {duplicate_bank_ids}")
    info.update(decks=bank_count, bank_ids=set(bank_ids), cards=total_cards)
    return info


def check_labs_metadata(article_ids: set[str]) -> dict:
    """Validate labs/labs.json + ml-labs/labs.json structure and cross-references."""
    info = {"labs": 0, "crates": 0, "tracks": 0, "track_ids": set()}
    datasets = ("labs/labs.json", "ml-labs/labs.json")
    parsed: list[tuple[str, dict]] = []
    crates: list[tuple[str, dict]] = []
    tracks: list[tuple[str, dict]] = []
    labs: list[tuple[str, dict]] = []
    crate_id_counts: Counter[str] = Counter()
    crate_name_counts: Counter[str] = Counter()
    track_id_counts: Counter[str] = Counter()
    lab_id_counts: Counter[str] = Counter()

    for rel in datasets:
        data = _load_json(rel)
        if not isinstance(data, dict):
            if data is not None:
                fail(f"{rel}: expected a JSON object")
            continue
        parsed.append((rel, data))
        if "version" in data and (
            not isinstance(data["version"], int) or isinstance(data["version"], bool)
        ):
            fail(f"{rel}: version must be an integer")
        if "updated" in data and not _nonempty_str(data["updated"]):
            fail(f"{rel}: updated must be a non-empty string")
        for key in ("crates", "tracks", "labs"):
            if not isinstance(data.get(key), list):
                fail(f"{rel}: expected '{key}' list")
        for crate in (
            data.get("crates", []) if isinstance(data.get("crates"), list) else []
        ):
            if not isinstance(crate, dict):
                fail(f"{rel}: crate entry is not an object")
                continue
            crates.append((rel, crate))
            if _nonempty_str(crate.get("id")):
                crate_id_counts[crate["id"]] += 1
            if _nonempty_str(crate.get("name")):
                crate_name_counts[crate["name"]] += 1
        for track in (
            data.get("tracks", []) if isinstance(data.get("tracks"), list) else []
        ):
            if not isinstance(track, dict):
                fail(f"{rel}: track entry is not an object")
                continue
            tracks.append((rel, track))
            if _nonempty_str(track.get("id")):
                track_id_counts[track["id"]] += 1
        for lab in data.get("labs", []) if isinstance(data.get("labs"), list) else []:
            if not isinstance(lab, dict):
                fail(f"{rel}: lab entry is not an object")
                continue
            labs.append((rel, lab))
            if _nonempty_str(lab.get("id")):
                lab_id_counts[lab["id"]] += 1

    for label, counter in (
        ("crate id", crate_id_counts),
        ("crate name", crate_name_counts),
        ("track id", track_id_counts),
        ("lab id", lab_id_counts),
    ):
        duplicates = sorted(key for key, count in counter.items() if count > 1)
        if duplicates:
            fail(f"labs data has duplicate {label}s: {duplicates[:5]}")

    for rel, data in parsed:
        for crate in (
            data.get("crates", []) if isinstance(data.get("crates"), list) else []
        ):
            if not isinstance(crate, dict):
                continue
            cid = crate.get("id") if _nonempty_str(crate.get("id")) else "<missing>"
            for field in (
                "id",
                "name",
                "path",
                "toolchain",
                "description",
                "run",
                "runOne",
            ):
                if not _nonempty_str(crate.get(field)):
                    fail(f"{rel}: crate {cid} missing or empty {field}")
            if "offline" in crate and not isinstance(crate["offline"], bool):
                fail(f"{rel}: crate {cid} offline must be a boolean")
            crate_path = crate.get("path")
            crate_name = crate.get("name")
            if _nonempty_str(crate_path) and _nonempty_str(crate_name):
                manifest = ROOT / crate_path / "Cargo.toml"
                if not manifest.is_file():
                    fail(f"{rel}: crate {cid} path has no Cargo.toml: {crate_path}")
                else:
                    match = re.search(
                        r'^\s*name\s*=\s*"([^"]+)"',
                        manifest.read_text(encoding="utf-8"),
                        re.M,
                    )
                    if not match or match.group(1) != crate_name:
                        found = match.group(1) if match else "<none>"
                        fail(
                            f"{rel}: crate {cid} name {crate_name!r} does not match "
                            f"{crate_path}/Cargo.toml package {found!r}"
                        )
        for track in (
            data.get("tracks", []) if isinstance(data.get("tracks"), list) else []
        ):
            if not isinstance(track, dict):
                continue
            tid = track.get("id") if _nonempty_str(track.get("id")) else "<missing>"
            for field in ("id", "title", "description"):
                if not _nonempty_str(track.get(field)):
                    fail(f"{rel}: track {tid} missing or empty {field}")
            lab_ids = track.get("labIds")
            if not isinstance(lab_ids, list) or not all(
                _nonempty_str(x) for x in lab_ids
            ):
                fail(f"{rel}: track {tid} labIds must be a non-empty string list")
            elif len(lab_ids) != len(set(lab_ids)):
                fail(f"{rel}: track {tid} has duplicate labIds")
        for lab in data.get("labs", []) if isinstance(data.get("labs"), list) else []:
            if not isinstance(lab, dict):
                continue
            lid = lab.get("id") if _nonempty_str(lab.get("id")) else "<missing>"
            for field in (
                "id",
                "title",
                "crate",
                "module",
                "path",
                "track",
                "difficulty",
                "summary",
                "challenge",
            ):
                if not _nonempty_str(lab.get(field)):
                    fail(f"{rel}: lab {lid} missing or empty {field}")
            for field in ("tags", "concepts", "hints"):
                values = lab.get(field)
                if (
                    not isinstance(values, list)
                    or not values
                    or not all(_nonempty_str(x) for x in values)
                ):
                    fail(f"{rel}: lab {lid} {field} must be a non-empty string list")
            for field in ("minutes", "level"):
                if field == "level" and field not in lab:
                    continue
                value = lab.get(field)
                if not isinstance(value, int) or isinstance(value, bool) or value <= 0:
                    fail(f"{rel}: lab {lid} {field} must be a positive integer")

    crate_by_id = {c.get("id"): c for _, c in crates if _nonempty_str(c.get("id"))}
    crate_by_name = {
        c.get("name"): c for _, c in crates if _nonempty_str(c.get("name"))
    }
    track_by_id = {t.get("id"): t for _, t in tracks if _nonempty_str(t.get("id"))}
    all_lab_ids = {lab.get("id") for _, lab in labs if _nonempty_str(lab.get("id"))}

    for rel, track in tracks:
        if not isinstance(track, dict):
            continue
        tid = track.get("id")
        for lab_id in (
            track.get("labIds", []) if isinstance(track.get("labIds"), list) else []
        ):
            if lab_id not in all_lab_ids:
                fail(f"{rel}: track {tid} references unknown lab {lab_id}")

    missing_primers: dict[tuple[str, str], list[str]] = defaultdict(list)
    for rel, lab in labs:
        if not isinstance(lab, dict):
            continue
        lid = lab.get("id") if _nonempty_str(lab.get("id")) else "<missing>"
        crate_ref = lab.get("crate")
        crate = crate_by_id.get(crate_ref) or crate_by_name.get(crate_ref)
        if crate_ref and crate is None:
            fail(f"{rel}: lab {lid} references unknown crate {crate_ref}")
        track_id = lab.get("track")
        track = track_by_id.get(track_id)
        if track_id and track is None:
            fail(f"{rel}: lab {lid} references unknown track {track_id}")
        elif track is not None:
            track_lab_ids = track.get("labIds")
            if isinstance(track_lab_ids, list) and lid not in track_lab_ids:
                fail(f"{rel}: lab {lid} is not listed in track {track_id} labIds")
        lab_path = lab.get("path")
        if _nonempty_str(lab_path):
            path = ROOT / lab_path
            if not path.is_file():
                fail(f"{rel}: lab {lid} path does not exist: {lab_path}")
            if _nonempty_str(lab.get("module")) and path.stem != lab["module"]:
                fail(
                    f"{rel}: lab {lid} module {lab['module']!r} does not match "
                    f"path stem {path.stem!r}"
                )
            if crate is not None and _nonempty_str(crate.get("path")):
                crate_prefix = crate["path"].rstrip("/") + "/"
                if not lab_path.startswith(crate_prefix):
                    fail(
                        f"{rel}: lab {lid} path {lab_path!r} is outside its crate "
                        f"{crate['path']!r}"
                    )
        primer = lab.get("primer")
        if _nonempty_str(primer) and primer not in article_ids:
            missing_primers[(rel, primer)].append(lid)

    for (rel, primer), lab_ids in sorted(missing_primers.items()):
        fail(
            f"{rel}: {len(lab_ids)} lab(s) reference missing primer {primer!r}: "
            f"{lab_ids}"
        )

    info.update(
        labs=len(labs),
        crates=len(crates),
        tracks=len(tracks),
        track_ids=set(track_by_id),
    )
    return info


def check_ui_references(
    article_ids: set[str],
    bank_ids: set[str],
    project_codes: set[str],
    project_ids: set[str],
    track_ids: set[str],
) -> int:
    """Validate learning-path targets and literal hash routes in site assets."""
    app_path = ROOT / "web" / "site" / "app.js"
    index_path = ROOT / "web" / "site" / "index.html"
    if not app_path.is_file():
        fail("missing web/site/app.js")
        return 0
    if not index_path.is_file():
        fail("missing web/site/index.html")
    app = app_path.read_text(encoding="utf-8")
    html = index_path.read_text(encoding="utf-8") if index_path.is_file() else ""

    paths_block = _extract_js_array(app, "const LEARNING_PATHS =")
    path_ids: list[str] = []
    if paths_block is None:
        fail("web/site/app.js: could not locate LEARNING_PATHS array")
    else:
        path_ids = re.findall(r"\{\s*id:\s*'([^']+)'", paths_block)
        duplicate_paths = sorted(
            key for key, count in Counter(path_ids).items() if count > 1
        )
        if duplicate_paths:
            fail(f"web/site/app.js: duplicate learning path IDs {duplicate_paths}")
        step_refs = re.findall(
            r"\{\s*kind:\s*'(primer|deck|project)',\s*id:\s*'([^']+)'",
            paths_block,
        )
        step_kinds = set(re.findall(r"kind:\s*'([^']+)'", paths_block))
        unknown_kinds = sorted(step_kinds - {"primer", "deck", "project"})
        if unknown_kinds:
            fail(f"web/site/app.js: unknown learning path step kinds {unknown_kinds}")
        missing_refs: dict[str, set[str]] = defaultdict(set)
        for kind, ref_id in step_refs:
            if kind == "primer" and ref_id not in article_ids:
                missing_refs["primer"].add(ref_id)
            elif kind == "deck" and ref_id not in bank_ids:
                missing_refs["deck"].add(ref_id)
            elif kind == "project" and ref_id not in project_codes | project_ids:
                missing_refs["project"].add(ref_id)
        for kind, missing in sorted(missing_refs.items()):
            fail(
                f"web/site/app.js: learning paths reference unknown {kind} IDs "
                f"{sorted(missing)}"
            )

    path_id_set = set(path_ids)
    valid_literals = {
        "projects": project_codes | project_ids,
        "primers": article_ids,
        "study": bank_ids,
        "labs": track_ids,
        "paths": path_id_set,
    }
    bad_routes: list[tuple[str, str]] = []
    for source_name, source in (
        ("web/site/app.js", app),
        ("web/site/index.html", html),
    ):
        for match in re.finditer(
            r"#/(projects|primers|study|labs|paths)/([A-Za-z0-9_.-]+)", source
        ):
            route, target = match.group(1), match.group(2)
            if target not in valid_literals[route]:
                bad_routes.append((source_name, f"{route}/{target}"))
    for source_name, route in sorted(set(bad_routes)):
        fail(f"{source_name}: literal route references unknown target #{route}")
    return len(path_ids)


def check_reference_structure() -> tuple[int, int]:
    """Validate RUST_REFERENCES.md categories and entry formatting offline."""
    rel = "RUST_REFERENCES.md"
    if not (ROOT / rel).is_file():
        fail(f"missing {rel}")
        return 0, 0
    text = _read(rel)
    categories: list[list[object]] = []
    entries = 0
    issues: list[str] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if stripped.startswith("## "):
            title = stripped[3:].strip()
            if not title:
                issues.append(f"line {lineno}: empty category heading")
            else:
                categories.append([title, 0])
        elif stripped.startswith("- "):
            match = re.match(r"- \[([^\]]+)\]\(([^)]+)\)\s+[—-]\s+(.+)", stripped)
            if not match:
                issues.append(f"line {lineno}: malformed reference entry")
                continue
            title, url, description = (group.strip() for group in match.groups())
            if not title or not url or not description:
                issues.append(f"line {lineno}: empty reference field")
                continue
            if not categories:
                issues.append(f"line {lineno}: reference appears before any category")
                continue
            categories[-1][1] = int(categories[-1][1]) + 1
            entries += 1
    for issue in issues[:5]:
        fail(f"{rel}: {issue}")
    if len(issues) > 5:
        fail(f"{rel}: {len(issues) - 5} more reference formatting issue(s)")
    empty_categories = [str(title) for title, count in categories if count == 0]
    if empty_categories:
        fail(f"{rel}: categories with no entries: {empty_categories[:5]}")
    titles = [str(title) for title, _ in categories]
    duplicate_titles = sorted(
        title for title, count in Counter(titles).items() if count > 1
    )
    if duplicate_titles:
        fail(f"{rel}: duplicate category titles: {duplicate_titles[:5]}")
    if entries == 0:
        fail(f"{rel}: no reference entries found")
    return entries, len(categories)


def check_count_claims(counts: dict[str, int]) -> None:
    """Keep visible counts in docs, static HTML, and catalogue claims in sync."""
    summary_specs = [
        ("projects", "projects", r"(\d[\d,]*)[\s-]projects?\b"),
        ("primers", "primers", r"(\d[\d,]*)\s+primers?\b"),
        (
            "decks",
            "decks",
            r"(\d[\d,]*)\s+(?:(?:study|spaced-repetition)\s+)?decks?\b",
        ),
        ("cards", "cards", r"([\d,]+)\s+(?:study\s+)?cards?\b"),
        ("labs", "labs", r"(\d[\d,]*)\s+(?:hands-on\s+)?labs?\b"),
        ("paths", "learning paths", r"(\d[\d,]*)\s+learning\s+paths?\b"),
        (
            "references",
            "references",
            r"(\d[\d,]*)(?:[\s-]+(?:(?:annotated|curated)\s+)?"
            r"(?:references?|entries)|-entry\s+references?)\b",
        ),
        ("reference_categories", "reference categories", r"(\d[\d,]*)\s+categories\b"),
    ]

    def check_summary(rel: str, paragraph: str) -> None:
        for key, label, pattern in summary_specs:
            _check_claim_groups(rel, label, paragraph, pattern, [counts[key]])

    if (ROOT / "README.md").is_file():
        root_readme = _read("README.md")
        root_para = _paragraph_matching(
            root_readme, lambda p: "Web Studio" in p and "primers" in p
        )
        if not root_para:
            root_para = _paragraph_matching(
                root_readme,
                lambda p: "projects" in p and "primers" in p and "labs" in p,
            )
        if root_para:
            check_summary("README.md", root_para)
        else:
            warn("README.md: could not locate Web Studio summary paragraph")
        _check_claim_groups(
            "README.md",
            "labs/crates/tracks summary",
            root_readme,
            r"(\d[\d,]*)\s+labs across (\d[\d,]*)\s+crates and (\d[\d,]*)\s+tracks",
            [counts["labs"], counts["crates"], counts["tracks"]],
        )

    if (ROOT / "web" / "README.md").is_file():
        web_readme = _read("web/README.md")
        web_para = _paragraph_matching(
            web_readme,
            lambda p: "primers" in p and "decks" in p and "labs" in p,
        )
        if web_para:
            check_summary("web/README.md", web_para)
        else:
            warn("web/README.md: could not locate summary paragraph")

    if (ROOT / "catalogue" / "README.md").is_file():
        cat_readme = _read("catalogue/README.md")
        _check_claim_groups(
            "catalogue/README.md",
            "project title",
            cat_readme,
            r"^# .*?—\s*(\d+)-Project\b",
            [counts["projects"]],
            flags=re.M,
        )
        _check_claim_groups(
            "catalogue/README.md",
            "tiers/projects summary",
            cat_readme,
            r"\*\*(\d+) tiers and (\d+) projects\*\*",
            [counts["tiers"], counts["projects"]],
        )
        _check_claim_groups(
            "catalogue/README.md",
            "exercise total",
            cat_readme,
            r"(\d+) concrete exercises",
            [counts["exercises"]],
        )
        _check_claim_groups(
            "catalogue/README.md",
            "hint total",
            cat_readme,
            r"(\d+) spoiler-folded hints",
            [counts["hints"]],
        )
        _check_claim_groups(
            "catalogue/README.md",
            "template/test/solution totals",
            cat_readme,
            r"\((\d+) starter templates, (\d+) hidden test suites, (\d+) verified",
            [counts["projects"], counts["projects"], counts["projects"]],
        )

    if (ROOT / "web" / "site" / "index.html").is_file():
        html = _read("web/site/index.html")
        for element_id, key in (
            ("nav-projects-count", "projects"),
            ("nav-primers-count", "primers"),
            ("nav-labs-count", "labs"),
        ):
            match = re.search(rf'id="{element_id}"[^>]*>\s*([\d,]+)\s*<', html)
            if not match:
                fail(f"web/site/index.html: missing {element_id} count")
            elif _to_int(match.group(1)) != counts[key]:
                fail(
                    f"web/site/index.html: {element_id} is "
                    f"{match.group(1)}, expected {counts[key]}"
                )
        boot = re.search(r'class="boot-sub">([^<]+)<', html)
        if not boot:
            warn("web/site/index.html: could not locate boot-sub counts")
        else:
            boot_text = boot.group(1)
            for key, label, pattern in (
                ("projects", "boot projects", r"(\d[\d,]*)\s+projects\b"),
                ("primers", "boot primers", r"(\d[\d,]*)\s+primers\b"),
                ("cards", "boot study cards", r"(\d[\d,]*)\s+study cards\b"),
                ("labs", "boot labs", r"(\d[\d,]*)\s+labs\b"),
            ):
                _check_claim_groups(
                    "web/site/index.html",
                    label,
                    boot_text,
                    pattern,
                    [counts[key]],
                )
        _check_claim_groups(
            "web/site/index.html",
            "solved-count total",
            html,
            r'id="solved-count"[^>]*>\s*0\s*</strong>\s*/\s*([\d,]+)\s+solved',
            [counts["projects"]],
        )
        _check_claim_groups(
            "web/site/index.html",
            "meta description projects",
            html,
            r'name="description" content="[^"]*?(\d[\d,]*)\s+practice projects',
            [counts["projects"]],
        )

    if (ROOT / "web" / "site" / "app.js").is_file():
        app = _read("web/site/app.js")
        _check_claim_groups(
            "web/site/app.js",
            "project-count-label",
            app,
            r'id="project-count-label">\s*([\d,]+)\s*<',
            [counts["projects"]],
        )


def main() -> int:
    links = check_links()
    check_leetcode()
    check_repo_docs()
    check_grader()
    check_embedded()
    catalogue_info = check_catalogue()
    web_info = check_web_decks()
    lab_info = check_labs_metadata(web_info["article_ids"])
    path_count = check_ui_references(
        web_info["article_ids"],
        web_info["bank_ids"],
        catalogue_info["project_codes"],
        catalogue_info["project_ids"],
        lab_info["track_ids"],
    )
    reference_count, reference_category_count = check_reference_structure()
    counts = {
        "projects": catalogue_info["project_count"],
        "tiers": catalogue_info["tier_count"],
        "exercises": catalogue_info["exercise_total"],
        "hints": catalogue_info["hint_total"],
        "primers": web_info["articles"],
        "decks": web_info["decks"],
        "cards": web_info["cards"],
        "labs": lab_info["labs"],
        "crates": lab_info["crates"],
        "tracks": lab_info["tracks"],
        "references": reference_count,
        "reference_categories": reference_category_count,
        "paths": path_count,
    }
    check_count_claims(counts)
    for w in warnings:
        print(" - WARN:", w)
    if errors:
        print("DOC CHECKS FAILED:")
        for e in errors:
            print(" -", e)
        return 1
    print(f"DOC CHECKS PASSED ({links} relative links checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
