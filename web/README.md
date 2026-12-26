# rust_practice Web Studio

A browser front end for the latest `rust_practice` study workspace (the 200-project
Master Catalogue, 18 primers/deep dives, 299 study cards, and 191 references from
the `agy` session), compiled into a Rust WebAssembly core with a solution editor and
live hidden-test runner.

## Layout

- `wasm/` — `rust_practice_web` Rust crate compiled to `wasm32-unknown-unknown`.
  `build.rs` embeds all 200 starter templates, hidden test files, and reference
  solutions; the crate also embeds `catalogue/projects-data.json`, the 18
  primers/docs, the six Q&A/flashcard banks, and `RUST_REFERENCES.md`.
- `site/` — static HTML/CSS/JS front end (CodeMirror Rust editor, Markdown reader,
  flashcard trainer, reference library).
- `dist/` — generated deployable site (gitignored).

## Build

```bash
rustup target add wasm32-unknown-unknown
./web/build.sh
python3 -m http.server 8080 --directory web/dist
```

The build runs the crate's native tests, builds the release WASM module, and copies
the site + `rust_practice_web.wasm` into `web/dist/`.

## How the editor runs Rust tests

The WASM core exports a small JSON API (`projects`, `project`, `articles`,
`cards`, `references`, `harness`). When you press **Run tests**, the browser asks
the WASM core to wrap your editor code with that project's hidden test module
(the same harness used by `catalogue/project_grader`), then POSTs the combined
source to the public [Rust Playground](https://play.rust-lang.org) execute API in
release mode with tests enabled. Nothing is sent anywhere until you press
**Run tests**. Results are parsed into per-test pass/fail rows, and passing a
project marks it solved.

Drafts, solved progress, and flashcard ratings live in `localStorage` under
`rp_web_*` keys.

## Deployment

`dist/` is a static site and can be served from any static host. The repository
hooks up GitHub Pages from the `gh-pages` branch using `./web/deploy.sh`.
