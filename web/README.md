# rust_practice Web Studio

A browser front end for the latest `rust_practice` study workspace (the 300-project
Master Catalogue, 60 primers/deep dives, 1330 study cards across 40 spaced-repetition
decks, 60 hands-on labs, 16 learning paths, and 600 references across 41 categories),
compiled into a Rust WebAssembly core with a solution editor and live hidden-test
runner.

Highlights: command palette (`Ctrl/⌘+K`), three study atmospheres (Night Foundry, Blueprint, Oxide Paper), a guided Today's Sitting timer, completion seals and a local Field Ledger, SM-2 study
scheduling with due/weak/new/cram modes, a review heatmap and card browser, a home
dashboard with Today's plan, daily goal ring and streaks, progress bars, a Learning
Paths view (`#/paths`), reference bookmarks/saved filter/sort/copy-link, reading
progress and text-size controls in the primer reader, and a dedicated Rust Labs view
covering low-level systems, GPU kernels, frontier ML/LLM, DeepSeek architectures, the
9-stage AI & LLM and networking crash-course ladders, and Candle and Burn. A
"Download offline copy" action packages the whole studio as a static zip.

Offline bundle: `./web/build.sh` also writes
`web/dist/download/rust-practice-studio.zip` (site + compiled WASM + `serve.sh`,
`serve.py`, `README.txt`) and `web/dist/download/manifest.json` (counts, size, build
time), which powers the in-app download modal.

## Layout

- `wasm/` — `rust_practice_web` Rust crate compiled to `wasm32-unknown-unknown`.
  `build.rs` embeds all 300 starter templates, hidden test files, and reference
  solutions; the crate also embeds `catalogue/projects-data.json`, the 60
  primers/docs, the 40 study/Q&A/flashcard banks, `ml-labs/labs.json` and
  `labs/labs.json`, and `RUST_REFERENCES.md`.
- `site/` — static HTML/CSS/JS front end (CodeMirror Rust editor, Markdown reader,
  spaced-repetition trainer, Learning Paths, Rust Labs browser, reference library,
  offline download modal).
- `ml-labs/` — standalone Rust ML lab crates (`core-labs` runs offline with 45 tests;
  `candle-lab` and `burn-lab` fetch crates from crates.io).
- `labs/` — offline lab crates: the 9-stage AI/LLM (`llm-ai-crash`) and
  networking (`networking-crash`) crash-course ladders, plus systems emulation,
  distributed systems, databases, ML/finance, simulation, chemistry, PQC, NLP and
  economics labs; all pure `std` and offline.
- `dist/` — generated deployable site (gitignored).

## Build

```bash
rustup target add wasm32-unknown-unknown
./web/build.sh
python3 -m http.server 8080 --directory web/dist
```

The build runs the crate's native tests, builds the release WASM module, copies the
site + `rust_practice_web.wasm` into `web/dist/`, and packages the offline zip plus
`manifest.json` under `web/dist/download/`.

## How the editor runs Rust tests

The WASM core exports a small JSON API (`projects`, `project`, `articles`,
`cards`, `labs`, `references`, `meta`, `harness`). When you press **Run tests**, the browser asks
the WASM core to wrap your editor code with that project's hidden test module
(the same harness used by `catalogue/project_grader`), then POSTs the combined
source to the public [Rust Playground](https://play.rust-lang.org) execute API in
release mode with tests enabled. Nothing is sent anywhere until you press
**Run tests**. Results are parsed into per-test pass/fail rows, and passing a
project marks it solved.

Drafts, solved progress, study scheduling (SM-2 ease/interval/due records),
review history, theme/reader preferences, read state, and saved references live in
`localStorage` under `rp_web_*` keys. Legacy string study ratings are migrated
automatically.

## Deployment

`dist/` is a static site and can be served from any static host. The repository
hooks up GitHub Pages from the `gh-pages` branch using `./web/deploy.sh`.
