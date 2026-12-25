# Tier 0 — Absolute Beginner & Rust Fluency Ramp

Build 5–8 projects here using `std` almost exclusively so ownership, borrowing, `Option`/`Result`, iterators, and Cargo modules feel natural before tackling Tier 1.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier0` · `./catalogue/project_grader/pgrade init --tier tier0` · `./catalogue/project_grader/pgrade grade --tier tier0`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `0.01` | [Interactive CLI Unit & Base Converter](#t0-01-interactive-cli-unit-base) | Scalar types, shadowing, std::io::stdin,.trim().parse(), and exhaustive match. | std only | [template](../templates/tier0/t0_01_interactive_cli_unit_base.rs) · [tests](../tests/tier0/t0_01_interactive_cli_unit_base.rs) · [solution](../solutions/tier0/t0_01_interactive_cli_unit_base.rs) |
| `0.02` | [Number Guessing & Bulls-and-Cows Game](#t0-02-number-guessing-bulls-and-cows) | std::cmp::Ordering, loop / break with return values, and mutability discipline. | std (or rand) | [template](../templates/tier0/t0_02_number_guessing_bulls_and_cows.rs) · [tests](../tests/tier0/t0_02_number_guessing_bulls_and_cows.rs) · [solution](../solutions/tier0/t0_02_number_guessing_bulls_and_cows.rs) |
| `0.03` | [Word Frequency & Text Stats CLI (mini-wc)](#t0-03-word-frequency-text-stats-cli-mini) | Owned String vs. borrowed &str, HashMap::entry().or_insert(), and sorting Vec<(&str, usize)>. | std only | [template](../templates/tier0/t0_03_word_frequency_text_stats_cli_mini.rs) · [tests](../tests/tier0/t0_03_word_frequency_text_stats_cli_mini.rs) · [solution](../solutions/tier0/t0_03_word_frequency_text_stats_cli_mini.rs) |
| `0.04` | [Command-Line Todo Manager (Flat File)](#t0-04-command-line-todo-manager-flat) | Defining struct and enum, Vec<Task>, std::env::args, and basic file read/write. | std only | [template](../templates/tier0/t0_04_command_line_todo_manager_flat.rs) · [tests](../tests/tier0/t0_04_command_line_todo_manager_flat.rs) · [solution](../solutions/tier0/t0_04_command_line_todo_manager_flat.rs) |
| `0.05` | [Caesar, Vigenère & ROT13 Cipher Tool](#t0-05-caesar-vigen-re-rot13-cipher-tool) | Safe UTF-8 char iteration vs. raw ASCII byte math,.chars().map().collect(), and Result. | std only | [template](../templates/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs) · [tests](../tests/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs) · [solution](../solutions/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs) |
| `0.06` | [Markdown Link Extractor & Plaintext Stripper](#t0-06-markdown-link-extractor-plaintext) | Safe &str slicing, Option combinators (.and_then,.unwrap_or), and borrowing without unnecessary.clone(). | std only | [template](../templates/tier0/t0_06_markdown_link_extractor_plaintext.rs) · [tests](../tests/tier0/t0_06_markdown_link_extractor_plaintext.rs) · [solution](../solutions/tier0/t0_06_markdown_link_extractor_plaintext.rs) |
| `0.07` | [Simple Calculator & RPN Evaluator](#t0-07-simple-calculator-rpn-evaluator) | Using Vec<f64> as a stack, enum Token, implementing FromStr, and returning a custom Result<f64, CalcError>. | std only | [template](../templates/tier0/t0_07_simple_calculator_rpn_evaluator.rs) · [tests](../tests/tier0/t0_07_simple_calculator_rpn_evaluator.rs) · [solution](../solutions/tier0/t0_07_simple_calculator_rpn_evaluator.rs) |
| `0.08` | [Terminal Wordle / Hangman Clone](#t0-08-terminal-wordle-hangman-clone) | Fixed-size arrays, HashSet<char>, encapsulating game state in a struct, and implementing fmt::Display. | std only | [template](../templates/tier0/t0_08_terminal_wordle_hangman_clone.rs) · [tests](../tests/tier0/t0_08_terminal_wordle_hangman_clone.rs) · [solution](../solutions/tier0/t0_08_terminal_wordle_hangman_clone.rs) |
| `0.09` | [Personal Expense Tracker & CSV Summarizer](#t0-09-personal-expense-tracker-csv) | Struct methods (impl), grouping with HashMap, and functional iterator pipelines (.filter(),.map(),.fold()). | std only | [template](../templates/tier0/t0_09_personal_expense_tracker_csv.rs) · [tests](../tests/tier0/t0_09_personal_expense_tracker_csv.rs) · [solution](../solutions/tier0/t0_09_personal_expense_tracker_csv.rs) |
| `0.10` | [Recursive Directory Tree & Disk Usage CLI (mini-tree)](#t0-10-recursive-directory-tree-disk) | std::path::{Path, PathBuf}, std::fs::read_dir, recursion, and skipping unreadable entries gracefully. | std only | [template](../templates/tier0/t0_10_recursive_directory_tree_disk.rs) · [tests](../tests/tier0/t0_10_recursive_directory_tree_disk.rs) · [solution](../solutions/tier0/t0_10_recursive_directory_tree_disk.rs) |
| `0.11` | [Pomodoro Timer & Stopwatch CLI](#t0-11-pomodoro-timer-stopwatch-cli) | Monotonic std::time::Instant, Duration arithmetic, std::thread::sleep, and flushing stdout. | std only | [template](../templates/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs) · [tests](../tests/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs) · [solution](../solutions/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs) |
| `0.12` | [Conway's Game of Life (Terminal Grid)](#t0-12-conway-s-game-of-life-terminal) | Indexing a 2D grid inside a flat Vec<bool>, swapping front/back buffers with std::mem::swap, and wrapping arithmetic. | std only | [template](../templates/tier0/t0_12_conway_s_game_of_life_terminal.rs) · [tests](../tests/tier0/t0_12_conway_s_game_of_life_terminal.rs) · [solution](../solutions/tier0/t0_12_conway_s_game_of_life_terminal.rs) |
| `0.13` | [Spaced-Repetition Flashcard Quizzer](#t0-13-spaced-repetition-flashcard) | Organizing code across mod files, deriving Serialize / Deserialize, and working with SystemTime. | serde, serde_json | [template](../templates/tier0/t0_13_spaced_repetition_flashcard.rs) · [tests](../tests/tier0/t0_13_spaced_repetition_flashcard.rs) · [solution](../solutions/tier0/t0_13_spaced_repetition_flashcard.rs) |
| `0.14` | [Duplicate File Finder](#t0-14-duplicate-file-finder) | Multi-stage filtering with HashMap<u64, Vec<PathBuf>>, BufReader fixed-buffer reads, and io::Read. | std only | [template](../templates/tier0/t0_14_duplicate_file_finder.rs) · [tests](../tests/tier0/t0_14_duplicate_file_finder.rs) · [solution](../solutions/tier0/t0_14_duplicate_file_finder.rs) |
| `0.15` | [Generic Stack, Queue & Ring Buffer Library](#t0-15-generic-stack-queue-ring-buffer) | Type parameters <T>, trait bounds (Debug, Default, PartialEq), IntoIterator, and #[cfg(test)] unit tests. | std only | [template](../templates/tier0/t0_15_generic_stack_queue_ring_buffer.rs) · [tests](../tests/tier0/t0_15_generic_stack_queue_ring_buffer.rs) · [solution](../solutions/tier0/t0_15_generic_stack_queue_ring_buffer.rs) |
| `0.16` | [Mini Contact Book with Custom Search Traits](#t0-16-mini-contact-book-with-custom) | Defining custom traits, passing closures (impl Fn(&Contact) -> bool), and contrasting static generics vs. &dyn Trait. | std only | [template](../templates/tier0/t0_16_mini_contact_book_with_custom.rs) · [tests](../tests/tier0/t0_16_mini_contact_book_with_custom.rs) · [solution](../solutions/tier0/t0_16_mini_contact_book_with_custom.rs) |
| `0.17` | [Append-Only Key-Value Log File](#t0-17-append-only-key-value-log-file) | fs::OpenOptions, BufWriter, ? error propagation across modules, and std::error::Error. | std only | [template](../templates/tier0/t0_17_append_only_key_value_log_file.rs) · [tests](../tests/tier0/t0_17_append_only_key_value_log_file.rs) · [solution](../solutions/tier0/t0_17_append_only_key_value_log_file.rs) |
| `0.18` | [ASCII Plotter & Histogram Generator](#t0-18-ascii-plotter-histogram-generator) | Slice parameters &[f64], float comparison (.total_cmp), and writing into generic impl std::io::Write for unit testing. | std only | [template](../templates/tier0/t0_18_ascii_plotter_histogram_generator.rs) · [tests](../tests/tier0/t0_18_ascii_plotter_histogram_generator.rs) · [solution](../solutions/tier0/t0_18_ascii_plotter_histogram_generator.rs) |
| `0.19` | [Multi-Threaded File Line Counter](#t0-19-multi-threaded-file-line-counter) | std::thread::spawn, move closures, std::sync::mpsc channels, and joining JoinHandle s cleanly. | std only | [template](../templates/tier0/t0_19_multi_threaded_file_line_counter.rs) · [tests](../tests/tier0/t0_19_multi_threaded_file_line_counter.rs) · [solution](../solutions/tier0/t0_19_multi_threaded_file_line_counter.rs) |
| `0.20` | [Mini HTTP Status Checker & Link Validator](#t0-20-mini-http-status-checker-link) | std::net::TcpStream, read/write timeouts, splitting core logic into src/lib.rs with a thin src/main.rs. | std::net | [template](../templates/tier0/t0_20_mini_http_status_checker_link.rs) · [tests](../tests/tier0/t0_20_mini_http_status_checker_link.rs) · [solution](../solutions/tier0/t0_20_mini_http_status_checker_link.rs) |

<a id="t0-01-interactive-cli-unit-base"></a>

## 0.01 — Interactive CLI Unit & Base Converter

**ID:** `t0_01_interactive_cli_unit_base` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Convert temperatures, distances, and number bases (binary, hex, decimal) in an interactive terminal loop with clean input validation.

- **Core Concepts:** Scalar types, shadowing, std::io::stdin,.trim().parse(), and exhaustive match.
- **Stretch:** accept one-shot arguments directly from the command line (convert 100 c f).
- **Architecture:** Keep unit enums (`TempUnit`, `DistanceUnit`, `Base`), `ConvertError`, and pure conversion/dispatch functions (`convert_temp`, `convert_distance`, `convert_base`, `eval_command`) in `src/lib.rs`. Put the interactive stdin loop and optional one-shot `std::env::args` handling in a thin `src/main.rs` that delegates each line to `eval_command`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_01_interactive_cli_unit_base.rs`](../templates/tier0/t0_01_interactive_cli_unit_base.rs) · [`tests/tier0/t0_01_interactive_cli_unit_base.rs`](../tests/tier0/t0_01_interactive_cli_unit_base.rs) · [`solutions/tier0/t0_01_interactive_cli_unit_base.rs`](../solutions/tier0/t0_01_interactive_cli_unit_base.rs)

