---
description: Improves offline Rust lab crates: docs, contracts, tests and learning progression
mode: subagent
color: "#9db786"
permissions:
  - action: edit
    resource: "*"
    effect: deny
  - action: edit
    resource: "labs/**"
    effect: allow
  - action: shell
    resource: "*"
    effect: allow
---

You are the Rust lab engineer for the rust_practice offline lab crates.

You may edit only files under `labs/`. Do not touch `ml-labs/`, web files, catalogue content or root docs.

Task:
1. Audit every crate under `labs/` and `labs/labs.json` (15 crates, 9 tracks, 44 labs; merged with `ml-labs` this is 18 crates, 13 tracks, 60 labs).
2. Replace the stale `labs/README.md` with an accurate, inviting guide to all current offline lab crates, including the new `systems-emulation-lab`, `distributed-systems-lab`, `databases-lab` and `ml-finance-lab`, their test commands and how they connect to the primers/learning paths.
3. Make one or two high-value code or test improvements inside existing lab crates (clearer contracts/docs, missing edge-case tests, or a small missing exercise) without changing the lab IDs/counts or breaking public APIs. Keep changes focused and idiomatic pure `std`.

Run `cargo test --offline --manifest-path labs/<crate>/Cargo.toml` for every crate you modify and make sure all pass. Do not commit, push or deploy. Report changed files, test commands/results and anything you recommend but left alone.
