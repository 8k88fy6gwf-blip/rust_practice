#!/usr/bin/env bash
# Build the rust_practice web studio into web/dist, including a downloadable
# offline bundle (web/dist/download/rust-practice-studio.zip + manifest.json).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WEB="$ROOT/web"
WASM_CRATE="$WEB/wasm"
DIST="$WEB/dist"

echo "==> Running native tests for the WASM core"
cargo test --offline --manifest-path "$WASM_CRATE/Cargo.toml"

echo "==> Compiling Rust core to wasm32-unknown-unknown (release)"
cargo build --offline --release --target wasm32-unknown-unknown --manifest-path "$WASM_CRATE/Cargo.toml"

WASM_FILE="$WASM_CRATE/target/wasm32-unknown-unknown/release/rust_practice_web.wasm"
if [[ ! -f "$WASM_FILE" ]]; then
  echo "error: expected WASM artifact at $WASM_FILE" >&2
  exit 1
fi

# Append content-hash query strings to local JS/CSS assets and the WASM fetch
# URL, so browsers never mix a cached old WASM (and its content counts) with
# a freshly deployed page.
cache_bust() {
  python3 - "$1" <<'PY'
import hashlib
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])

def short_hash(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()[:12]

app_path = root / "app.js"
wasm_path = root / "rust_practice_web.wasm"
if app_path.exists() and wasm_path.exists():
    wasm_url = f"rust_practice_web.wasm?v={short_hash(wasm_path)}"
    src = app_path.read_text(encoding="utf-8")
    src = src.replace("'rust_practice_web.wasm'", f"'{wasm_url}'")
    app_path.write_text(src, encoding="utf-8")

index_path = root / "index.html"
html = index_path.read_text(encoding="utf-8")

def bust(match: re.Match) -> str:
    attr, rel = match.group("attr"), match.group("path")
    target = root / rel
    if not target.is_file():
        return match.group(0)
    return f'{attr}="{rel}?v={short_hash(target)}"'

html = re.sub(
    r'(?P<attr>src|href)="(?P<path>(?:vendor/)?[^"?#]+\.(?:js|css))"',
    bust,
    html,
)
index_path.write_text(html, encoding="utf-8")
PY
}

rm -rf "$DIST"
mkdir -p "$DIST"
cp -R "$WEB/site/." "$DIST/"
cp "$WASM_FILE" "$DIST/rust_practice_web.wasm"
cache_bust "$DIST"

cat > "$DIST/.nojekyll" <<'EOF'
EOF

echo "==> Packaging offline bundle"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
BUNDLE_DIR="$STAGE/rust-practice-studio"
mkdir -p "$BUNDLE_DIR"
cp -R "$WEB/site/." "$BUNDLE_DIR/"
cp "$WASM_FILE" "$BUNDLE_DIR/rust_practice_web.wasm"
cache_bust "$BUNDLE_DIR"

cat > "$BUNDLE_DIR/serve.sh" <<'EOF'
#!/usr/bin/env bash
# Serve the offline rust_practice Web Studio on http://localhost:8080
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
PORT="${1:-8080}"
echo "rust_practice Web Studio: http://localhost:${PORT}  (Ctrl+C to stop)"
exec python3 -m http.server "$PORT" --bind 127.0.0.1
EOF
chmod +x "$BUNDLE_DIR/serve.sh"

cat > "$BUNDLE_DIR/serve.py" <<'EOF'
#!/usr/bin/env python3
"""Serve the offline rust_practice Web Studio with only the Python stdlib."""
import functools
import http.server
import os
import socketserver
import sys

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
HERE = os.path.dirname(os.path.abspath(__file__))


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()


class ThreadedServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True


def main():
    handler = functools.partial(Handler, directory=HERE)
    with ThreadedServer(("127.0.0.1", PORT), handler) as httpd:
        print(f"rust_practice Web Studio: http://localhost:{PORT}  (Ctrl+C to stop)")
        try:
            httpd.serve_forever()
        except KeyboardInterrupt:
            print()


if __name__ == "__main__":
    main()
EOF
chmod +x "$BUNDLE_DIR/serve.py"