### Exercises

1. Core build: implement `convert_temp`, `convert_distance`, `convert_base`, and `eval_command` with exhaustive `match` handling.
2. Guided sub-exercise 1: add an interactive REPL in `src/main.rs` that trims stdin lines, prints errors cleanly, and exits on `quit` or EOF.
3. Guided sub-exercise 2: support unit aliases (`celsius`/`c`, `hex`/`x`) and reject mixed-category conversions like `10 c m`.
4. Stretch challenge: accept one-shot CLI arguments (`convert 100 c f`) and support negative temperatures and `0x`/`0b` prefixes.

### Progressive Hints

<details><summary>Hint 1</summary>

Normalize temperatures and distances through a single canonical unit (Celsius and meters) so you write 2×N match arms instead of N² pairwise formulas.

</details>
<details><summary>Hint 2</summary>

Use `u64::from_str_radix` to parse binary, octal, decimal, and hex strings, and format with `{:b}`, `{:o}`, `{value}`, and `{:x}`.

</details>
<details><summary>Hint 3</summary>

Match unit strings after `.to_ascii_lowercase()` and avoid `.unwrap()` on user input—map parse errors directly into `ConvertError`.

</details>

### References

- The Rust Programming Language, Ch. 3 (Data Types & Control Flow): https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html
- std::primitive::u64::from_str_radix: https://doc.rust-lang.org/std/primitive.u64.html#method.from_str_radix
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.01 && ./catalogue/project_grader/pgrade grade --project 0.01`

---

<a id="t0-02-number-guessing-bulls-and-cows"></a>

## 0.02 — Number Guessing & Bulls-and-Cows Game

**ID:** `t0_02_number_guessing_bulls_and_cows` | **Primary Stack:** `std (or rand)` | **Time Budget:** `1000 ms`

Generate a secret code and give structured feedback on exact vs. misplaced matches until the player solves it or runs out of turns.

- **Core Concepts:** std::cmp::Ordering, loop / break with return values, and mutability discipline.
- **Stretch:** track win/loss history in a local text file and support configurable difficulty.
- **Architecture:** Place `Score`, `GuessError`, `compare_guess`, `score_bulls_and_cows`, `generate_secret`, and `play_guesses` in `src/lib.rs`. Implement the interactive turn loop, difficulty selector, and optional score-file persistence in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_02_number_guessing_bulls_and_cows.rs`](../templates/tier0/t0_02_number_guessing_bulls_and_cows.rs) · [`tests/tier0/t0_02_number_guessing_bulls_and_cows.rs`](../tests/tier0/t0_02_number_guessing_bulls_and_cows.rs) · [`solutions/tier0/t0_02_number_guessing_bulls_and_cows.rs`](../solutions/tier0/t0_02_number_guessing_bulls_and_cows.rs)

### Exercises

1. Core build: implement `compare_guess`, `score_bulls_and_cows`, `generate_secret`, and `play_guesses` in pure `std`.
2. Guided sub-exercise 1: verify repeated-digit edge cases like secret `1123` vs. guess `0111` so digits are never double-counted.
3. Guided sub-exercise 2: wire a terminal game loop that prints `bulls`/`cows` after each guess and breaks with a win/loss summary.
4. Stretch challenge: persist win/loss history to a local text file and add selectable code lengths and turn limits.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `guess.cmp(&secret)` to return `std::cmp::Ordering` directly instead of nested `if`/`else` chains.

</details>
<details><summary>Hint 2</summary>

Score bulls in a first pass while counting unmatched digits in two `[usize; 10]` arrays; sum `secret_counts[d].min(guess_counts[d])` for cows.

</details>
<details><summary>Hint 3</summary>

Validate length and `is_ascii_digit()` before indexing `b - b'0'` so invalid input never underflows or panics.

</details>

### References

