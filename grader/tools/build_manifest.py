#!/usr/bin/env python3
"""Build grader/manifest.json plus special templates/tests."""
from __future__ import annotations

import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
GRADER = ROOT / "grader"
LEET = ROOT / "leetcode"


def slugify(title: str) -> str:
    slug = re.sub(r"[^a-zA-Z0-9]+", "_", title.strip().lower()).strip("_")
    return slug


def parse_hints() -> dict[str, dict[str, str]]:
    text = (LEET / "HINTS.md").read_text(encoding="utf-8")
    out: dict[str, dict[str, str]] = {}
    parts = re.split(r"^### ", text, flags=re.M)[1:]
    for part in parts:
        first, _, rest = part.partition("\n")
        m = re.match(r"\d+\.\s*(?:\d+\.\s*)?(.+?)\s*\(`([^`]+)`\)", first)
        if not m:
            continue
        stem = m.group(2)
        pattern = re.search(r"- \*\*Pattern:\*\*\s*(.+)", rest)
        hints = re.search(r"- \*\*Hints:\*\*\s*(.+)", rest)
        rust = re.search(r"- \*\*Rust twist:\*\*\s*(.+)", rest)
        out[stem] = {
            "pattern": pattern.group(1).strip() if pattern else "",
            "hints": hints.group(1).strip() if hints else "",
            "rust": rust.group(1).strip() if rust else "",
        }
    return out


def parse_hard_complexity(stem: str) -> str:
    src = (LEET / "src" / f"{stem}.rs").read_text(encoding="utf-8")
    docs = [line[3:].strip() for line in src.splitlines() if line.startswith("//!")]
    for line in docs:
        if "Time:" in line:
            return line[line.index("Time:"):].strip()
    for line in docs:
        m = re.search(r"\bTime\b.*", line)
        if m:
            return m.group(0).strip()
    for line in docs[1:]:
        low = line.lower()
        if "O(" in line and ("time" in low or "space" in low):
            return line
    for line in docs[1:]:
        if "O(" in line:
            return line
    return ""


def parse_ladder() -> dict[int, dict[str, str]]:
    text = (LEET / "EASY_MEDIUM_LADDER.md").read_text(encoding="utf-8")
    rows = re.findall(
        r"^\|\s*\[[ x~]\]\s*\|\s*(\d+)\s*\|\s*([^|]+?)\s*\|\s*(Easy|Medium|Hard)\s*\|\s*([^|]+?)\s*\|",
        text,
        flags=re.M,
    )
    out: dict[int, dict[str, str]] = {}
    for num_s, title, level, pattern in rows:
        num = int(num_s)
        if num not in out:
            out[num] = {"title": title.strip(), "level": level, "pattern": pattern.strip()}
    return out


NUMBERS = {
    "arrays": [1, 11, 15, 16, 18, 26, 27, 31, 33, 34, 48, 53, 54, 56, 57, 73, 75, 88, 121, 122, 128, 136, 152, 153, 162, 167, 169, 209, 217, 219, 238, 242, 283, 560, 713],
    "strings_stack": [3, 5, 6, 7, 8, 12, 13, 14, 20, 28, 43, 58, 71, 76, 125, 150, 151, 205, 227, 290, 392, 394, 424, 438, 443, 567, 680, 739],
    "linked": [2, 19, 21, 24, 61, 86, 92, 138, 141, 142, 143, 148, 160, 206, 234, 876],
    "trees": [94, 144, 145, 100, 101, 102, 103, 104, 105, 106, 108, 98, 110, 112, 113, 114, 116, 199, 226, 230, 235, 236, 257, 437, 543, 572, 662],
    "graphs": [130, 133, 200, 207, 210, 261, 269, 286, 323, 417, 542, 684, 695, 743, 787, 994, 997, 1091, 1584, 1631, 1791, 1971],
    "dp": [62, 63, 64, 70, 91, 97, 115, 139, 198, 213, 221, 279, 300, 309, 322, 377, 416, 474, 494, 516, 518, 647, 714, 746, 1143],
    "heaps_intervals": [253, 373, 378, 435, 452, 621, 767, 1046, 215, 347],
    "backtrack_bit_math": [17, 22, 39, 40, 46, 47, 50, 69, 77, 78, 90, 93, 131, 137, 172, 190, 191, 204, 268, 338, 371, 79],
}