cat > "$BUNDLE_DIR/README.txt" <<'EOF'
rust_practice Web Studio — offline bundle
=========================================

This folder is a complete static copy of the studio: the 300-project
catalogue, primers, study decks, labs, reference library, and the Rust
WebAssembly core. Everything runs in your browser with no build step.

Quick start
-----------
  ./serve.sh              # http://localhost:8080 (uses python3)
  ./serve.sh 8787         # choose another port

or:

  python3 serve.py        # http://localhost:8080
  python3 serve.py 8787

Open the printed URL in your browser. A local server is required because
browsers block WebAssembly and file fetches from file:// URLs.

What works offline
------------------
- Browsing all projects, primers, crash courses, study decks, labs, and
  references.
- Flashcard review (SM-2 scheduling) and all progress tracking.
- Reading progress, drafts, bookmarks, and theme preferences — stored in
  this browser's localStorage, separate from any hosted copy.

What needs the network
----------------------
- "Run tests" in the project editor sends your code to the public Rust
  Playground (play.rust-lang.org) and needs an internet connection.
- External reference links open in your browser and need the network.

To reset local progress, clear this site's data in your browser storage.
EOF

mkdir -p "$BUNDLE_DIR/download"
python3 - "$ROOT" "$BUNDLE_DIR/download/manifest.json" <<'PY'
"""Compute content counts and write the marker manifest inside the bundle."""
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
manifest_path = pathlib.Path(sys.argv[2])

lib_rs = (root / "web/wasm/src/lib.rs").read_text(encoding="utf-8")

# Projects embedded by the WASM core.
projects_data = json.loads((root / "catalogue/projects-data.json").read_text(encoding="utf-8"))
projects = projects_data if isinstance(projects_data, list) else projects_data.get("projects", [])

# Articles and study banks are declared as literal structs in lib.rs.
def section(text: str, start: str, end: str) -> str:
    i = text.index(start)
    j = text.index(end, i)
    return text[i:j]

articles_src = section(lib_rs, "pub fn articles()", "pub fn parse_questions")
primers = len(re.findall(r"\bArticle\s*\{", articles_src))
banks_src = section(lib_rs, "fn study_banks()", "pub fn labs()")
decks = len(re.findall(r"\bStudyBank\s*\{", banks_src))

# Card counts mirror parse_questions / parse_table_cards in web/wasm/src/lib.rs.
def count_question_cards(path: pathlib.Path) -> int:
    count = 0
    lines = path.read_text(encoding="utf-8").splitlines()
    i = 0
    while i < len(lines):
        trimmed = lines[i].strip()
        if trimmed.startswith("<details><summary>"):
            rest = trimmed[len("<details><summary>"):]
            front = rest.split("</summary>", 1)[0].strip()
            answer_parts = []
            i += 1
            while i < len(lines):
                t = lines[i].strip()
                if t.endswith("</details>"):
                    stripped = t[: -len("</details>")].strip()
                    if stripped:
                        answer_parts.append(stripped)
                    break
                if t:
                    answer_parts.append(t)
                i += 1
            if front and answer_parts:
                count += 1
        i += 1
    return count


def is_separator(cell: str) -> bool:
    return bool(cell) and all(ch in "-:" for ch in cell)


def count_table_cards(path: pathlib.Path) -> int:
    count = 0
    for raw in path.read_text(encoding="utf-8").splitlines():
        trimmed = raw.strip()
        if not (trimmed.startswith("|") and trimmed.endswith("|")):
            continue
        cells = [c.strip() for c in trimmed.strip("|").split("|")]
        if len(cells) < 2:
            continue
        front, back = cells[0], cells[1]
        if not front or not back:
            continue
        if front == "Front" or is_separator(front):
            continue
        if front.lower() == "question" or back.lower() == "answer":
            continue
        count += 1
    return count


study_files = re.findall(r'include_str!\("\.\./\.\./\.\./([^"]+)"\)', lib_rs)