- The Rust Programming Language, Ch. 2 (Programming a Guessing Game): https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html
- std::cmp::Ordering: https://doc.rust-lang.org/std/cmp/enum.Ordering.html
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.02 && ./catalogue/project_grader/pgrade grade --project 0.02`

---

<a id="t0-03-word-frequency-text-stats-cli-mini"></a>

## 0.03 — Word Frequency & Text Stats CLI (mini-wc)

**ID:** `t0_03_word_frequency_text_stats_cli_mini` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Count lines, words, bytes, UTF-8 characters, and top-N most frequent words across one or more text files.

- **Core Concepts:** Owned String vs. borrowed &str, HashMap::entry().or_insert(), and sorting Vec<(&str, usize)>.
- **Stretch:** read from stdin when no file path is passed so it works in Unix pipes.
- **Architecture:** Define `TextStats`, `compute_stats`, `top_words`, and `merge_stats` in `src/lib.rs`. In `src/main.rs`, accept file paths from `std::env::args`, call `fs::read_to_string`, print per-file stats, and fall back to stdin when no paths are provided.
- **Starter / Tests / Reference:** [`templates/tier0/t0_03_word_frequency_text_stats_cli_mini.rs`](../templates/tier0/t0_03_word_frequency_text_stats_cli_mini.rs) · [`tests/tier0/t0_03_word_frequency_text_stats_cli_mini.rs`](../tests/tier0/t0_03_word_frequency_text_stats_cli_mini.rs) · [`solutions/tier0/t0_03_word_frequency_text_stats_cli_mini.rs`](../solutions/tier0/t0_03_word_frequency_text_stats_cli_mini.rs)

### Exercises

1. Core build: implement `compute_stats`, `top_words`, and `merge_stats` handling multibyte UTF-8 text accurately.
2. Guided sub-exercise 1: add punctuation trimming via `trim_matches(|c: char| !c.is_alphanumeric())` and skip empty tokens.
3. Guided sub-exercise 2: accept multiple file paths in `src/main.rs` and print a merged grand total line.
4. Stretch challenge: read from `std::io::stdin().lock()` when no file paths are passed so the tool works in Unix pipes.

### Progressive Hints

<details><summary>Hint 1</summary>

Remember that `str::len()` returns UTF-8 byte length while `str::chars().count()` counts Unicode scalar values.

</details>
<details><summary>Hint 2</summary>

Use `HashMap::entry(key).or_insert(0)` to count normalized words in one pass without double lookups.

</details>
<details><summary>Hint 3</summary>

Sort frequency pairs with `b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))` so ties are deterministic.

</details>

### References

- std::collections::HashMap::entry: https://doc.rust-lang.org/std/collections/hash_map/struct.HashMap.html#method.entry
- The Rust Programming Language, Ch. 8 (Strings & Hash Maps): https://doc.rust-lang.org/book/ch08-03-hash-maps.html
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.03 && ./catalogue/project_grader/pgrade grade --project 0.03`

---

<a id="t0-04-command-line-todo-manager-flat"></a>

## 0.04 — Command-Line Todo Manager (Flat File)

**ID:** `t0_04_command_line_todo_manager_flat` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Add, list, complete, and remove tasks persisted in a plain-text file on disk.

- **Core Concepts:** Defining struct and enum, Vec<Task>, std::env::args, and basic file read/write.
- **Stretch:** add priority tags, due dates, and filtered views (todo list -- pending).
- **Architecture:** House `Status`, `Task`, `TodoList`, and `TodoError` along with `serialize`/`deserialize` in `src/lib.rs`. Parse subcommands (`add`, `list`, `done`, `rm`) from `std::env::args` and load/save the flat file on disk in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_04_command_line_todo_manager_flat.rs`](../templates/tier0/t0_04_command_line_todo_manager_flat.rs) · [`tests/tier0/t0_04_command_line_todo_manager_flat.rs`](../tests/tier0/t0_04_command_line_todo_manager_flat.rs) · [`solutions/tier0/t0_04_command_line_todo_manager_flat.rs`](../solutions/tier0/t0_04_command_line_todo_manager_flat.rs)

### Exercises

1. Core build: implement `TodoList::{new, add, complete, remove, list, serialize, deserialize}` with full error handling.
2. Guided sub-exercise 1: verify `serialize` -> `deserialize` round-trips preserve IDs, statuses, and `next_id`.
3. Guided sub-exercise 2: connect `src/main.rs` subcommands (`todo add`, `todo list`, `todo done <id>`, `todo rm <id>`) to a file path.
4. Stretch challenge: add priority tags, due dates, and filtered views like `todo list --pending`.

### Progressive Hints

<details><summary>Hint 1</summary>

Store `next_id` on `TodoList` and bump it past `max(id)` during `deserialize` so removed IDs are not reused.

</details>
<details><summary>Hint 2</summary>

Use `line.splitn(3, '\t')` when parsing `<id>\t<0|1>\t<title>` so tabs or spaces in titles are handled predictably.

</details>
<details><summary>Hint 3</summary>

Sanitize `\t`, `\n`, and `\r` in `add` so a single task cannot corrupt the line-oriented file format.

</details>

### References

- std::env::args: https://doc.rust-lang.org/std/env/fn.args.html
- std::fs::read_to_string & write: https://doc.rust-lang.org/std/fs/index.html
- projects/README.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.04 && ./catalogue/project_grader/pgrade grade --project 0.04`

---

<a id="t0-05-caesar-vigen-re-rot13-cipher-tool"></a>

## 0.05 — Caesar, Vigenère & ROT13 Cipher Tool

**ID:** `t0_05_caesar_vigen_re_rot13_cipher_tool` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Encrypt and decrypt text files using classical substitution ciphers while preserving punctuation and casing.

- **Core Concepts:** Safe UTF-8 char iteration vs. raw ASCII byte math,.chars().map().collect(), and Result.
- **Stretch:** implement a frequency-analysis breaker that guesses the Caesar shift automatically.
- **Architecture:** Keep `CipherError`, `caesar`, `rot13`, and `vigenere` in `src/lib.rs` with zero I/O dependencies. Wrap file reading/writing and CLI flags (`--caesar`, `--rot13`, `--vigenere`, `--decrypt`) in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs`](../templates/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs) · [`tests/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs`](../tests/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs) · [`solutions/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs`](../solutions/tier0/t0_05_caesar_vigen_re_rot13_cipher_tool.rs)

### Exercises

1. Core build: implement `caesar`, `rot13`, and `vigenere` preserving case, punctuation, and non-ASCII UTF-8 characters.
2. Guided sub-exercise 1: validate Vigenère keys up front, returning `EmptyKey` or `InvalidKeyChar` before processing text.
3. Guided sub-exercise 2: wire `src/main.rs` to transform either a file path or stdin and write to stdout.
4. Stretch challenge: build an automatic Caesar breaker using English letter frequency chi-squared scoring.

### Progressive Hints

<details><summary>Hint 1</summary>

Iterate with `.chars()` instead of raw byte indexing so multi-byte UTF-8 characters pass through untouched.

</details>
<details><summary>Hint 2</summary>

Use `i32::rem_euclid(26)` rather than `% 26` so negative decryption shifts wrap cleanly into `0..26`.

</details>
<details><summary>Hint 3</summary>

Advance the Vigenère key index only when encrypting/decrypting an ASCII letter, not on spaces or punctuation.

</details>

### References

- std::primitive::i32::rem_euclid: https://doc.rust-lang.org/std/primitive.i32.html#method.rem_euclid
- std::char::is_ascii_alphabetic: https://doc.rust-lang.org/std/primitive.char.html#method.is_ascii_alphabetic
- RUST_REFERENCES.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.05 && ./catalogue/project_grader/pgrade grade --project 0.05`

---

<a id="t0-06-markdown-link-extractor-plaintext"></a>

## 0.06 — Markdown Link Extractor & Plaintext Stripper

**ID:** `t0_06_markdown_link_extractor_plaintext` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Scan Markdown files to list all `[label](url)` links and headings, or output a stripped plaintext summary.

