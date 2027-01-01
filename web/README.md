# rust_practice Web Studio

The browser workspace for `rust_practice`. It compiles 300 projects, 60 primers,
40 study decks (1,330 cards), 60 labs, 16 learning paths, and 600 references in
41 categories into a Rust WebAssembly core, with a code editor and live hidden-test
runner.

## What's in the studio

- Command palette (`Ctrl/⌘+K`) and three study atmospheres: Night Foundry,
  Blueprint, and Oxide Paper.
- Today's Sitting timer, completion seals, and the local Field Ledger.
- Study decks with SM-2 scheduling (due, weak, new, and cram modes), a review
  heatmap, and a card browser.
- A home dashboard with Today's plan, progress bars, a daily goal ring, and
  streaks.
- Primer reader with reading progress and text-size controls, Learning Paths
  (`#/paths`), and a Rust Labs view covering low-level systems, GPU kernels,
  frontier ML/LLM, DeepSeek architectures, the 9-stage AI & LLM and networking
  crash-course ladders, Candle, and Burn.
- Reference library with bookmarks, saved filter, sorting, and copy-link.
- A "Download offline copy" action that packages the studio as a static zip.

The offline bundle is built by `./web/build.sh`: it writes
`web/dist/download/rust-practice-studio.zip` (the site, compiled WASM, and
`serve.sh`, `serve.py`, `README.txt`) and
`web/dist/download/manifest.json` (counts, size, and build time). The in-app
download modal reads both files.

## Layout

- `wasm/` — `rust_practice_web` Rust crate compiled to `wasm32-unknown-unknown`.
  `build.rs` embeds all 300 starter templates, hidden test files, and reference
  solutions; the crate also embeds `catalogue/projects-data.json`, the 60
  primers, the 40 study/Q&A/flashcard banks, `ml-labs/labs.json`,
  `labs/labs.json`, and `RUST_REFERENCES.md`.
- `site/` — static HTML/CSS/JS front end: CodeMirror Rust editor, Markdown
  reader, spaced-repetition trainer, Learning Paths, Rust Labs browser,
  reference library, and offline download modal.
- `ml-labs/` — standalone Rust ML lab crates. `core-labs` runs offline with 45
  tests; `candle-lab` and `burn-lab` fetch crates from crates.io.
- `labs/` — offline lab crates: the 9-stage AI/LLM (`llm-ai-crash`) and
  networking (`networking-crash`) crash-course ladders, plus systems emulation,
  distributed systems, databases, ML/finance, simulation, chemistry, PQC, NLP,
  and economics labs. All are pure `std` and offline.
- `dist/` — generated deployable site (gitignored).

## Build

```bash
rustup target add wasm32-unknown-unknown
./web/build.sh
python3 -m http.server 8080 --directory web/dist
```

The build runs the crate's native tests, builds the release WASM module, copies
the site and `rust_practice_web.wasm` into `web/dist/`, and packages the offline
zip plus `manifest.json` under `web/dist/download/`.

## How the editor runs Rust tests

The WASM core exports a small JSON API (`projects`, `project`, `articles`,
`cards`, `labs`, `references`, `meta`, `harness`). When you press **Run tests**,
the browser asks the WASM core to wrap your editor code with that project's
hidden test module (the same harness used by `catalogue/project_grader`), then
POSTs the combined source to the public [Rust Playground](https://play.rust-lang.org)
execute API in release mode with tests enabled. No code leaves the browser until
you press **Run tests**. Results appear as per-test pass/fail rows; a passing
project is marked solved.

Drafts, solved progress, study scheduling (SM-2 ease/interval/due records),
review history, theme and reader preferences, read state, and saved references
live in `localStorage` under `rp_web_*` keys. Legacy string study ratings are
migrated automatically.

## Deployment

`dist/` is a static site and can be served from any static host. The repository
deploys GitHub Pages from the `gh-pages` branch with `./web/deploy.sh`.
