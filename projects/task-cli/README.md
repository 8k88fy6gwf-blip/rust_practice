# task-cli — std-only CLI + library project

A small task manager demonstrating Rust project structure for take-home assignments and small-company interviews.

## Features

- Library (`src/lib.rs`) with `TaskStore`, typed `TaskError` (Display/Error/From), validation, priority sorting, escaped line-format persistence, round-trip/corrupt-line tests.
- Binary (`src/main.rs`) parsing subcommands without external crates: `add`, `list`, `done`, `remove`, `stats`.
- Data path via `TASK_CLI_FILE` env var or `tasks.txt`.

## Run

```bash
cd projects/task-cli
cargo test
cargo run -- add "write tests" 5
TASK_CLI_FILE=/tmp/demo.tasks cargo run -- add "refactor api" 4
TASK_CLI_FILE=/tmp/demo.tasks cargo run -- list
TASK_CLI_FILE=/tmp/demo.tasks cargo run -- done 1
TASK_CLI_FILE=/tmp/demo.tasks cargo run -- stats
```

## Design talking points

- **Error handling:** library returns typed `TaskError` enum; `From<io::Error>` + `?`; CLI converts errors to user messages/exit codes; no `unwrap` on user-controlled input (tests only).
- **Persistence format:** `id|priority|done|title`; escapes backslashes/pipes; parser reports line number on corruption; `next_id = max_id + 1` survives reloads/deletions.
- **API design:** `&str` input rather than `String`; `Result<&Task, _>` from `add`; `pending_by_priority` returns borrowed slice/vec without cloning; could generalize storage behind a `trait Storage` (see `interview/EXERCISES.md` Exercise 17).
- **Extend for interviews:** add due dates/tags, JSON storage, undo, edit command, `impl Display` for Task, integration CLI tests using `std::process::Command`, or a `Storage` trait with file/memory impls.