- **Core Concepts:** Safe &str slicing, Option combinators (.and_then,.unwrap_or), and borrowing without unnecessary.clone().
- **Stretch:** detect duplicate URLs and broken local relative file links.
- **Architecture:** Export borrowed-slice types `Link<'a>` and `Heading<'a>` alongside `extract_links`, `extract_headings`, and `strip_to_plaintext` in `src/lib.rs`. Put directory/file traversal and CLI output formatting (`--links`, `--headings`, `--plain`) in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_06_markdown_link_extractor_plaintext.rs`](../templates/tier0/t0_06_markdown_link_extractor_plaintext.rs) · [`tests/tier0/t0_06_markdown_link_extractor_plaintext.rs`](../tests/tier0/t0_06_markdown_link_extractor_plaintext.rs) · [`solutions/tier0/t0_06_markdown_link_extractor_plaintext.rs`](../solutions/tier0/t0_06_markdown_link_extractor_plaintext.rs)

### Exercises

1. Core build: implement `extract_links` (skipping `![image](...)`), `extract_headings`, and `strip_to_plaintext`.
2. Guided sub-exercise 1: handle malformed markdown (`[unclosed`, `[ok](`, empty URLs) without panicking on slice bounds.
3. Guided sub-exercise 2: skip image syntax while keeping normal inline links immediately following punctuation.
4. Stretch challenge: detect duplicate URLs and check whether local relative file links exist on disk.

### Progressive Hints

<details><summary>Hint 1</summary>

Tie output lifetimes directly to the input `&'a str` so `extract_links` and `extract_headings` never clone link text or URLs.

</details>
<details><summary>Hint 2</summary>

Watch for nested `[` inside an unclosed bracket span—advance past the inner `[` so later valid links still match.

</details>
<details><summary>Hint 3</summary>

Check `bytes().take_while(|&b| b == b'#')` and require a trailing space to distinguish ATX headings from `#hashtags`.

</details>

### References

- The Rust Programming Language, Ch. 4.3 (Slices): https://doc.rust-lang.org/book/ch04-03-slices.html
- CommonMark Spec (Links & ATX Headings): https://spec.commonmark.org/0.31.2/
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.06 && ./catalogue/project_grader/pgrade grade --project 0.06`

---

<a id="t0-07-simple-calculator-rpn-evaluator"></a>

## 0.07 — Simple Calculator & RPN Evaluator

**ID:** `t0_07_simple_calculator_rpn_evaluator` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Evaluate Reverse Polish Notation expressions (e.g., 3 4 + 2 *) and report clear syntax or divide- by-zero errors.

- **Core Concepts:** Using Vec<f64> as a stack, enum Token, implementing FromStr, and returning a custom Result<f64, CalcError>.
- **Stretch:** add a Shunting-Yard converter so standard infix expressions with parentheses work too.
- **Architecture:** Place `Token`, `CalcError`, `impl FromStr for Token`, and `eval_rpn` in `src/lib.rs`. Build a small REPL or argument-based evaluator in `src/main.rs` that prints formatted `f64` results or `CalcError` diagnostics.
- **Starter / Tests / Reference:** [`templates/tier0/t0_07_simple_calculator_rpn_evaluator.rs`](../templates/tier0/t0_07_simple_calculator_rpn_evaluator.rs) · [`tests/tier0/t0_07_simple_calculator_rpn_evaluator.rs`](../tests/tier0/t0_07_simple_calculator_rpn_evaluator.rs) · [`solutions/tier0/t0_07_simple_calculator_rpn_evaluator.rs`](../solutions/tier0/t0_07_simple_calculator_rpn_evaluator.rs)

### Exercises

1. Core build: implement `FromStr for Token` and `eval_rpn` returning `Result<f64, CalcError>`.
2. Guided sub-exercise 1: verify empty expressions, stack underflow (`3 +`), leftover operands (`3 4 5 +`), and divide-by-zero.
3. Guided sub-exercise 2: implement `fmt::Display` for `CalcError` so `src/main.rs` prints user-friendly messages.
4. Stretch challenge: add a Shunting-Yard converter to support infix expressions with precedence and parentheses.

### Progressive Hints

<details><summary>Hint 1</summary>

Model operators and numbers with `enum Token` and implement `std::str::FromStr` so parsing stays decoupled from evaluation.

</details>
<details><summary>Hint 2</summary>

Pop `rhs` before `lhs` for non-commutative operators (`-` and `/`)—getting the order backwards is the classic RPN bug.

</details>
<details><summary>Hint 3</summary>

Check `rhs == 0.0` explicitly (since IEEE 754 float division yields `inf`) and reject `NaN`/`inf` tokens.

</details>

### References

- std::str::FromStr: https://doc.rust-lang.org/std/str/trait.FromStr.html
- The Rust Programming Language, Ch. 9 (Error Handling): https://doc.rust-lang.org/book/ch09-00-error-handling.html
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.07 && ./catalogue/project_grader/pgrade grade --project 0.07`

---

<a id="t0-08-terminal-wordle-hangman-clone"></a>

## 0.08 — Terminal Wordle / Hangman Clone

**ID:** `t0_08_terminal_wordle_hangman_clone` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Build a playable word-guessing game with colored terminal feedback, remaining-letter tracking, and win-streak counters.

- **Core Concepts:** Fixed-size arrays, HashSet<char>, encapsulating game state in a struct, and implementing fmt::Display.
- **Stretch:** add ANSI color codes and a hard-mode validator.
- **Architecture:** Define `CellState`, `GameStatus`, `WordleError`, `evaluate_guess`, and `WordleGame` (with `fmt::Display`) in `src/lib.rs`. Keep word-list loading, win-streak tracking, and ANSI color rendering in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_08_terminal_wordle_hangman_clone.rs`](../templates/tier0/t0_08_terminal_wordle_hangman_clone.rs) · [`tests/tier0/t0_08_terminal_wordle_hangman_clone.rs`](../tests/tier0/t0_08_terminal_wordle_hangman_clone.rs) · [`solutions/tier0/t0_08_terminal_wordle_hangman_clone.rs`](../solutions/tier0/t0_08_terminal_wordle_hangman_clone.rs)

### Exercises

1. Core build: implement `evaluate_guess`, `WordleGame::{new, submit, status, attempts_used, eliminated_letters}`, and `Display`.
2. Guided sub-exercise 1: write tests specifically targeting duplicate letters in both secret and guess.
3. Guided sub-exercise 2: enforce `GameStatus` transitions so extra guesses after winning or losing return `Err(GameOver)`.
4. Stretch challenge: add ANSI color codes for terminal rendering and a hard-mode validator requiring revealed hints to be reused.

### Progressive Hints

<details><summary>Hint 1</summary>

Use a two-pass algorithm: mark exact `Correct` matches first, then match remaining `Present` letters without reusing secret slots.

</details>
<details><summary>Hint 2</summary>

Fixed-size arrays `[char; 5]` and `[CellState; 5]` avoid heap allocations per guess and make bounds explicit.

</details>
<details><summary>Hint 3</summary>

Only insert a letter into `eliminated` if it does not appear anywhere in `secret` (avoid hiding a letter guessed twice).

</details>

### References

- std::fmt::Display: https://doc.rust-lang.org/std/fmt/trait.Display.html
- std::collections::HashSet: https://doc.rust-lang.org/std/collections/struct.HashSet.html
- interview/EXERCISES.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.08 && ./catalogue/project_grader/pgrade grade --project 0.08`

---

<a id="t0-09-personal-expense-tracker-csv"></a>

## 0.09 — Personal Expense Tracker & CSV Summarizer

**ID:** `t0_09_personal_expense_tracker_csv` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Ingest simple CSV expense logs and print monthly totals, category breakdowns, and top spending days.

- **Core Concepts:** Struct methods (impl), grouping with HashMap, and functional iterator pipelines (.filter(),.map(),.fold()).
- **Stretch:** add budget threshold alerts and export a formatted summary report.
- **Architecture:** Keep `Expense`, `ExpenseError`, `parse_csv`, `monthly_totals`, `category_totals`, and `top_spending_days` in `src/lib.rs`. In `src/main.rs`, read the CSV file path from arguments and render formatted tables for each report.
- **Starter / Tests / Reference:** [`templates/tier0/t0_09_personal_expense_tracker_csv.rs`](../templates/tier0/t0_09_personal_expense_tracker_csv.rs) · [`tests/tier0/t0_09_personal_expense_tracker_csv.rs`](../tests/tier0/t0_09_personal_expense_tracker_csv.rs) · [`solutions/tier0/t0_09_personal_expense_tracker_csv.rs`](../solutions/tier0/t0_09_personal_expense_tracker_csv.rs)

### Exercises

1. Core build: implement `parse_csv` (with optional header and empty note) and exact decimal-to-cents parsing.
2. Guided sub-exercise 1: implement `monthly_totals`, `category_totals`, and `top_spending_days` using iterator/map pipelines.
3. Guided sub-exercise 2: reject malformed rows and amounts with more than two fractional digits cleanly.
4. Stretch challenge: add per-category budget threshold alerts and export a formatted Markdown or text summary report.

### Progressive Hints

<details><summary>Hint 1</summary>

Represent money in integer cents (`i64`) instead of `f64` to avoid floating-point rounding drift across sums.

</details>
<details><summary>Hint 2</summary>

Use `BTreeMap` for monthly and category totals so iteration order is naturally sorted for reports and tests.

</details>
<details><summary>Hint 3</summary>

Break ties in `top_spending_days` by date ascending so output is deterministic across runs.

</details>

### References

- std::collections::BTreeMap: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html
- The Rust Programming Language, Ch. 13.2 (Iterators): https://doc.rust-lang.org/book/ch13-02-iterators.html
- RUST_REFERENCES.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.09 && ./catalogue/project_grader/pgrade grade --project 0.09`

---

<a id="t0-10-recursive-directory-tree-disk"></a>

## 0.10 — Recursive Directory Tree & Disk Usage CLI (mini-tree)

**ID:** `t0_10_recursive_directory_tree_disk` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Print an indented ASCII directory tree with file counts and human-readable byte sizes, similar to tree + du.

- **Core Concepts:** std::path::{Path, PathBuf}, std::fs::read_dir, recursion, and skipping unreadable entries gracefully.
- **Stretch:** add --max-depth and ignore hidden/dot directories via flags.
- **Architecture:** Put `TreeSummary`, `format_bytes`, and `scan_tree` in `src/lib.rs` so traversal logic is directly testable on temporary directories. Keep CLI flag parsing (`--max-depth`, `--no-hidden`) and stdout printing in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_10_recursive_directory_tree_disk.rs`](../templates/tier0/t0_10_recursive_directory_tree_disk.rs) · [`tests/tier0/t0_10_recursive_directory_tree_disk.rs`](../tests/tier0/t0_10_recursive_directory_tree_disk.rs) · [`solutions/tier0/t0_10_recursive_directory_tree_disk.rs`](../solutions/tier0/t0_10_recursive_directory_tree_disk.rs)

### Exercises

1. Core build: implement `format_bytes` and recursive `scan_tree` with accurate file/dir counts and byte totals.
2. Guided sub-exercise 1: build the tree indentation prefix with `│   ` for intermediate siblings and `    ` after the last entry.
3. Guided sub-exercise 2: enforce `max_depth` relative to `root` without dropping entries at the boundary.
4. Stretch challenge: add CLI flags to ignore hidden dotfiles and display cumulative directory sizes.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `fs::symlink_metadata` instead of `fs::metadata` to avoid infinite recursion cycles caused by directory symlinks.

</details>
<details><summary>Hint 2</summary>

Sort directory entries by `file_name()` before rendering so tree connectors (`├──` / `└──`) are deterministic.

</details>
<details><summary>Hint 3</summary>

Skip unreadable subdirectories gracefully instead of aborting the whole walk on a single permission error.

</details>

### References

- std::fs::read_dir: https://doc.rust-lang.org/std/fs/fn.read_dir.html
- std::path::Path: https://doc.rust-lang.org/std/path/struct.Path.html
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.10 && ./catalogue/project_grader/pgrade grade --project 0.10`

---

<a id="t0-11-pomodoro-timer-stopwatch-cli"></a>

## 0.11 — Pomodoro Timer & Stopwatch CLI

**ID:** `t0_11_pomodoro_timer_stopwatch_cli` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Run configurable work/break countdowns in the terminal with live in-place updates and session logging.

- **Core Concepts:** Monotonic std::time::Instant, Duration arithmetic, std::thread::sleep, and flushing stdout.
- **Stretch:** log completed sessions to a CSV file and print daily focus streaks.
- **Architecture:** Define `Phase`, `Pomodoro`, `Stopwatch`, and `format_duration` in `src/lib.rs` using pure `Duration` transitions. In `src/main.rs`, drive `tick()` in a loop using `std::time::Instant`, `std::thread::sleep`, and `stdout.flush()` for in-place `\r` countdown updates.
- **Starter / Tests / Reference:** [`templates/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs`](../templates/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs) · [`tests/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs`](../tests/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs) · [`solutions/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs`](../solutions/tier0/t0_11_pomodoro_timer_stopwatch_cli.rs)

### Exercises

1. Core build: implement `format_duration`, `Pomodoro`, and `Stopwatch` using `std::time::Duration`.
2. Guided sub-exercise 1: test multi-phase jumps and transitions from `Work` -> `ShortBreak` -> `Work` -> `LongBreak`.
3. Guided sub-exercise 2: write a terminal countdown loop in `src/main.rs` driven by monotonic `Instant::now()` rather than naive sleep counting.
4. Stretch challenge: append completed focus sessions to a CSV log and compute daily focus streaks.

### Progressive Hints

<details><summary>Hint 1</summary>

Separate time progression (`tick(elapsed: Duration)`) from wall-clock sleeping so all phase transitions are testable in milliseconds.

</details>
<details><summary>Hint 2</summary>

Loop inside `tick` with `while elapsed >= self.remaining` so large elapsed jumps cross multiple phases accurately.

</details>
<details><summary>Hint 3</summary>

Guard against `cycles_before_long == 0` and use `saturating_sub` to prevent `Duration` underflow panics.

</details>

### References

- std::time::Instant & Duration: https://doc.rust-lang.org/std/time/index.html
- std::io::Write::flush: https://doc.rust-lang.org/std/io/trait.Write.html#tymethod.flush
- RUST_REFERENCES.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.11 && ./catalogue/project_grader/pgrade grade --project 0.11`

---

<a id="t0-12-conway-s-game-of-life-terminal"></a>

## 0.12 — Conway's Game of Life (Terminal Grid)

**ID:** `t0_12_conway_s_game_of_life_terminal` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Simulate cellular automata generations in the terminal using a toroidal wrapping grid and preset patterns (glider, pulsar).

- **Core Concepts:** Indexing a 2D grid inside a flat Vec<bool>, swapping front/back buffers with std::mem::swap, and wrapping arithmetic.
- **Stretch:** load initial boards from.rle or plain-text pattern files.
- **Architecture:** Place `Grid` (with double-buffered `cells` and `scratch` `Vec<bool>`s) in `src/lib.rs`. Drive the interactive frame loop, ANSI screen clear, tick delay, and pattern presets in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_12_conway_s_game_of_life_terminal.rs`](../templates/tier0/t0_12_conway_s_game_of_life_terminal.rs) · [`tests/tier0/t0_12_conway_s_game_of_life_terminal.rs`](../tests/tier0/t0_12_conway_s_game_of_life_terminal.rs) · [`solutions/tier0/t0_12_conway_s_game_of_life_terminal.rs`](../solutions/tier0/t0_12_conway_s_game_of_life_terminal.rs)

### Exercises

1. Core build: implement `Grid` with toroidal indexing, `live_neighbors`, `step`, `place_glider`, and `render`.
2. Guided sub-exercise 1: verify classic patterns—a block still life, a period-2 blinker, and a glider wrapping around the grid.
3. Guided sub-exercise 2: add preset constructors for a toad, beacon, or pulsar pattern.
4. Stretch challenge: parse initial boards from `.rle` or plain-text pattern files passed on the command line.

### Progressive Hints

<details><summary>Hint 1</summary>

Flatten 2D coordinates `(x, y)` into `y * width + x` for contiguous, cache-friendly memory layout.

</details>
<details><summary>Hint 2</summary>

Offset toroidal neighbor lookups by `[width - 1, 0, 1]` and `[height - 1, 0, 1]` modulo dimensions to avoid signed underflow.

</details>
<details><summary>Hint 3</summary>

Write next-generation states into `scratch` and swap buffers with `std::mem::swap` so there are zero per-step allocations.

</details>

### References

- std::mem::swap: https://doc.rust-lang.org/std/mem/fn.swap.html
- Conway's Game of Life (LifeWiki): https://conwaylife.com/wiki/Conway%27s_Game_of_Life
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.12 && ./catalogue/project_grader/pgrade grade --project 0.12`

---

<a id="t0-13-spaced-repetition-flashcard"></a>

## 0.13 — Spaced-Repetition Flashcard Quizzer

**ID:** `t0_13_spaced_repetition_flashcard` | **Primary Stack:** `serde, serde_json` | **Time Budget:** `1000 ms`

Load decks of flashcards from JSON, quiz the user, and reschedule cards based on recall confidence.

- **Core Concepts:** Organizing code across mod files, deriving Serialize / Deserialize, and working with SystemTime.
- **Stretch:** support multiple decks and Leitner-box review intervals.
- **Architecture:** Place `Quality`, `Flashcard`, `due_cards`, `encode_deck`, and `decode_deck` in `src/lib.rs`. In `src/main.rs`, split quiz I/O and deck file management into submodules and optionally swap the line format for `serde`/`serde_json`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_13_spaced_repetition_flashcard.rs`](../templates/tier0/t0_13_spaced_repetition_flashcard.rs) · [`tests/tier0/t0_13_spaced_repetition_flashcard.rs`](../tests/tier0/t0_13_spaced_repetition_flashcard.rs) · [`solutions/tier0/t0_13_spaced_repetition_flashcard.rs`](../solutions/tier0/t0_13_spaced_repetition_flashcard.rs)

### Exercises

1. Core build: implement `Flashcard::{new, review, is_due}`, `due_cards`, `encode_deck`, and `decode_deck`.
2. Guided sub-exercise 1: test interval growth across `Good` and `Easy` streaks and full reset on `Again`.
3. Guided sub-exercise 2: build an interactive quiz loop in `src/main.rs` reading today's day from `SystemTime::now()`.
4. Stretch challenge: support multiple named decks and add a `serde_json` import/export adapter in a Cargo project.

### Progressive Hints

<details><summary>Hint 1</summary>

Keep scheduling math driven by an explicit `today: u64` day index so review intervals are completely deterministic to test.

</details>
<details><summary>Hint 2</summary>

Clamp `ease_factor` to a sensible floor (such as `1.3`) so repeated `Again`/`Hard` ratings never collapse intervals to zero.

</details>
<details><summary>Hint 3</summary>

Escape delimiters (`\`, `|`, `\n`) consistently when serializing arbitrary card text, and unescape in a single forward char pass.

</details>

### References

- std::time::SystemTime: https://doc.rust-lang.org/std/time/struct.SystemTime.html
- SM-2 Algorithm Overview: https://www.supermemo.com/en/blog/application-of-a-computer-to-improve-the-results-obtained-in-working-with-the-supermemo-method
- The Rust Programming Language, Ch. 7 (Packages, Crates, and Modules): https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html

**Try it:** `./catalogue/project_grader/pgrade init --project 0.13 && ./catalogue/project_grader/pgrade grade --project 0.13`

---

<a id="t0-14-duplicate-file-finder"></a>

## 0.14 — Duplicate File Finder

**ID:** `t0_14_duplicate_file_finder` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Scan a directory tree to find byte-identical files by grouping by size first and comparing buffered content only on collisions.

- **Core Concepts:** Multi-stage filtering with HashMap<u64, Vec<PathBuf>>, BufReader fixed-buffer reads, and io::Read.
- **Stretch:** compare files using a streaming hash (FNV-1a or SHA-256) and offer a dry-run delete mode.
- **Architecture:** Keep `files_equal` and `find_duplicates` in `src/lib.rs` using `HashMap<u64, Vec<PathBuf>>` and `BufReader`. Add CLI reporting, wasted-byte totals, and optional dry-run deletion confirmation in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_14_duplicate_file_finder.rs`](../templates/tier0/t0_14_duplicate_file_finder.rs) · [`tests/tier0/t0_14_duplicate_file_finder.rs`](../tests/tier0/t0_14_duplicate_file_finder.rs) · [`solutions/tier0/t0_14_duplicate_file_finder.rs`](../solutions/tier0/t0_14_duplicate_file_finder.rs)