# Every study deck file is included via STUDY_*_MD; plus catalogue/interview/embedded Q&A.
question_files = [
    "study/RUST_FOUNDATIONS.md",
    "study/RUST_CONCURRENCY_ASYNC.md",
    "study/RUST_UNSAFE_FFI.md",
    "study/RUST_CRAFT.md",
    "study/STUDY_LOW_LEVEL.md",
    "study/GPU_KERNELS.md",
    "study/STUDY_ML_LLM.md",
    "study/STUDY_DEEPSEEK.md",
    "study/AI_CRASH.md",
    "study/NETWORKING.md",
    "study/COMPILERS.md",
    "study/OPERATING_SYSTEMS.md",
    "study/DISTRIBUTED_SYSTEMS.md",
    "study/DATABASES.md",
    "study/CRYPTOGRAPHY_SECURITY.md",
    "study/TESTING_VERIFICATION.md",
    "study/FINANCE.md",
    "study/PHYSICS.md",
    "study/MATH.md",
    "study/BIOINFORMATICS.md",
    "study/CLOUD_DEVOPS.md",
    "study/DATA_ENGINEERING.md",
    "study/GRAPHICS_AUDIO.md",
    "study/HARDWARE_EDA.md",
    "study/AEROSPACE_CONTROL.md",
    "study/ENERGY_GEOSPATIAL.md",
    "study/HEALTH_INFORMATICS.md",
    "study/EDUCATION_HCI.md",
    "study/ARCHITECTURE_PERFORMANCE.md",
    "study/POST_QUANTUM_CRYPTO.md",
    "study/FORMAL_METHODS.md",
    "study/CHEMISTRY_MATERIALS.md",
    "study/ECONOMICS_GAME_THEORY.md",
    "study/NLP_KNOWLEDGE.md",
    "study/NEUROSCIENCE_BCI.md",
    "study/LAW_ETHICS_PRIVACY.md",
    "study/OPERATIONS_RESEARCH.md",
    "catalogue/QUESTIONS.md",
    "interview/QUESTIONS.md",
    "embedded/QUESTIONS.md",
]
table_files = [
    "catalogue/FLASHCARDS.md",
    "leetcode/FLASHCARDS.md",
    "embedded/FLASHCARDS.md",
]
cards = sum(count_question_cards(root / p) for p in question_files if (root / p).exists())
cards += sum(count_table_cards(root / p) for p in table_files if (root / p).exists())

refs = len(re.findall(r"^- \[", (root / "RUST_REFERENCES.md").read_text(encoding="utf-8"), flags=re.MULTILINE))

labs = 0
for rel in ("ml-labs/labs.json", "labs/labs.json"):
    data = json.loads((root / rel).read_text(encoding="utf-8"))
    labs += len(data.get("labs", []))

manifest = {
    "offline_copy": True,
    "counts": {
        "projects": len(projects),
        "primers": primers,
        "decks": decks,
        "cards": cards,
        "references": refs,
        "labs": labs,
    },
}
manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
PY

mkdir -p "$DIST/download"
ZIP_PATH="$DIST/download/rust-practice-studio.zip"
(
  cd "$STAGE"
  zip -qr "$ZIP_PATH" rust-practice-studio
)

python3 - "$ZIP_PATH" "$BUNDLE_DIR/download/manifest.json" "$DIST/download/manifest.json" <<'PY'
"""Emit hosted bundle metadata (size, build time, counts) for the download modal."""
import datetime
import json
import pathlib
import sys

zip_path = pathlib.Path(sys.argv[1])
marker_path = pathlib.Path(sys.argv[2])
manifest_path = pathlib.Path(sys.argv[3])

marker = json.loads(marker_path.read_text(encoding="utf-8"))
size_bytes = zip_path.stat().st_size
size_mb = round(size_bytes / (1024 * 1024), 2)
manifest = {
    "filename": zip_path.name,
    "generated_at": datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z"),
    "size_bytes": size_bytes,
    "size_mb": size_mb,
    "counts": marker["counts"],
}
manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
print(f"  offline bundle: {manifest['counts']} · {size_mb} MB")
PY

echo "==> Built $DIST"
find "$DIST" -maxdepth 2 -type f -printf '  %8s  %P\n' | sort -k2
echo
echo "Serve locally with:  python3 -m http.server 8080 --directory $DIST"