SPECIAL_TEMPLATES = {
    146: """pub struct LruCache {
    /* add your fields */
}

impl LruCache {
    pub fn new(capacity: i32) -> Self {
        todo!()
    }
    pub fn get(&mut self, key: i32) -> i32 {
        todo!()
    }
    pub fn put(&mut self, key: i32, value: i32) {
        todo!()
    }
}
""",
    155: """pub struct MinStack {
    /* add your fields */
}

impl MinStack {
    pub fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, val: i32) {
        todo!()
    }
    pub fn pop(&mut self) {
        todo!()
    }
    pub fn top(&self) -> i32 {
        todo!()
    }
    pub fn get_min(&self) -> i32 {
        todo!()
    }
}
""",
    208: """pub struct Trie {
    /* add your fields */
}

impl Trie {
    pub fn new() -> Self {
        todo!()
    }
    pub fn insert(&mut self, word: String) {
        todo!()
    }
    pub fn search(&self, word: String) -> bool {
        todo!()
    }
    pub fn starts_with(&self, prefix: String) -> bool {
        todo!()
    }
}
""",
    211: """pub struct WordDictionary {
    /* add your fields */
}

impl WordDictionary {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add_word(&mut self, word: String) {
        todo!()
    }
    pub fn search(&self, word: String) -> bool {
        todo!()
    }
}
""",
    355: """pub struct Twitter {
    /* add your fields */
}

impl Twitter {
    pub fn new() -> Self {
        todo!()
    }
    pub fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        todo!()
    }
    pub fn get_news_feed(&self, user_id: i32) -> Vec<i32> {
        todo!()
    }
    pub fn follow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
    pub fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        todo!()
    }
}
""",
    380: """pub struct RandomizedSet {
    /* add your fields */
}

impl RandomizedSet {
    pub fn new() -> Self {
        todo!()
    }
    pub fn insert(&mut self, val: i32) -> bool {
        todo!()
    }
    pub fn remove(&mut self, val: i32) -> bool {
        todo!()
    }
    pub fn get_random(&mut self) -> i32 {
        todo!()
    }
}
""",
    173: """pub struct BSTIterator {
    /* add your fields */
}

impl BSTIterator {
    pub fn new(root: &Option<Box<TreeNode>>) -> Self {
        todo!()
    }
    pub fn next(&mut self) -> i32 {
        todo!()
    }
    pub fn has_next(&self) -> bool {
        todo!()
    }
}
""",
}

SPECIAL_TESTS = {
    146: """
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), 1);
        c.put(3, 3);
        assert_eq!(c.get(2), -1);
        assert_eq!(c.get(1), 1);
        assert_eq!(c.get(3), 3);
""",
    155: """
        let mut s = MinStack::new();
        s.push(-2);
        s.push(0);
        s.push(-3);
        assert_eq!(s.get_min(), -3);
        s.pop();
        assert_eq!(s.top(), 0);
        assert_eq!(s.get_min(), -2);
""",
    208: """
        let mut t = Trie::new();
        t.insert("apple".into());
        assert!(t.search("apple".into()));
        assert!(!t.search("app".into()));
        assert!(t.starts_with("app".into()));
        t.insert("app".into());
        assert!(t.search("app".into()));
""",
    211: """
        let mut w = WordDictionary::new();
        w.add_word("bad".into());
        w.add_word("dad".into());
        w.add_word("mad".into());
        assert!(!w.search("pad".into()));
        assert!(w.search("bad".into()));
        assert!(w.search(".ad".into()));
        assert!(w.search("b..".into()));
""",
    355: """
        let mut tw = Twitter::new();
        tw.post_tweet(1, 5);
        tw.post_tweet(1, 3);
        tw.follow(1, 2);
        tw.post_tweet(2, 6);
        assert_eq!(tw.get_news_feed(1), vec![6, 3, 5]);
        tw.unfollow(1, 2);
        assert_eq!(tw.get_news_feed(1), vec![3, 5]);
""",
    380: """
        let mut rs = RandomizedSet::new();
        assert!(rs.insert(1));
        assert!(!rs.insert(1));
        assert!(rs.insert(2));
        assert!(rs.remove(1));
        assert!(!rs.remove(1));
        assert_eq!(rs.get_random(), 2);
""",
    173: """
        let root = Some(Box::new(TreeNode {
            val: 7,
            left: Some(Box::new(TreeNode::new(3))),
            right: Some(Box::new(TreeNode::new(15))),
        }));
        let mut it = BSTIterator::new(&root);
        assert_eq!(it.next(), 3);
        assert!(it.has_next());
        assert_eq!(it.next(), 7);
        assert_eq!(it.next(), 15);
        assert!(!it.has_next());
""",
}