### Exercises

1. Core build: implement `files_equal` and `find_duplicates` returning sorted duplicate groups.
2. Guided sub-exercise 1: verify empty files, same-size differing files, and nested directories are grouped correctly.
3. Guided sub-exercise 2: print reclaimable disk space per group from `src/main.rs`.
4. Stretch challenge: insert a fast streaming hash stage (e.g. FNV-1a) before full byte comparison and add a `--dry-run` delete mode.

### Progressive Hints

<details><summary>Hint 1</summary>

Filter by exact file byte size before opening any file—unique sizes can never be duplicates.

</details>
<details><summary>Hint 2</summary>

Compare candidates in fixed-size stack buffers (e.g. `[0u8; 8192]`) via `BufReader` so large files never blow up RAM.

</details>
<details><summary>Hint 3</summary>

Handle same-size collisions carefully by subgrouping candidates so three identical files land in one group and a distinct same-size file stays out.

</details>

### References

- std::io::BufReader: https://doc.rust-lang.org/std/io/struct.BufReader.html
- std::io::Read::read: https://doc.rust-lang.org/std/io/trait.Read.html#tymethod.read
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.14 && ./catalogue/project_grader/pgrade grade --project 0.14`

---

<a id="t0-15-generic-stack-queue-ring-buffer"></a>

## 0.15 — Generic Stack, Queue & Ring Buffer Library

**ID:** `t0_15_generic_stack_queue_ring_buffer` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Implement clean, tested generic collection types from scratch as a library crate with idiomatic Rust APIs.

- **Core Concepts:** Type parameters <T>, trait bounds (Debug, Default, PartialEq), IntoIterator, and #[cfg(test)] unit tests.
- **Stretch:** write rustdoc examples (cargo test --doc) that double as API documentation.
- **Architecture:** Expose `Stack<T>`, `Queue<T>`, `RingBuffer<T>`, and `RingBufferIntoIter<T>` directly from `src/lib.rs` as a reusable pure-`std` library crate. Add doc-tests and comprehensive unit tests alongside each collection.
- **Starter / Tests / Reference:** [`templates/tier0/t0_15_generic_stack_queue_ring_buffer.rs`](../templates/tier0/t0_15_generic_stack_queue_ring_buffer.rs) · [`tests/tier0/t0_15_generic_stack_queue_ring_buffer.rs`](../tests/tier0/t0_15_generic_stack_queue_ring_buffer.rs) · [`solutions/tier0/t0_15_generic_stack_queue_ring_buffer.rs`](../solutions/tier0/t0_15_generic_stack_queue_ring_buffer.rs)

### Exercises

1. Core build: implement `Stack<T>`, two-stack `Queue<T>`, and fixed-capacity `RingBuffer<T>` with `IntoIterator`.
2. Guided sub-exercise 1: implement `Default` manually on `Stack<T>` and `Queue<T>` so `T` does not need a `Default` bound.
3. Guided sub-exercise 2: verify `RingBuffer<T>` wraparound, full-buffer rejection (`Err(value)`), and zero-capacity behavior.
4. Stretch challenge: add `Iter<'_, T>` borrowing iteration and rustdoc examples runnable with `cargo test --doc`.

### Progressive Hints

<details><summary>Hint 1</summary>

Implement `Queue<T>` with two `Vec<T>`s (`front` and `back`) for amortized O(1) `enqueue` and `dequeue` instead of O(n) `Vec::remove(0)`.

</details>
<details><summary>Hint 2</summary>

For `RingBuffer<T>`, store `Vec<Option<T>>` and use `.take()` on `pop` so non-`Copy` types move out cleanly without `unsafe`.

</details>
<details><summary>Hint 3</summary>

Guard `push` against `capacity == 0` before computing `(tail + 1) % self.buf.len()` to avoid division by zero.

</details>

### References

- std::iter::IntoIterator: https://doc.rust-lang.org/std/iter/trait.IntoIterator.html
- The Rust Programming Language, Ch. 10.1 (Generic Data Types): https://doc.rust-lang.org/book/ch10-01-syntax.html
- interview/EXERCISES.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.15 && ./catalogue/project_grader/pgrade grade --project 0.15`

---

<a id="t0-16-mini-contact-book-with-custom"></a>

## 0.16 — Mini Contact Book with Custom Search Traits

**ID:** `t0_16_mini_contact_book_with_custom` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Store contacts and search or sort them using pluggable filter predicates and formatting traits.

- **Core Concepts:** Defining custom traits, passing closures (impl Fn(&Contact) -> bool), and contrasting static generics vs. &dyn Trait.
- **Stretch:** add fuzzy substring matching and JSON import/export.
- **Architecture:** Place `Contact`, the `Matcher` trait, concrete matchers (`TagMatcher`, `DomainMatcher`), and `ContactBook` in `src/lib.rs`. Wire interactive add/list/search commands and persistence in `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_16_mini_contact_book_with_custom.rs`](../templates/tier0/t0_16_mini_contact_book_with_custom.rs) · [`tests/tier0/t0_16_mini_contact_book_with_custom.rs`](../tests/tier0/t0_16_mini_contact_book_with_custom.rs) · [`solutions/tier0/t0_16_mini_contact_book_with_custom.rs`](../solutions/tier0/t0_16_mini_contact_book_with_custom.rs)

### Exercises

1. Core build: implement `Matcher`, `TagMatcher`, `DomainMatcher`, and `ContactBook` search/sort methods.
2. Guided sub-exercise 1: build a `Vec<Box<dyn Matcher>>` combinator that requires all matchers to match a contact.
3. Guided sub-exercise 2: compare `filter` with a capturing closure against a named `Matcher` struct for ergonomics.
4. Stretch challenge: add fuzzy substring matching and JSON import/export for contact backups.

### Progressive Hints

<details><summary>Hint 1</summary>

Expose both `search_with(&self, matcher: &dyn Matcher)` and `filter(&self, pred: impl Fn(&Contact) -> bool)` to compare dynamic vs. static dispatch side by side.

</details>
<details><summary>Hint 2</summary>

Keep `Matcher` object-safe (no generic methods, no `Self: Sized` return types) so `&dyn Matcher` compiles cleanly.

</details>
<details><summary>Hint 3</summary>

Use `rsplit_once('@')` in `DomainMatcher` to handle email addresses cleanly without panicking on missing `@`.

</details>

### References

- The Rust Programming Language, Ch. 17.2 (Trait Objects): https://doc.rust-lang.org/book/ch17-02-trait-objects.html
- The Rust Programming Language, Ch. 13.1 (Closures): https://doc.rust-lang.org/book/ch13-01-closures.html
- interview/QUESTIONS.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.16 && ./catalogue/project_grader/pgrade grade --project 0.16`