def main() -> None:
    manifest: dict = {"problems": []}
    hints = parse_hints()
    hard_list = (GRADER / "tools" / "hard_list.tsv").read_text(encoding="utf-8").splitlines()
    hard_stems = set()
    for line in hard_list:
        stem, title = line.split("\t", 1)
        hard_stems.add(stem)
        num_m = re.search(r"p0*(\d+)", stem)
        num = int(num_m.group(1)) if num_m else 0
        h = hints.get(stem, {})
        hint_parts = []
        if h.get("pattern"):
            hint_parts.append(f"Pattern: {h['pattern']}")
        if h.get("hints"):
            hint_parts.append(h["hints"][:280])
        if h.get("rust"):
            hint_parts.append(f"Rust: {h['rust'][:180]}")
        manifest["problems"].append(
            {
                "id": f"hard/{stem}",
                "track": "hard",
                "number": num,
                "title": title,
                "kind": "module",
                "submission": f"hard/{stem}.rs",
                "template": f"templates/hard/{stem}.rs",
                "tests": f"tests/hard/{stem}.rs",
                "time_limit_ms": 1500,
                "target_complexity": parse_hard_complexity(stem) or "Optimal algorithm for this problem; tests must finish within time budget.",
                "hint": " | ".join(hint_parts) or "See leetcode/HINTS.md and leetcode/docs/.",
            }
        )

    ladder = parse_ladder()
    # Read function names in order from the reference modules.
    modules = list(NUMBERS.keys())
    fn_maps: dict[int, tuple[str, str]] = {}
    for module in modules:
        src = (LEET / "easy_medium" / "src" / f"{module}.rs").read_text(encoding="utf-8")
        names = re.findall(r"^pub fn (\w+)", src, flags=re.M)
        nums = NUMBERS[module]
        if len(names) != len(nums):
            raise SystemExit(f"module {module}: {len(names)} functions vs {len(nums)} numbers")
        for num, name in zip(nums, names):
            fn_maps[num] = (module, name)
    for num, body in SPECIAL_TEMPLATES.items():
        fn_maps[num] = ("special", f"special_{num}")

    easy_numbers = sorted(fn_maps)
    ladder_numbers = sorted(ladder)
    if set(easy_numbers) != set(ladder_numbers):
        raise SystemExit(
            f"mapping mismatch: missing {sorted(set(ladder_numbers)-set(easy_numbers))}, extra {sorted(set(easy_numbers)-set(ladder_numbers))}"
        )
    for num in easy_numbers:
        info = ladder[num]
        module, name = fn_maps[num]
        slug = slugify(info["title"])
        if module == "special":
            tpl = f"templates/easy_medium/special/{num:04d}_{slug}.rs"
            tpath = GRADER / tpl
            tpath.parent.mkdir(parents=True, exist_ok=True)
            tpath.write_text(
                f"// Implement the public API below. Keep names/signatures. No hidden internal structure is required.\n{SPECIAL_TEMPLATES[num]}",
                encoding="utf-8",
            )
            test_rel = f"tests/easy_medium/special/{num:04d}_{slug}.rs"
            tpath = GRADER / test_rel
            tpath.parent.mkdir(parents=True, exist_ok=True)
            tpath.write_text(
                f"#[cfg(test)]\nmod tests {{\n    use super::*;\n    #[test]\n    fn examples() {{\n{SPECIAL_TESTS[num]}    }}\n}}\n",
                encoding="utf-8",
            )
            kind = "special"
            module_field = None
            function_field = None
        else:
            tpl = f"templates/easy_medium/{module}/{name}.rs"
            if not (GRADER / tpl).exists():
                raise SystemExit(f"missing template {tpl}")
            test_rel = None
            kind = "function"
            module_field = module
            function_field = name
        pattern = info["pattern"]
        manifest["problems"].append(
            {
                "id": f"easy_medium/p{num:04d}_{slug}",
                "track": "easy_medium",
                "number": num,
                "title": info["title"],
                "level": info["level"],
                "kind": kind,
                "module": module_field,
                "function": function_field,
                "submission": f"easy_medium/p{num:04d}_{slug}.rs",
                "template": tpl,
                "tests": test_rel,
                "time_limit_ms": 750,
                "target_complexity": "Aim for the optimal pattern/complexity; hidden tests must finish within budget.",
                "hint": f"Pattern: {pattern} (see leetcode/EASY_MEDIUM_LADDER.md and docs/)",
            }
        )

    (GRADER / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    tracks: dict[str, int] = {}
    for p in manifest["problems"]:
        tracks[p["track"]] = tracks.get(p["track"], 0) + 1
    print(f"manifest written: {len(manifest['problems'])} problems {tracks}")


if __name__ == "__main__":
    main()