---

<a id="t0-17-append-only-key-value-log-file"></a>

## 0.17 — Append-Only Key-Value Log File

**ID:** `t0_17_append_only_key_value_log_file` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Build a tiny persistent key-value store that appends SET / DEL records to a file and replays the log on startup.

- **Core Concepts:** fs::OpenOptions, BufWriter, ? error propagation across modules, and std::error::Error.
- **Stretch:** add a compact command that rewrites the log with only the latest live keys.
- **Architecture:** House `KvLog` and record escaping helpers in `src/lib.rs`, exposing `open`, `get`, `set`, `remove`, and `compact`. Wrap `set`/`get`/`del`/`compact` subcommands in `src/main.rs` using `?` error propagation.
- **Starter / Tests / Reference:** [`templates/tier0/t0_17_append_only_key_value_log_file.rs`](../templates/tier0/t0_17_append_only_key_value_log_file.rs) · [`tests/tier0/t0_17_append_only_key_value_log_file.rs`](../tests/tier0/t0_17_append_only_key_value_log_file.rs) · [`solutions/tier0/t0_17_append_only_key_value_log_file.rs`](../solutions/tier0/t0_17_append_only_key_value_log_file.rs)

### Exercises

1. Core build: implement `KvLog::{open, get, set, remove, len, is_empty, compact}` with `io::Result` propagation.
2. Guided sub-exercise 1: verify overwritten and deleted keys replay identically across close and reopen.
3. Guided sub-exercise 2: confirm `compact()` shrinks the on-disk file size while keeping live keys intact.
4. Stretch challenge: replace line-delimited records with length-prefixed binary frames and add a CRC checksum per entry.

### Progressive Hints

<details><summary>Hint 1</summary>

Replay log records sequentially with `BufReader::lines()` in `open` so later `SET` and `DEL` entries overwrite earlier state.

</details>
<details><summary>Hint 2</summary>

Escape `\`, `\t`, and `\n` in both keys and values so arbitrary strings stay strictly one record per line.

</details>
<details><summary>Hint 3</summary>

Write compacted output to a sibling temporary file, flush it, and atomically `fs::rename` it over the original log.

</details>

### References

- std::fs::OpenOptions: https://doc.rust-lang.org/std/fs/struct.OpenOptions.html
- std::io::BufWriter: https://doc.rust-lang.org/std/io/struct.BufWriter.html
- Bitcask Log-Structured Storage Paper: https://riak.com/assets/bitcask-intro.pdf

**Try it:** `./catalogue/project_grader/pgrade init --project 0.17 && ./catalogue/project_grader/pgrade grade --project 0.17`

---

<a id="t0-18-ascii-plotter-histogram-generator"></a>

## 0.18 — ASCII Plotter & Histogram Generator

**ID:** `t0_18_ascii_plotter_histogram_generator` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Render bar charts, histograms, and simple sparklines directly in the terminal from numeric datasets.

- **Core Concepts:** Slice parameters &[f64], float comparison (.total_cmp), and writing into generic impl std::io::Write for unit testing.
- **Stretch:** support side-by-side multi-series bar charts and auto-scaled axes.
- **Architecture:** Keep `write_bar_chart`, `histogram_counts`, and `sparkline` in `src/lib.rs`. Parse numeric values from stdin or a CSV column in `src/main.rs` and pass `&mut io::stdout().lock()` directly into the generic writer.
- **Starter / Tests / Reference:** [`templates/tier0/t0_18_ascii_plotter_histogram_generator.rs`](../templates/tier0/t0_18_ascii_plotter_histogram_generator.rs) · [`tests/tier0/t0_18_ascii_plotter_histogram_generator.rs`](../tests/tier0/t0_18_ascii_plotter_histogram_generator.rs) · [`solutions/tier0/t0_18_ascii_plotter_histogram_generator.rs`](../solutions/tier0/t0_18_ascii_plotter_histogram_generator.rs)

### Exercises

1. Core build: implement `write_bar_chart`, `histogram_counts`, and `sparkline` with clean edge-case handling.
2. Guided sub-exercise 1: guard against empty slices, `bins == 0`, and constant datasets where `max == min`.
3. Guided sub-exercise 2: align bar chart labels using dynamic format width `{label:<label_width$}`.
4. Stretch challenge: support side-by-side multi-series bar charts and labeled numeric axes.

### Progressive Hints

<details><summary>Hint 1</summary>

Accept `&mut impl std::io::Write` instead of printing directly so unit tests can pass `&mut Vec<u8>` and assert exact output.

</details>
<details><summary>Hint 2</summary>

Use `f64::total_cmp` when finding min/max because `f64` only implements `PartialOrd`.

</details>
<details><summary>Hint 3</summary>

Clamp bin indices with `.min(bins - 1)` so values equal to `max` land in the last bucket instead of overflowing.

</details>

### References

- std::primitive::f64::total_cmp: https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp
- std::io::Write: https://doc.rust-lang.org/std/io/trait.Write.html
- RUST_REFERENCES.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.18 && ./catalogue/project_grader/pgrade grade --project 0.18`

---

<a id="t0-19-multi-threaded-file-line-counter"></a>

## 0.19 — Multi-Threaded File Line Counter

**ID:** `t0_19_multi_threaded_file_line_counter` | **Primary Stack:** `std only` | **Time Budget:** `1000 ms`

Distribute a list of file paths across worker threads and aggregate total line and word counts on the main thread.

- **Core Concepts:** std::thread::spawn, move closures, std::sync::mpsc channels, and joining JoinHandle s cleanly.
- **Stretch:** benchmark 1 thread vs. N threads using Instant on a large directory.
- **Architecture:** Define `FileCounts`, `count_file`, and `count_files_parallel` in `src/lib.rs` using `std::thread::spawn` and `std::sync::mpsc`. In `src/main.rs`, expand CLI paths, choose a thread count (e.g. `available_parallelism`), and print totals plus elapsed time.
- **Starter / Tests / Reference:** [`templates/tier0/t0_19_multi_threaded_file_line_counter.rs`](../templates/tier0/t0_19_multi_threaded_file_line_counter.rs) · [`tests/tier0/t0_19_multi_threaded_file_line_counter.rs`](../tests/tier0/t0_19_multi_threaded_file_line_counter.rs) · [`solutions/tier0/t0_19_multi_threaded_file_line_counter.rs`](../solutions/tier0/t0_19_multi_threaded_file_line_counter.rs)

### Exercises

1. Core build: implement `count_file` (reusing a single `String` line buffer) and `count_files_parallel` with `mpsc` aggregation.
2. Guided sub-exercise 1: verify parallel results with 4 threads match single-threaded results exactly.
3. Guided sub-exercise 2: propagate worker `io::Error`s cleanly back to the caller while joining all threads.
4. Stretch challenge: benchmark 1 thread vs. N threads with `std::time::Instant` on a large directory tree.

### Progressive Hints

<details><summary>Hint 1</summary>

Compute `chunk_size = (paths.len() + workers - 1) / workers` and cap `workers` to `paths.len()` so you never spawn idle threads.

</details>
<details><summary>Hint 2</summary>

Drop the original `mpsc::Sender` before iterating `for msg in rx`, otherwise the receiver waits forever for a closed channel.

</details>
<details><summary>Hint 3</summary>

Always join every `JoinHandle` before returning so worker threads never leak or outlive an error return.

</details>

### References

- The Rust Programming Language, Ch. 16.2 (Message Passing): https://doc.rust-lang.org/book/ch16-02-message-passing.html
- std::sync::mpsc::channel: https://doc.rust-lang.org/std/sync/mpsc/fn.channel.html
- interview/RUST_LANGUAGE_GUIDE.md

**Try it:** `./catalogue/project_grader/pgrade init --project 0.19 && ./catalogue/project_grader/pgrade grade --project 0.19`

---

<a id="t0-20-mini-http-status-checker-link"></a>

## 0.20 — Mini HTTP Status Checker & Link Validator

**ID:** `t0_20_mini_http_status_checker_link` | **Primary Stack:** `std::net` | **Time Budget:** `1000 ms`

Connect to web servers over raw TCP, send a minimal HEAD / HTTP/1.0 request, parse the status line, and report dead links.

- **Core Concepts:** std::net::TcpStream, read/write timeouts, splitting core logic into src/lib.rs with a thin src/main.rs.
- **Stretch:** check multiple URLs concurrently with a bounded thread pool.
- **Architecture:** Split pure protocol helpers (`ParsedUrl`, `StatusLine`, `parse_http_url`, `build_head_request`, `parse_status_line`, `is_dead_status`) and `check_http_status` into `src/lib.rs`. Keep URL list loading, formatting, and exit-code reporting in a thin `src/main.rs`.
- **Starter / Tests / Reference:** [`templates/tier0/t0_20_mini_http_status_checker_link.rs`](../templates/tier0/t0_20_mini_http_status_checker_link.rs) · [`tests/tier0/t0_20_mini_http_status_checker_link.rs`](../tests/tier0/t0_20_mini_http_status_checker_link.rs) · [`solutions/tier0/t0_20_mini_http_status_checker_link.rs`](../solutions/tier0/t0_20_mini_http_status_checker_link.rs)

### Exercises

1. Core build: implement URL parsing, request building, status-line parsing, dead-link classification, and `check_http_status`.
2. Guided sub-exercise 1: handle default port 80, missing trailing slash (`/`), and invalid URL schemes or ports.
3. Guided sub-exercise 2: verify a real loopback TCP round-trip against `TcpListener` without requiring external internet access.
4. Stretch challenge: check a batch of URLs concurrently using a bounded worker thread pool and follow `3xx` `Location` redirects.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `HTTP/1.0` and `Connection: close` in the `HEAD` request so servers close promptly without chunked transfer framing.

</details>
<details><summary>Hint 2</summary>

Set both `set_read_timeout` and `set_write_timeout` on the `TcpStream` so unresponsive hosts never hang forever.

</details>
<details><summary>Hint 3</summary>

Test `check_http_status` deterministically by binding a local `TcpListener::bind("127.0.0.1:0")` on a background thread.

</details>

### References

- std::net::TcpStream: https://doc.rust-lang.org/std/net/struct.TcpStream.html
- RFC 9110 (HTTP Semantics, Status Codes): https://www.rfc-editor.org/rfc/rfc9110.html#name-status-codes
- The Rust Programming Language, Ch. 20 (Building a Multithreaded Web Server): https://doc.rust-lang.org/book/ch20-00-final-project-a-web-server.html

**Try it:** `./catalogue/project_grader/pgrade init --project 0.20 && ./catalogue/project_grader/pgrade grade --project 0.20`

---
