# 300-Project Master Catalogue — Progressive Hints Index

Spoilers are folded behind `<details>` blocks so you can reveal **Hint 1** (gentle nudge), **Hint 2** (algorithm / data structure), and **Hint 3** (Rust idiom / pitfall) one at a time.

You can also query hints from the terminal without scrolling:

```bash
./catalogue/project_grader/pgrade hint 0.07 --level 1
./catalogue/project_grader/pgrade hint ALG-26 --level all
```

Back to [Master Catalogue Hub](README.md).

## Tier 0 — Absolute Beginner & Rust Fluency Ramp

Full specs: [tiers/tier_0_fluency_ramp.md](tiers/tier_0_fluency_ramp.md)

### 0.01 Interactive CLI Unit & Base Converter (`t0_01_interactive_cli_unit_base`)

<details><summary>Hint 1</summary> Normalize temperatures and distances through a single canonical unit (Celsius and meters) so you write 2×N match arms instead of N² pairwise formulas. </details>
<details><summary>Hint 2</summary> Use `u64::from_str_radix` to parse binary, octal, decimal, and hex strings, and format with `{:b}`, `{:o}`, `{value}`, and `{:x}`. </details>
<details><summary>Hint 3</summary> Match unit strings after `.to_ascii_lowercase()` and avoid `.unwrap()` on user input—map parse errors directly into `ConvertError`. </details>

### 0.02 Number Guessing & Bulls-and-Cows Game (`t0_02_number_guessing_bulls_and_cows`)

<details><summary>Hint 1</summary> Use `guess.cmp(&secret)` to return `std::cmp::Ordering` directly instead of nested `if`/`else` chains. </details>
<details><summary>Hint 2</summary> Score bulls in a first pass while counting unmatched digits in two `[usize; 10]` arrays; sum `secret_counts[d].min(guess_counts[d])` for cows. </details>
<details><summary>Hint 3</summary> Validate length and `is_ascii_digit()` before indexing `b - b'0'` so invalid input never underflows or panics. </details>

### 0.03 Word Frequency & Text Stats CLI (mini-wc) (`t0_03_word_frequency_text_stats_cli_mini`)

<details><summary>Hint 1</summary> Remember that `str::len()` returns UTF-8 byte length while `str::chars().count()` counts Unicode scalar values. </details>
<details><summary>Hint 2</summary> Use `HashMap::entry(key).or_insert(0)` to count normalized words in one pass without double lookups. </details>
<details><summary>Hint 3</summary> Sort frequency pairs with `b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))` so ties are deterministic. </details>

### 0.04 Command-Line Todo Manager (Flat File) (`t0_04_command_line_todo_manager_flat`)

<details><summary>Hint 1</summary> Store `next_id` on `TodoList` and bump it past `max(id)` during `deserialize` so removed IDs are not reused. </details>
<details><summary>Hint 2</summary> Use `line.splitn(3, '\t')` when parsing `<id>\t<0|1>\t<title>` so tabs or spaces in titles are handled predictably. </details>
<details><summary>Hint 3</summary> Sanitize `\t`, `\n`, and `\r` in `add` so a single task cannot corrupt the line-oriented file format. </details>

### 0.05 Caesar, Vigenère & ROT13 Cipher Tool (`t0_05_caesar_vigen_re_rot13_cipher_tool`)

<details><summary>Hint 1</summary> Iterate with `.chars()` instead of raw byte indexing so multi-byte UTF-8 characters pass through untouched. </details>
<details><summary>Hint 2</summary> Use `i32::rem_euclid(26)` rather than `% 26` so negative decryption shifts wrap cleanly into `0..26`. </details>
<details><summary>Hint 3</summary> Advance the Vigenère key index only when encrypting/decrypting an ASCII letter, not on spaces or punctuation. </details>

### 0.06 Markdown Link Extractor & Plaintext Stripper (`t0_06_markdown_link_extractor_plaintext`)

<details><summary>Hint 1</summary> Tie output lifetimes directly to the input `&'a str` so `extract_links` and `extract_headings` never clone link text or URLs. </details>
<details><summary>Hint 2</summary> Watch for nested `[` inside an unclosed bracket span—advance past the inner `[` so later valid links still match. </details>
<details><summary>Hint 3</summary> Check `bytes().take_while(|&b| b == b'#')` and require a trailing space to distinguish ATX headings from `#hashtags`. </details>

### 0.07 Simple Calculator & RPN Evaluator (`t0_07_simple_calculator_rpn_evaluator`)

<details><summary>Hint 1</summary> Model operators and numbers with `enum Token` and implement `std::str::FromStr` so parsing stays decoupled from evaluation. </details>
<details><summary>Hint 2</summary> Pop `rhs` before `lhs` for non-commutative operators (`-` and `/`)—getting the order backwards is the classic RPN bug. </details>
<details><summary>Hint 3</summary> Check `rhs == 0.0` explicitly (since IEEE 754 float division yields `inf`) and reject `NaN`/`inf` tokens. </details>

### 0.08 Terminal Wordle / Hangman Clone (`t0_08_terminal_wordle_hangman_clone`)

<details><summary>Hint 1</summary> Use a two-pass algorithm: mark exact `Correct` matches first, then match remaining `Present` letters without reusing secret slots. </details>
<details><summary>Hint 2</summary> Fixed-size arrays `[char; 5]` and `[CellState; 5]` avoid heap allocations per guess and make bounds explicit. </details>
<details><summary>Hint 3</summary> Only insert a letter into `eliminated` if it does not appear anywhere in `secret` (avoid hiding a letter guessed twice). </details>

### 0.09 Personal Expense Tracker & CSV Summarizer (`t0_09_personal_expense_tracker_csv`)

<details><summary>Hint 1</summary> Represent money in integer cents (`i64`) instead of `f64` to avoid floating-point rounding drift across sums. </details>
<details><summary>Hint 2</summary> Use `BTreeMap` for monthly and category totals so iteration order is naturally sorted for reports and tests. </details>
<details><summary>Hint 3</summary> Break ties in `top_spending_days` by date ascending so output is deterministic across runs. </details>

### 0.10 Recursive Directory Tree & Disk Usage CLI (mini-tree) (`t0_10_recursive_directory_tree_disk`)

<details><summary>Hint 1</summary> Use `fs::symlink_metadata` instead of `fs::metadata` to avoid infinite recursion cycles caused by directory symlinks. </details>
<details><summary>Hint 2</summary> Sort directory entries by `file_name()` before rendering so tree connectors (`├──` / `└──`) are deterministic. </details>
<details><summary>Hint 3</summary> Skip unreadable subdirectories gracefully instead of aborting the whole walk on a single permission error. </details>

### 0.11 Pomodoro Timer & Stopwatch CLI (`t0_11_pomodoro_timer_stopwatch_cli`)

<details><summary>Hint 1</summary> Separate time progression (`tick(elapsed: Duration)`) from wall-clock sleeping so all phase transitions are testable in milliseconds. </details>
<details><summary>Hint 2</summary> Loop inside `tick` with `while elapsed >= self.remaining` so large elapsed jumps cross multiple phases accurately. </details>
<details><summary>Hint 3</summary> Guard against `cycles_before_long == 0` and use `saturating_sub` to prevent `Duration` underflow panics. </details>

### 0.12 Conway's Game of Life (Terminal Grid) (`t0_12_conway_s_game_of_life_terminal`)

<details><summary>Hint 1</summary> Flatten 2D coordinates `(x, y)` into `y * width + x` for contiguous, cache-friendly memory layout. </details>
<details><summary>Hint 2</summary> Offset toroidal neighbor lookups by `[width - 1, 0, 1]` and `[height - 1, 0, 1]` modulo dimensions to avoid signed underflow. </details>
<details><summary>Hint 3</summary> Write next-generation states into `scratch` and swap buffers with `std::mem::swap` so there are zero per-step allocations. </details>

### 0.13 Spaced-Repetition Flashcard Quizzer (`t0_13_spaced_repetition_flashcard`)

<details><summary>Hint 1</summary> Keep scheduling math driven by an explicit `today: u64` day index so review intervals are completely deterministic to test. </details>
<details><summary>Hint 2</summary> Clamp `ease_factor` to a sensible floor (such as `1.3`) so repeated `Again`/`Hard` ratings never collapse intervals to zero. </details>
<details><summary>Hint 3</summary> Escape delimiters (`\`, `|`, `\n`) consistently when serializing arbitrary card text, and unescape in a single forward char pass. </details>

### 0.14 Duplicate File Finder (`t0_14_duplicate_file_finder`)

<details><summary>Hint 1</summary> Filter by exact file byte size before opening any file—unique sizes can never be duplicates. </details>
<details><summary>Hint 2</summary> Compare candidates in fixed-size stack buffers (e.g. `[0u8; 8192]`) via `BufReader` so large files never blow up RAM. </details>
<details><summary>Hint 3</summary> Handle same-size collisions carefully by subgrouping candidates so three identical files land in one group and a distinct same-size file stays out. </details>

### 0.15 Generic Stack, Queue & Ring Buffer Library (`t0_15_generic_stack_queue_ring_buffer`)

<details><summary>Hint 1</summary> Implement `Queue<T>` with two `Vec<T>`s (`front` and `back`) for amortized O(1) `enqueue` and `dequeue` instead of O(n) `Vec::remove(0)`. </details>
<details><summary>Hint 2</summary> For `RingBuffer<T>`, store `Vec<Option<T>>` and use `.take()` on `pop` so non-`Copy` types move out cleanly without `unsafe`. </details>
<details><summary>Hint 3</summary> Guard `push` against `capacity == 0` before computing `(tail + 1) % self.buf.len()` to avoid division by zero. </details>

### 0.16 Mini Contact Book with Custom Search Traits (`t0_16_mini_contact_book_with_custom`)

<details><summary>Hint 1</summary> Expose both `search_with(&self, matcher: &dyn Matcher)` and `filter(&self, pred: impl Fn(&Contact) -> bool)` to compare dynamic vs. static dispatch side by side. </details>
<details><summary>Hint 2</summary> Keep `Matcher` object-safe (no generic methods, no `Self: Sized` return types) so `&dyn Matcher` compiles cleanly. </details>
<details><summary>Hint 3</summary> Use `rsplit_once('@')` in `DomainMatcher` to handle email addresses cleanly without panicking on missing `@`. </details>

### 0.17 Append-Only Key-Value Log File (`t0_17_append_only_key_value_log_file`)

<details><summary>Hint 1</summary> Replay log records sequentially with `BufReader::lines()` in `open` so later `SET` and `DEL` entries overwrite earlier state. </details>
<details><summary>Hint 2</summary> Escape `\`, `\t`, and `\n` in both keys and values so arbitrary strings stay strictly one record per line. </details>
<details><summary>Hint 3</summary> Write compacted output to a sibling temporary file, flush it, and atomically `fs::rename` it over the original log. </details>

### 0.18 ASCII Plotter & Histogram Generator (`t0_18_ascii_plotter_histogram_generator`)

<details><summary>Hint 1</summary> Accept `&mut impl std::io::Write` instead of printing directly so unit tests can pass `&mut Vec<u8>` and assert exact output. </details>
<details><summary>Hint 2</summary> Use `f64::total_cmp` when finding min/max because `f64` only implements `PartialOrd`. </details>
<details><summary>Hint 3</summary> Clamp bin indices with `.min(bins - 1)` so values equal to `max` land in the last bucket instead of overflowing. </details>

### 0.19 Multi-Threaded File Line Counter (`t0_19_multi_threaded_file_line_counter`)

<details><summary>Hint 1</summary> Compute `chunk_size = (paths.len() + workers - 1) / workers` and cap `workers` to `paths.len()` so you never spawn idle threads. </details>
<details><summary>Hint 2</summary> Drop the original `mpsc::Sender` before iterating `for msg in rx`, otherwise the receiver waits forever for a closed channel. </details>
<details><summary>Hint 3</summary> Always join every `JoinHandle` before returning so worker threads never leak or outlive an error return. </details>

### 0.20 Mini HTTP Status Checker & Link Validator (`t0_20_mini_http_status_checker_link`)

<details><summary>Hint 1</summary> Use `HTTP/1.0` and `Connection: close` in the `HEAD` request so servers close promptly without chunked transfer framing. </details>
<details><summary>Hint 2</summary> Set both `set_read_timeout` and `set_write_timeout` on the `TcpStream` so unresponsive hosts never hang forever. </details>
<details><summary>Hint 3</summary> Test `check_http_status` deterministically by binding a local `TcpListener::bind("127.0.0.1:0")` on a background thread. </details>

## Tier 1 — Educational Foundations

Full specs: [tiers/tier_1_foundations.md](tiers/tier_1_foundations.md)

### 01 Binary Format Inspector (PNG Chunks or ELF Headers) (`p001_binary_format_inspector_png_chunks`)

<details><summary>Hint 1</summary> Start by checking that the input starts with the exact 8-byte PNG signature before trying to decode any chunk fields. </details>
<details><summary>Hint 2</summary> Each PNG chunk is laid out in big-endian order as `length (4 B) | type (4 B) | data (length B) | crc (4 B)`; slice directly from `&'a [u8]` to avoid allocating payload copies. </details>
<details><summary>Hint 3</summary> Use `u32::from_be_bytes` and `checked_add(4)` before slicing so malformed lengths like `u32::MAX` return `Err(PngError::InvalidLength)` instead of panicking on overflow. </details>

### 02 CHIP-8 Emulator (`p002_chip_8_emulator`)

<details><summary>Hint 1</summary> Decode each 16-bit big-endian instruction by masking out its nibbles (`nnn`, `kk`, `x`, `y`, `n`) right after incrementing `pc` by 2. </details>
<details><summary>Hint 2</summary> Store the framebuffer as a flat `[bool; 64 * 32]` array and use XOR drawing for `DXYN`, setting `VF = 1` whenever any lit pixel flips off. </details>
<details><summary>Hint 3</summary> Use `wrapping_add` for `7XKK` and `overflowing_add` for `8XY4` so debug builds never panic on 8-bit register wraparound. </details>

### 03 Zero-Copy Tokenizer & Expression Parser (`p003_zero_copy_tokenizer_expression`)

<details><summary>Hint 1</summary> Give `Token<'a>` a `lexeme: &'a str` slice pointing straight into the original input string plus a byte `offset` for diagnostics. </details>
<details><summary>Hint 2</summary> Encode operator precedence directly in the grammar: `parse_add` calls `parse_mul`, which calls `parse_unary`, which calls `parse_primary`. </details>
<details><summary>Hint 3</summary> Always check that no trailing unconsumed tokens remain after `parse_add` returns, so inputs like `1 + 2)` fail instead of silently truncating. </details>

### 04 Multi-Threaded CPU Ray Tracer (`p004_multi_threaded_cpu_ray_tracer`)

<details><summary>Hint 1</summary> Represent rays as `origin + t * dir` and solve the quadratic sphere equation using the `half_b` formulation to cut floating-point work in half. </details>
<details><summary>Hint 2</summary> Keep `Shape` as a closed `enum` rather than `Box<dyn Hittable>` so the inner intersection loop avoids vtable indirection and is trivially `Send + Sync`. </details>
<details><summary>Hint 3</summary> Reject hits closer than `t_min = 1e-4` (shadow acne guard) and return the outward unit normal `(point - center) / radius`. </details>

### 05 Mini-Redis (Blocking TCP Key-Value Store) (`p005_mini_redis_blocking_tcp_key_value`)

<details><summary>Hint 1</summary> Store `expires_at_ms: Option<u64>` alongside each value so you can check expiration lazily on `GET`/`DEL` without requiring a background reaper thread. </details>
<details><summary>Hint 2</summary> Pass `now_ms: u64` into store methods so unit tests can fast-forward time deterministically without `thread::sleep`. </details>
<details><summary>Hint 3</summary> When removing expired entries during `GET`, be careful with `RwLock` upgrades: check or remove under a write lock, or keep lazy expiration behind `write()`. </details>

### 06 High-Speed Text Search CLI & Interactive TUI (`p006_high_speed_text_search_cli`)

<details><summary>Hint 1</summary> Operating directly on raw UTF-8 byte slices (`&[u8]`) works cleanly for exact substring search because UTF-8 is self-synchronizing—a valid match can never start mid-character. </details>
<details><summary>Hint 2</summary> Build the KMP longest-prefix-suffix (`lps`) table once per pattern so worst-case search stays `O(n + m)` even on pathological inputs like `aaa...ab`. </details>
<details><summary>Hint 3</summary> Handle empty patterns explicitly before calling `find_bytes`, and return borrowed `&'a str` line slices to avoid allocating matching lines. </details>

### 07 Typestate Protocol & Zero-Cost Builder Library (`p007_typestate_protocol_zero_cost`)

<details><summary>Hint 1</summary> Use zero-sized marker structs (`struct NoMethod;`) stored inside `PhantomData<(M, U)>` so the compiler tracks state transitions with zero runtime memory overhead. </details>
<details><summary>Hint 2</summary> Implement state-agnostic methods (`header`, `body`, `method`, `url`) on `impl<M, U> RequestBuilder<M, U>`, and restrict `build(self)` strictly to `impl RequestBuilder<HasMethod, HasUrl>`. </details>
<details><summary>Hint 3</summary> Because `method` and `url` take `self` by value and return a new parameterized `RequestBuilder`, Rust moves the fields in place without cloning. </details>

### 08 Static Site Generator & Markdown Compiler (`p008_static_site_generator_markdown`)

<details><summary>Hint 1</summary> Use `strip_prefix("---\n")` and `strip_prefix("---\r\n")` to detect frontmatter cleanly, passing the full input through as `body` when absent. </details>
<details><summary>Hint 2</summary> Borrow keys, values, and body slices directly from `&'a str` in `Document<'a>` so frontmatter parsing performs no per-field string allocations. </details>
<details><summary>Hint 3</summary> Always HTML-escape `&`, `<`, and `>` inside both regular text and inline `<code>`/`<strong>` spans to prevent broken markup or script injection. </details>

### 09 Huffman & LZ77 Compression Utility (`p009_huffman_lz77_compression_utility`)

<details><summary>Hint 1</summary> Scan backwards up to `window_size` bytes from `pos` looking for the longest byte run of at least 3 bytes; otherwise emit `LzToken::Literal(input[pos])`. </details>
<details><summary>Hint 2</summary> When decompressing `LzToken::Match { dist, len }`, copy one byte at a time (`out.push(out[out.len() - dist])`) so overlapping run-length matches (`len > dist`) work automatically. </details>
<details><summary>Hint 3</summary> Always validate `dist > 0 && dist <= out.len()` before indexing so corrupted streams return `Err` instead of panicking or underflowing `usize`. </details>

### 10 Git Internals Clone (Plumbing Commands) (`p010_git_internals_clone_plumbing`)

<details><summary>Hint 1</summary> Git hashes the exact byte sequence `<kind> <byte_len>\0<payload>`, where `<byte_len>` is the decimal ASCII length of the uncompressed payload. </details>
<details><summary>Hint 2</summary> SHA-1 appends a single `0x80` bit byte, zero-pads until `len % 64 == 56`, then appends the original message length in bits as a big-endian `u64`. </details>
<details><summary>Hint 3</summary> Cross-check your output against real Git with `printf 'hello\n' | git hash-object --stdin` (`ce013625030ba8dba906f756967f9e9ca394464a`). </details>

### 11 Cron Job Scheduler & Process Supervisor (`p011_cron_job_scheduler_process`)

<details><summary>Hint 1</summary> Compile each of the 5 cron fields (`minute`, `hour`, `dom`, `month`, `dow`) into a dense `Vec<bool>` lookup table so `matches()` runs in constant O(1) time. </details>
<details><summary>Hint 2</summary> Split each comma-separated item on `/` first to extract an optional step, then handle `*`, `start-end`, or a single value within field bounds. </details>
<details><summary>Hint 3</summary> Guard against `step == 0` (which would cause an infinite loop) and check `min <= start <= end <= max` during parsing. </details>

### 12 Regular Expression Engine (Thompson NFA) (`p012_regular_expression_engine_thompson`)

<details><summary>Hint 1</summary> Store NFA states in a `Vec<State>` indexed by `usize` instead of `Rc<RefCell<_>>` graphs; dangling transitions are patched once the target state index is known. </details>
<details><summary>Hint 2</summary> Use recursive descent for `alt ('|') -> concat -> repeat ('*'|'+'|'?') -> atom` so precedence works cleanly without a separate shunting-yard pass. </details>
<details><summary>Hint 3</summary> During simulation, track a generation counter (`seen: Vec<u32>`) to deduplicate epsilon-closure expansions in O(1) without clearing a `HashSet` per character. </details>

### 13 Streaming CSV & JSON Data Transformer (`p013_streaming_csv_json_data`)

<details><summary>Hint 1</summary> Model quoting explicitly with a small state machine (`in_quotes`, `after_quote`, `field_started`) so commas and newlines inside quotes behave strictly per RFC 4180. </details>
<details><summary>Hint 2</summary> Use `chars.peek()` when inside quotes to distinguish an escaped `""` (append literal `"`) from a closing quote. </details>
<details><summary>Hint 3</summary> Handle both `\r\n` and `\n` line endings and preserve trailing empty fields like `a,b,` by tracking `field_started`. </details>

### 14 Terminal Spreadsheet & Formula Engine (`p014_terminal_spreadsheet_formula`)

<details><summary>Hint 1</summary> Normalize cell coordinates to uppercase and parse multi-letter columns (`A` = 1, `Z` = 26, `AA` = 27) via base-26 accumulation. </details>
<details><summary>Hint 2</summary> Use 3-state DFS evaluation: `memo` holds finished values, `visiting` holds the active recursion stack—encountering a key in `visiting` immediately reports `SheetError::Cycle`. </details>
<details><summary>Hint 3</summary> Always remove a cell from `visiting` only after its sub-expression succeeds (or clear/unwind via `?` since evaluation aborts on the first error). </details>

### 15 Bit-Packed Bloom Filter & HyperLogLog Crate (`p015_bit_packed_bloom_filter`)

<details><summary>Hint 1</summary> Pack 64 bits per `u64` word: bit `i` lives at `words[i / 64]` with mask `1u64 << (i % 64)`. </details>
<details><summary>Hint 2</summary> Use Kirsch-Mitzenmacher double hashing (`(h1 + k * h2) % m`) with an odd `h2` (`h2 | 1`) so you only compute two hashes regardless of `num_hashes`. </details>
<details><summary>Hint 3</summary> Never store raw hashes using `DefaultHasher` if serialized across runs—use a deterministic hash like FNV-1a + `splitmix64` (or let callers inject a `BuildHasher`). </details>

### 16 Local Password Manager & Encrypted Vault CLI (`p016_local_password_manager_encrypted`)

<details><summary>Hint 1</summary> Derive separate encryption and MAC subkeys from `(passphrase, nonce)` using distinct domain-separation tags so keystream and tag computations remain independent. </details>
<details><summary>Hint 2</summary> Verify the authentication tag in constant time (accumulating XOR differences across all 16 bytes) and *before* decrypting or returning plaintext bytes. </details>
<details><summary>Hint 3</summary> Scrub secret buffers inside `Drop` using `ptr::write_volatile` plus a compiler fence so the optimizer cannot elide the zeroing store. </details>

### 17 Procedural Image & Noise Processing Pipeline (`p017_procedural_image_noise_processing`)

<details><summary>Hint 1</summary> Index row-major pixel `(x, y)` in a flat `Vec<u8>` as `data[y * width + x]` to maximize cache locality during convolution. </details>
<details><summary>Hint 2</summary> Clamp out-of-bounds neighbor coordinates to `0..=width-1` and `0..=height-1` inside `get_clamped` so border pixels never panic or darken artificially. </details>
<details><summary>Hint 3</summary> Compute Sobel magnitude with `f32` accumulators (`sqrt(gx^2 + gy^2)`) before rounding and clamping back to `0..=255`. </details>

### 18 HTTP/1.1 Web Server & Radix Router from Scratch (`p018_http_1_1_web_server_radix_router`)

<details><summary>Hint 1</summary> Split raw HTTP input on `\r\n\r\n` (falling back to `\n\n`) to separate head from body, and borrow every header key/value directly from `&'a str`. </details>
<details><summary>Hint 2</summary> Strip query strings (`path.split('?').next()`) and leading/trailing slashes before splitting into route segments. </details>
<details><summary>Hint 3</summary> When matching a route recursively, always try `static_children` first, then `param_child` (rolling back `params.remove(name)` on backtrack), then `wildcard`. </details>

### 19 Unix Shell & Interactive Job-Control REPL (`p019_unix_shell_interactive_job_control`)

<details><summary>Hint 1</summary> Track a `has_word: bool` flag separately from `!word.is_empty()` so empty quoted arguments like `""` or `''` still produce a `Word("")` token. </details>
<details><summary>Hint 2</summary> Inside single quotes everything is literal; inside double quotes only `\"`, `\\`, and `\$` are escaped while operators like `|` and `>` remain literal. </details>
<details><summary>Hint 3</summary> Validate grammar invariants cleanly: reject leading/trailing pipes, missing filenames after `<`/`>`/`>>`, and `&` anywhere except the very end. </details>

### 20 Knuth-Plass Line Breaker & Minimal PDF Writer (`p020_knuth_plass_line_breaker_minimal`)

<details><summary>Hint 1</summary> Fill the DP table backwards from `n` down to `0` so `dp[i]` stores the minimum total badness for wrapping `words[i..n]`, assigning zero badness to the final line (`j == n - 1`). </details>
<details><summary>Hint 2</summary> Use `u128` for cubed slack (`(max_width - line_len)^3`) to avoid overflow on wide columns, and allow a single oversized word to occupy its own line. </details>
<details><summary>Hint 3</summary> Track the exact `out.len()` byte offset right before emitting each `N 0 obj` block so every 10-digit `xref` entry and `startxref` match the PDF byte stream exactly. </details>

## Tier 2 — Production Architecture, Async & Metaprogramming

Full specs: [tiers/tier_2_production.md](tiers/tier_2_production.md)

### 21 LSM-Tree Storage Engine (Mini-RocksDB) (`p021_lsm_tree_storage_engine_mini`)

<details><summary>Hint 1</summary> Implement `crc32` with the reflected polynomial `0xEDB8_8320`, starting from `0xFFFF_FFFF` and inverting at the end; verify against the standard check vector `"123456789" -> 0xCBF4_3926`. </details>
<details><summary>Hint 2</summary> Use `checked_add` when advancing past `klen`, `vlen`, and the 4-byte checksum trailer in `decode_records` so corrupted lengths return `WalError::Truncated` instead of panicking. </details>
<details><summary>Hint 3</summary> Store deletes as `Some(None)` tombstones in `MemTable` so older SSTable entries are shadowed during `merge_sstables`, then strip `None` values only in the final merged output. </details>

### 22 Async Reverse Proxy or BitTorrent Client (`p022_async_reverse_proxy_or_bittorrent`)

<details><summary>Hint 1</summary> In `TokenBucket::refill`, guard `now_secs > self.last_refill` so clock jitter cannot subtract tokens, and clamp replenished tokens at `self.capacity`. </details>
<details><summary>Hint 2</summary> Pick the matching route using `max_by_key(|(_, r)| r.prefix.len())` so `/api/v1` beats `/` regardless of insertion order. </details>
<details><summary>Hint 3</summary> Start the healthy backend scan at `route.next_idx`, advance modulo `n` for each attempt, and store `(idx + 1) % n` once a healthy peer is selected. </details>

### 23 Bytecode Virtual Machine & Garbage Collector (`p023_bytecode_virtual_machine_garbage`)

<details><summary>Hint 1</summary> Reuse freed arena slots (`None` entries) in `alloc_pair` and reset the corresponding `marks[idx]` flag to `false`. </details>
<details><summary>Hint 2</summary> Use an explicit worklist `Vec<Handle>` during the mark phase and check `!marks[h.0]` before pushing children so cyclic pairs terminate cleanly. </details>
<details><summary>Hint 3</summary> For `Op::SetCdr` and `Op::SetCar`, pop the value first and the target `Handle` second to match standard stack-order conventions. </details>

### 24 GPU-Driven wgpu Renderer (`p024_gpu_driven_wgpu_renderer`)

<details><summary>Hint 1</summary> For each plane normal, pick `max` along axes where `normal >= 0` and `min` otherwise; this positive vertex is the farthest corner toward the inside half-space. </details>
<details><summary>Hint 2</summary> If any plane has `signed_distance(p_vertex) < 0.0`, the entire AABB lies strictly outside that plane and can be culled immediately. </details>
<details><summary>Hint 3</summary> Preserve the original instance slice index in `first_instance` so shaders can index per-instance transform buffers without repacking. </details>

### 25 Production Web API & gRPC Microservice Gateway (`p025_production_web_api_grpc`)

<details><summary>Hint 1</summary> Strip query strings (`path.split('?').next()`) and trim leading/trailing slashes before splitting segments so `/users/1/` and `/users/1?a=b` match identically. </details>
<details><summary>Hint 2</summary> When encountering a `*name` segment, join the remaining incoming segments with `'/'` and stop matching immediately. </details>
<details><summary>Hint 3</summary> Propagate `x-trace-id` on every response path—including `401 Unauthorized` and `404 Not Found`—so failed requests remain traceable. </details>

### 26 Custom Procedural Macro & Compile-Time DSL Crate (`p026_custom_procedural_macro_compile`)

<details><summary>Hint 1</summary> Track `pending_skip` and `pending_tag` across attribute lines and reset both immediately after consuming the following field declaration. </details>
<details><summary>Hint 2</summary> Use `strip_prefix("#[wire(")` and `strip_suffix(")]")` to isolate attribute payloads cleanly without fragile regexes. </details>
<details><summary>Hint 3</summary> Handle `FieldType::Custom` by delegating recursively to `self.<field>.encode_into(buf);` so nested derived structs compose automatically. </details>

### 27 B-Tree Relational Database Engine (Mini-SQLite) (`p027_b_tree_relational_database_engine`)

<details><summary>Hint 1</summary> Compute `free_space()` as `free_end - (HEADER_LEN + slot_count * SLOT_LEN)` and require `SLOT_LEN + record.len()` bytes before inserting. </details>
<details><summary>Hint 2</summary> Mark deleted slots by setting their length field to `0` so existing slot IDs (tuple pointers) remain stable across deletions. </details>
<details><summary>Hint 3</summary> In `BPlusLeaf::insert`, check `binary_search` first to update duplicate keys in place; only split when `self.keys.len() > self.order`. </details>

### 28 GameBoy (DMG) Cycle-Accurate Emulator (`p028_gameboy_dmg_cycle_accurate`)

<details><summary>Hint 1</summary> Decode the 3-bit register index via `code & 0x07` where `0=B, 1=C, 2=D, 3=E, 4=H, 5=L, 7=A` and `6` represents indirect `(HL)`. </details>
<details><summary>Hint 2</summary> Half-carry for 8-bit addition is `((a & 0x0F) + (b & 0x0F)) > 0x0F`; half-borrow for subtraction is `(a & 0x0F) < (b & 0x0F)`. </details>
<details><summary>Hint 3</summary> `INC` and `DEC` must preserve the previous carry flag (`C`) while updating `Z`, `N`, and `H`. </details>

### 29 Real-Time Audio Synthesizer & DSP Pipeline (`p029_real_time_audio_synthesizer_dsp`)

<details><summary>Hint 1</summary> Guard against zero-second attack, decay, or release times to avoid division by zero when computing per-sample increments. </details>
<details><summary>Hint 2</summary> Clamp `sustain_level` to `[0.0, 1.0]` and wrap oscillator phase with `% 1.0` after each step to maintain numeric stability over long notes. </details>
<details><summary>Hint 3</summary> In the Release stage, transition back to `Idle` and output exactly `0.0` once `level <= 0.0` so voices can be cleanly reclaimed. </details>

### 30 Archetype Entity Component System (ECS) (`p030_archetype_entity_component_system`)

<details><summary>Hint 1</summary> Sort and deduplicate the `Vec<TypeId>` key before hashing into `archetype_map` so `(A, B)` and `(B, A)` resolve to the same archetype. </details>
<details><summary>Hint 2</summary> When despawning via `swap_remove(row)`, update `locations` for the entity that moved into `row` (if `row < last_row`) and increment the despawned slot's generation. </details>
<details><summary>Hint 3</summary> In `query_pair_mut`, split `arch.columns` with `split_at_mut` based on whether `ca < cb` or `ca > cb` to obtain disjoint borrows without any `unsafe`. </details>

### 31 Full-Text Inverted Index & BM25 Search Engine (`p031_full_text_inverted_index_bm25`)

<details><summary>Hint 1</summary> Use the MSB (`0x80`) as the terminator flag in `vbyte_encode` (or continuation flag consistently in both encode and decode), and reject truncated streams or 32-bit overflow during decoding. </details>
<details><summary>Hint 2</summary> Deduplicate query terms before accumulating BM25 contributions so repeated query words don't inflate IDF weights unintentionally. </details>
<details><summary>Hint 3</summary> Use `f64::total_cmp` when sorting scores descending, tie-breaking by ascending `doc_id` for deterministic rankings. </details>

### 32 Collaborative Text Editor (CRDT & Rope) (`p032_collaborative_text_editor_crdt`)

<details><summary>Hint 1</summary> Always advance `self.clock = self.clock.max(id.lamport)` when applying remote inserts so causal descendants receive strictly greater Lamport timestamps. </details>
<details><summary>Hint 2</summary> Store nodes in a `BTreeMap` and tombstones in a `BTreeSet` so both `apply` and `merge` are naturally idempotent under duplicate delivery. </details>
<details><summary>Hint 3</summary> Use an iterative DFS stack pushing children in reverse sorted order so the highest-`Stamp` sibling is always visited first. </details>

### 33 HTTP/2 & WebSocket Server from Scratch (`p033_http_2_websocket_server_from`)

<details><summary>Hint 1</summary> Mask `stream_id` with `MAX_STREAM_ID` (`(1 << 31) - 1`) on both encode and decode so the reserved high bit is always cleared on write and ignored on read. </details>
<details><summary>Hint 2</summary> Check `hdr.length > MAX_FRAME_PAYLOAD` (`(1 << 24) - 1`) before truncating into 3 bytes. </details>
<details><summary>Hint 3</summary> Store window credit as `i64` so adding `u32` `WINDOW_UPDATE` increments cannot silently wrap past `2^31 - 1`. </details>

### 34 Language Server Protocol (LSP) Implementation (`p034_language_server_protocol_lsp`)

<details><summary>Hint 1</summary> Increment `line` and reset `col = 1` on `b'\n'`; track byte `start`/`end` offsets separately so LSP-style offset lookups remain exact. </details>
<details><summary>Hint 2</summary> When matching keyword `let`, immediately consume the following identifier as a `SymbolDef` (and record it in `refs` too) before resuming normal reference scanning. </details>
<details><summary>Hint 3</summary> Check `span.start <= offset && offset < span.end` in `goto_definition` so clicking anywhere inside an identifier resolves cleanly. </details>

### 35 Incremental Computation Engine (Salsa-Style) (`p035_incremental_computation_engine`)

<details><summary>Hint 1</summary> Clone the `Rc<dyn Fn(...)>` closure out of `self.queries` before constructing `QueryCtx { engine: self, ... }` so Rust's borrow checker allows recursive queries cleanly. </details>
<details><summary>Hint 2</summary> Compare `dep.changed_at > memo.verified_at` (not `verified_at`) when deciding whether a downstream query is dirty—this is the key mechanism enabling early cutoff. </details>
<details><summary>Hint 3</summary> Return early in `set_input` without bumping `revision` if the incoming value equals the stored value. </details>

### 36 GPU-Accelerated Terminal Emulator (`p036_gpu_accelerated_terminal_emulator`)

<details><summary>Hint 1</summary> Use `saturating_mul(10).saturating_add(...)` when accumulating CSI parameters so malformed giant sequences cannot panic or wrap. </details>
<details><summary>Hint 2</summary> Differentiate between zero-param CSI sequences (like `ESC [ H`) and single explicit/default params (like `ESC [ 0 m` or `ESC [ ; 5 H`) using `has_param || !params.is_empty()`. </details>
<details><summary>Hint 3</summary> Handle both `BEL` (`0x07`) and `ST` (`ESC \`) terminators inside `State::Osc`. </details>

### 37 3D Rigid-Body Physics Engine (XPBD) (`p037_3d_rigid_body_physics_engine_xpbd`)

<details><summary>Hint 1</summary> Use `inv_mass == 0.0` to represent pinned/infinite-mass anchors so constraints apply 100% of the correction to the dynamic endpoint. </details>
<details><summary>Hint 2</summary> Reset `c.lambda = 0.0` at the start of each substep and compute `delta_lambda = (-C - alpha_tilde * lambda) / (wa + wb + alpha_tilde)`. </details>
<details><summary>Hint 3</summary> Guard against zero-length vectors (`dist < 1e-6`) before normalizing the constraint gradient to avoid `NaN` propagation. </details>

### 38 Immediate / Retained GPU GUI Framework (`p038_immediate_retained_gpu_gui`)

<details><summary>Hint 1</summary> Subtract `2.0 * padding + gap * (n - 1)` from the container's main axis size before computing `free = inner_main - used`. </details>
<details><summary>Hint 2</summary> Weight shrinking by `item.shrink * base_main` (matching CSS Flexbox) rather than `item.shrink` alone so larger items shrink proportionally more. </details>
<details><summary>Hint 3</summary> Iterate `rects.iter().rev()` in `hit_test` so overlapping elements drawn later receive pointer hits first. </details>

### 39 Geometry Kernel, CSG & 3D Mesh Slicer (`p039_geometry_kernel_csg_3d_mesh_slicer`)

<details><summary>Hint 1</summary> For `Sdf::Subtract(a, b)`, evaluate `eval_sdf(a, p).max(-eval_sdf(b, p))`; negative values denote the interior. </details>
<details><summary>Hint 2</summary> Use central differences `(f(p+e) - f(p-e))` on each axis with `e = 1e-4` and normalize to get unit outward surface normals. </details>
<details><summary>Hint 3</summary> Encode the 4-bit Marching Squares mask consistently (bits 0=BL, 1=BR, 2=TR, 3=TL) and clamp linear edge interpolation to `[0.0, 1.0]`. </details>

### 40 Package Manager & SAT Dependency Resolver (`p040_package_manager_sat_dependency`)

<details><summary>Hint 1</summary> Handle caret ranges carefully for pre-1.0 versions: `^1.2.3` caps at `<2.0.0`, `^0.2.3` caps at `<0.3.0`, and `^0.0.3` caps at `<0.0.4`. </details>
<details><summary>Hint 2</summary> Sort each package's published versions descending in `Registry::publish` so the first valid backtracking branch finds the newest solution. </details>
<details><summary>Hint 3</summary> When backtracking fails on a candidate, remove its key from `chosen` before trying the next older version. </details>

## Tier 3 — Interop, WebAssembly, Data, Embedded & Security

Full specs: [tiers/tier_3_interop_domains.md](tiers/tier_3_interop_domains.md)

### 41 C FFI Safe Wrapper & Polyglot Native Extension (`p041_c_ffi_safe_wrapper_polyglot_native`)

<details><summary>Hint 1</summary> Represent every error condition in a `#[repr(C)]` status enum so C callers never have to inspect Rust `Result` types or catch panics. </details>
<details><summary>Hint 2</summary> Inside `extern "C"`, wrap body logic in `guard_ffi(AssertUnwindSafe(|| { ... }))` and check all pointer arguments with `.is_null()` before dereferencing. </details>
<details><summary>Hint 3</summary> In the safe wrapper `greeting_len`, use `CString::new(name)` to catch interior NUL bytes before handing a pointer to `c_greeting_len`. </details>

### 42 WebAssembly Compute App & WASI Plugin Host (`p042_webassembly_compute_app_wasi`)

<details><summary>Hint 1</summary> Decode LEB128 7 bits at a time (`byte & 0x7F`); reject shift >= 35 or a 5th byte with bits above `0x0F` to prevent `u32` overflow. </details>
<details><summary>Hint 2</summary> After checking `\0asm` and little-endian version `1`, loop from byte offset 8, reading section ID, LEB128 payload length, and slicing with checked arithmetic. </details>
<details><summary>Hint 3</summary> In `FuelMeter::consume`, use `checked_sub` so an out-of-fuel call saturates remaining fuel to 0 and returns `false`. </details>

### 43 Columnar Query Engine & SIMD Vectorized Analytics (`p043_columnar_query_engine_simd`)

<details><summary>Hint 1</summary> Process `values` and `mask` with `chunks_exact(8)` into an 8-element aligned accumulator array, then handle `remainder()` separately. </details>
<details><summary>Hint 2</summary> Replace `if mask[i] { acc += values[i]; }` with branchless `acc += values[i] * (mask[i] as u8 as f64)`. </details>
<details><summary>Hint 3</summary> Pre-allocate `vec![0.0; num_groups]` for bounded group-by aggregation so updates are single indexed additions. </details>

### 44 Async Embedded Firmware (#![no_std] Hardware) (`p044_async_embedded_firmware_no_std`)

<details><summary>Hint 1</summary> Track `head`, `tail`, and `len` separately so you can distinguish full (`len == N`) from empty (`len == 0`) without sacrificing a slot. </details>
<details><summary>Hint 2</summary> Advance `tail` on `push` and `head` on `pop` using `(idx + 1) % N`, returning `Err(item)` if full to avoid silently dropping data. </details>
<details><summary>Hint 3</summary> In `moving_average`, iterate `0..buf.len` and index `buf.buf[(buf.head + i) % N]` so wrapped buffers yield the exact mean. </details>

### 45 Constant-Time Cryptography & Minimal TLS 1.3 (`p045_constant_time_cryptography_minimal`)

<details><summary>Hint 1</summary> In `ct_eq`, accumulate `diff |= x ^ y` across every byte pair without early returns, then compare `black_box(diff) == 0`. </details>
<details><summary>Hint 2</summary> For `ct_select`, construct an all-ones or all-zeros mask via `0_u8.wrapping_sub(choice as u8)` and blend `(a & mask) | (b & !mask)`. </details>
<details><summary>Hint 3</summary> In `hkdf_expand`, feed `T(i-1) || info || i` into HMAC-SHA256 using an owned `[u8; 32]` previous block so iteration stays borrow-clean. </details>

### 46 Distributed Message Broker (Mini-Kafka) (`p046_distributed_message_broker_mini`)

<details><summary>Hint 1</summary> Roll to a new `LogSegment` with `base_offset = self.next_offset` when the active segment is non-empty and adding the record exceeds `max_segment_bytes`. </details>
<details><summary>Hint 2</summary> On `read(offset)`, use `binary_search_by_key` first on `segments` (`base_offset`) and then on `seg.index` (`offset`) to jump directly near the target record. </details>
<details><summary>Hint 3</summary> Always verify the stored checksum before returning the payload slice so torn or corrupted writes return `None`. </details>

### 47 Time-Series Database (TSDB) (`p047_time_series_database_tsdb`)

<details><summary>Hint 1</summary> Store `t0` raw (64 bits) and `delta1 = t1 - t0` raw (64 bits); for each subsequent timestamp encode `dod = delta - prev_delta`. </details>
<details><summary>Hint 2</summary> Use biased unsigned offsets when writing bucketed delta-of-deltas (`dod + 63`, `dod + 255`, `dod + 2047`) and subtract the same bias on decode. </details>
<details><summary>Hint 3</summary> Use `wrapping_add` / `wrapping_sub` so edge-case signed deltas never trigger debug overflow panics. </details>

### 48 Physically Based (PBR) Monte Carlo Path Tracer (`p048_physically_based_pbr_monte_carlo`)

<details><summary>Hint 1</summary> For each axis in `ray_aabb_intersect`, if `dir.abs() < 1e-12`, reject immediately when the origin lies outside `[bmin, bmax]`; otherwise swap `t0`/`t1` when `inv < 0`. </details>
<details><summary>Hint 2</summary> Clamp `cos_theta` to `[0, 1]` in `fresnel_schlick` so grazing-angle rounding never produces negative or >1 reflectance. </details>
<details><summary>Hint 3</summary> Guard denominators with `.max(1e-12)` in `distribution_ggx` and `geometry_schlick_ggx` to avoid NaNs at zero roughness or perpendicular views. </details>

### 49 Zero-Copy Binary Serialization Framework (Mini-rkyv) (`p049_zero_copy_binary_serialization`)

<details><summary>Hint 1</summary> Compute `rel_offset` as `(payload_start - REL_FIELD_POS) as i32` so the header remains relocatable inside larger buffers. </details>
<details><summary>Hint 2</summary> Pad the output vector to a multiple of 8 bytes using `(total_unpadded + 7) & !7`. </details>
<details><summary>Hint 3</summary> Always use `checked_add` when resolving `REL_FIELD_POS + rel_offset` and `start + len` so malicious offsets cannot wrap around. </details>

### 50 Vector Database & HNSW Nearest-Neighbor Index (`p050_vector_database_hnsw_nearest`)

<details><summary>Hint 1</summary> Guard `cosine_similarity` against zero-norm vectors by returning `0.0` instead of `NaN`. </details>
<details><summary>Hint 2</summary> In `greedy_search_layer`, only move when a neighbor has strictly greater similarity than the current best, preventing cycles on plateaus. </details>
<details><summary>Hint 3</summary> In `search_top_k`, stop expanding once the best remaining candidate is worse than the `ef`-th best result already found, then sort descending and truncate to `k`. </details>

### 51 Tensor Autograd Engine & Neural Network Runtime (`p051_tensor_autograd_engine_neural`)

<details><summary>Hint 1</summary> In `matmul`, hoist `a[i, k]` out of the inner `j` loop so both `b[k, j]` and `out[i, j]` stride sequentially through memory. </details>
<details><summary>Hint 2</summary> Because every node in `Tape` only references earlier indices, iterating `(0..=loss).rev()` is guaranteed to visit consumers before inputs. </details>
<details><summary>Hint 3</summary> Use `+=` (never `=`) when accumulating gradients into input slots so shared variables (like `x * x`) sum all incoming paths. </details>

### 52 SSH Client & Server Implementation (`p052_ssh_client_server_implementation`)

<details><summary>Hint 1</summary> Remember that `packet_length` counts `padding_length` (1) + `payload` + `padding`, NOT the 4-byte length prefix itself or the MAC. </details>
<details><summary>Hint 2</summary> Ensure `(4 + 1 + payload.len() + pad_len) % align == 0` AND `pad_len >= 4` by adding `align` if the initial remainder leaves fewer than 4 bytes. </details>
<details><summary>Hint 3</summary> On decode, verify alignment and the MAC tag over `(key || seq || frame_without_mac)` using a constant-time comparison before trusting `pad_len`. </details>

### 53 Recursive DNS Resolver & Authoritative Server (`p053_recursive_dns_resolver`)

<details><summary>Hint 1</summary> Reject labels longer than 63 bytes during encoding, and reject reserved length prefixes where `(len & 0xC0)` is neither `0x00` nor `0xC0`. </details>
<details><summary>Hint 2</summary> Save `next_offset = Some(pos + 2)` only on the first compression jump so subsequent chained jumps do not overwrite the caller's stream cursor. </details>
<details><summary>Hint 3</summary> Check both `visited.insert(pos)` (catches direct and mutual cycles) and `jumps > MAX_JUMPS` (bounds long pointer chains). </details>

### 54 Static Analysis Linter & Auto-Formatter (`p054_static_analysis_linter_auto`)

<details><summary>Hint 1</summary> Push `Concat(a, b)` children onto the stack in reverse order (`b` first, then `a`) so popping visits `a` before `b`. </details>
<details><summary>Hint 2</summary> `fits` returns `true` as soon as it encounters a `Line` in `Break` mode or a `HardLine`, because the rest of the line is unaffected. </details>
<details><summary>Hint 3</summary> Track the current output column `col` (resetting to `indent` after every newline) and pass `width as isize - col as isize` to `fits`. </details>

### 55 Zero-Dependency LLM Inference Engine (GGUF) (`p055_zero_dependency_llm_inference`)

<details><summary>Hint 1</summary> For each 32-element chunk, compute `max_abs`, set `scale = max_abs / 127.0`, and round each element clamped to `[-127, 127]` (handling all-zero blocks without dividing by zero). </details>
<details><summary>Hint 2</summary> In `matvec_q8_0`, multiply the inner integer-to-float dot sum by `block.scale` once per 32-element block rather than per weight. </details>
<details><summary>Hint 3</summary> In `rms_norm`, compute `inv_rms = 1.0 / (mean_sq + eps).sqrt()` once and scale each element by `inv_rms * weight[i]`. </details>

### 56 Low-Latency Limit Order Book & Matching Engine (`p056_low_latency_limit_order_book`)

<details><summary>Hint 1</summary> Always execute fills at `maker.price`, never `taker.price`, and pop the front maker only when its remaining quantity reaches zero. </details>
<details><summary>Hint 2</summary> Remove a price level immediately once its `VecDeque` becomes empty so `best_bid()` and `best_ask()` stay O(log P) exact. </details>
<details><summary>Hint 3</summary> Guard `submit` against `qty == 0` so zero-sized ghost orders never rest on the book. </details>

### 57 Userspace VPN Tunnel (WireGuard-Style) (`p057_userspace_vpn_tunnel_wireguard`)

<details><summary>Hint 1</summary> Track an explicit `initialized: bool` flag so the very first packet can legally have sequence number `0` and still reject a duplicate `0`. </details>
<details><summary>Hint 2</summary> Never shift a `u64` by `>= 64` (panics in debug, wraps in release): branch explicitly on `diff >= 64` to reset `bitmap = 1`. </details>
<details><summary>Hint 3</summary> For in-window packets (`seq <= max_seq` and `diff < 64`), test `(bitmap & (1_u64 << diff)) != 0` before setting the bit. </details>

### 58 Graph Database & Datalog Query Engine (`p058_graph_database_datalog_query`)

<details><summary>Hint 1</summary> Build `adj: Vec<Vec<usize>>` first, sort and dedup each row, then flatten into `col_idx` while pushing cumulative lengths into `row_ptr`. </details>
<details><summary>Hint 2</summary> Keep `row_ptr.len() == num_nodes + 1` so `neighbors(u)` is always a branch-free slice `&self.col_idx[row_ptr[u]..row_ptr[u + 1]]`. </details>
<details><summary>Hint 3</summary> In `reachable_from`, seed `frontier` with `graph.neighbors(start)` rather than `start` so cycles return `start` only when a non-empty cycle actually exists. </details>

### 59 Geospatial R-Tree Index & Vector Tile Server (`p059_geospatial_r_tree_index_vector`)

<details><summary>Hint 1</summary> Check overlap cleanly with `self.min_x <= other.max_x && self.max_x >= other.min_x && self.min_y <= other.max_y && self.max_y >= other.min_y`. </details>
<details><summary>Hint 2</summary> When a child splits during insertion, recompute the original child's MBR before pushing the sibling so parent bounding boxes stay tight. </details>
<details><summary>Hint 3</summary> If the root splits, wrap both the old root and new sibling inside a brand-new `Node::Internal` root to grow the tree height upward. </details>

### 60 Video Codec & MP4 Container Demuxer (`p060_video_codec_mp4_container_demuxer`)

<details><summary>Hint 1</summary> Use `scale = 0.5 * FRAC_1_SQRT_2` for the DC coefficient (`k == 0`) and `scale = 0.5` for AC coefficients (`k > 0`) so DCT and IDCT are exact inverses. </details>
<details><summary>Hint 2</summary> In `parse_mp4_boxes`, check `total_size < header_len` to reject malformed boxes whose size does not even cover their own header. </details>
<details><summary>Hint 3</summary> Use `checked_add` and `usize::try_from` when advancing past 64-bit `largesize` boxes to avoid integer wraparound on untrusted inputs. </details>

## Tier 4 — Advanced Systems, `unsafe` & Runtime Internals

Full specs: [tiers/tier_4_unsafe_internals.md](tiers/tier_4_unsafe_internals.md)

### 61 Mini Async Runtime (`p061_mini_async_runtime`)

<details><summary>Hint 1</summary> Keep every `RawWakerVTable` function balanced on reference counts: `clone` increments, `wake` and `drop` take ownership and drop, and `wake_by_ref` borrows without decrementing. </details>
<details><summary>Hint 2</summary> Store timers in a `BTreeMap<u64, Vec<Waker>>` keyed by deadline tick so `advance_to(tick)` can drain `..=tick` cleanly and drop the `RefCell` borrow before calling `w.wake()`. </details>
<details><summary>Hint 3</summary> In `Sleep::poll`, check `now >= deadline` before checking `self.registered`, and push the waker only once so repeated polls do not duplicate entries. </details>

### 62 Lock-Free Ring Buffer & Custom Allocator (`p062_lock_free_ring_buffer_custom`)

<details><summary>Hint 1</summary> Pad `head` and `tail` with `#[repr(align(64))]` so the producer and consumer cores do not bounce the same cache line on every push/pop. </details>
<details><summary>Hint 2</summary> Use `Relaxed` for reading your own cursor, `Acquire` when loading the peer's cursor before touching a slot, and `Release` after writing or reading out the `MaybeUninit<T>` slot. </details>
<details><summary>Hint 3</summary> In `Drop for RingInner<T>`, iterate from `head` to `tail` and call `assume_init_drop()` so buffered elements never leak when the channel drops. </details>

### 63 Raft Replicated State Machine (`p063_raft_replicated_state_machine`)

<details><summary>Hint 1</summary> Use 1-based log indices in RPC messages (`0` means empty) and write a small `term_at(index)` helper that returns `0` for index `0`. </details>
<details><summary>Hint 2</summary> Before granting a vote, confirm both `voted_for.is_none() || voted_for == Some(candidate_id)` and that the candidate's `(last_log_term, last_log_index)` is at least as up to date as yours. </details>
<details><summary>Hint 3</summary> Leaders must only advance `commit_index` to entries written in `self.current_term` once replicated on at least `(peers.len() + 1) / 2 + 1` nodes. </details>

### 64 Linux Container Runtime (Mini-Docker) (`p064_linux_container_runtime_mini`)

<details><summary>Hint 1</summary> Trim trailing newlines from cgroups sysfs files before matching `"max"` or checking ASCII digits. </details>
<details><summary>Hint 2</summary> Keep `parse_memory_events` strict about exact two-token lines while skipping blank lines. </details>
<details><summary>Hint 3</summary> Reject relative paths, `..` traversal, zero-byte memory limits, and invalid hostname characters in `validate()`. </details>

### 65 Userspace TCP/IP Stack (RFC 793) (`p065_userspace_tcp_ip_stack_rfc_793`)

<details><summary>Hint 1</summary> Sum 16-bit big-endian words into a `u32`, pad a trailing odd byte as `(last as u32) << 8`, fold carries with `while (sum >> 16) != 0`, and return `!(sum as u16)`. </details>
<details><summary>Hint 2</summary> Build the 12-byte IPv4 pseudo-header as `[src_ip, dst_ip, 0, 6, tcp_len_be]` before running `internet_checksum`. </details>
<details><summary>Hint 3</summary> Remember that `SYN` and `FIN` each consume 1 sequence number, so advance `rcv_nxt` and `snd_nxt` with `wrapping_add(1)`. </details>

### 66 eBPF XDP Packet Filter & Kernel Profiler (`p066_ebpf_xdp_packet_filter_kernel`)

<details><summary>Hint 1</summary> Track both an initialization bitmask (`init_mask: u16`) and a proven minimum packet length (`proven_len: usize`) along the program. </details>
<details><summary>Hint 2</summary> When verifying a forward jump target, conservatively join state at the target using bitwise AND for `init_mask` and `min` for `proven_len`. </details>
<details><summary>Hint 3</summary> On fallthrough after `JmpIfPktTooShort { min_len, target }`, raise `proven_len = proven_len.max(min_len)` because shorter packets took the jump. </details>

### 67 Optimizing Compiler & Native JIT Engine (`p067_optimizing_compiler_native_jit`)

<details><summary>Hint 1</summary> Follow `copies` transitively via a `resolve` helper before checking `consts` or emitting operand references. </details>
<details><summary>Hint 2</summary> Only fold `BinOp::Div` when the divisor is a known non-zero constant; leave `x / 0` intact so semantics match the unoptimized program. </details>
<details><summary>Hint 3</summary> Run `dead_code_elim` in reverse order, maintaining a `live` set of `ValueId`s needed by `Ret` (or side-effecting `Div`). </details>

### 68 FUSE Userspace Filesystem (`p068_fuse_userspace_filesystem`)

<details><summary>Hint 1</summary> Separate file and directory payloads in an enum so type mismatches cleanly map to `FsError::IsDir` or `FsError::NotDir`. </details>
<details><summary>Hint 2</summary> In `write(ino, offset, data)`, resize the buffer with zeros when `offset + data.len() > bytes.len()` to preserve sparse POSIX write semantics. </details>
<details><summary>Hint 3</summary> In `rmdir`, check both that the target is a directory and that its entry map is empty before detaching it from the parent. </details>

### 69 QUIC Transport Protocol Implementation (`p069_quic_transport_protocol`)

<details><summary>Hint 1</summary> The first byte's top two bits (`first >> 6`) encode log2 of the total byte length: `len = 1 << (first >> 6)`. </details>
<details><summary>Hint 2</summary> Mask the first byte with `0x3F` when decoding so the length prefix does not corrupt the integer value. </details>
<details><summary>Hint 3</summary> In `StreamAssembler::push`, ignore bytes at positions `< self.next_offset` and use `entry(pos).or_insert(byte)` so duplicate retransmissions do not disturb buffered data. </details>

### 70 Lock-Free Concurrent Hash Map (`p070_lock_free_concurrent_hash_map`)

<details><summary>Hint 1</summary> Reserve `0` as the empty sentinel key and only allow claiming a slot with `key.compare_exchange(0, new_key, AcqRel, Acquire)`. </details>
<details><summary>Hint 2</summary> If the CAS fails with `Err(actual)` where `actual == new_key`, another thread claimed the slot for the same key—update its value and mark it `LIVE`. </details>
<details><summary>Hint 3</summary> Use a strong mixer like splitmix64 to spread sequential keys evenly across the power-of-two table. </details>

### 71 io_uring Asynchronous Storage & Network Server (`p071_io_uring_asynchronous_storage`)

<details><summary>Hint 1</summary> Do not mark a buffer `UserOwned` inside `complete_next` or `cancel`; only transfer ownership back inside `reap_cqe`. </details>
<details><summary>Hint 2</summary> Keep a side map `cqe_bufs: HashMap<u64, usize>` linking completed `user_data` tokens back to their borrowed buffer ID. </details>
<details><summary>Hint 3</summary> Reject submissions with `RingError::SqFull` when `sq.len() >= sq_capacity` and `BufferInFlight` if the buffer is not `UserOwned`. </details>

### 72 Source-Level Interactive Debugger (`p072_source_level_interactive_debugger`)

<details><summary>Hint 1</summary> In `decode_uleb128`, reject `shift >= 64` and `shift == 63 && (byte & 0x7F) > 1` so 10th-byte overflow cannot silently wrap. </details>
<details><summary>Hint 2</summary> In `decode_sleb128`, sign-extend when `shift < 64 && (byte & 0x40) != 0` using `result |= !0i64 << shift`. </details>
<details><summary>Hint 3</summary> Use `slice::partition_point(|e| e.addr <= target)` for clean O(log n) line-table lookup. </details>

### 73 Native ELF / Mach-O Linker (`p073_native_elf_mach_o_linker`)

<details><summary>Hint 1</summary> Resolve a relocation symbol against the owning object's local map before falling back to the global symbol table. </details>
<details><summary>Hint 2</summary> Check `reloc.offset.checked_add(4)` against `bytes.len()` before indexing so malformed object files return `OutOfBoundsReloc`. </details>
<details><summary>Hint 3</summary> Use `u32::try_from` for `Abs32` and `i32::try_from` for `PcRel32` so truncated displacements fail with `RelocOverflow`. </details>

### 74 Coverage-Guided Fuzzer (Mini-AFL) (`p074_coverage_guided_fuzzer_mini_afl`)

<details><summary>Hint 1</summary> Initialize every byte of `virgin_bits` to `0xFF`, where a `1` bit means that `(edge, bucket)` has not yet been seen. </details>
<details><summary>Hint 2</summary> An index with `(*slot & bucket) != 0` reports `NewEdge` if `*slot == 0xFF` prior to clearing, otherwise `NewBucket`. </details>
<details><summary>Hint 3</summary> Do not downgrade `novelty` from `NewEdge` back to `NewBucket` when later edges in the same trace hit new buckets. </details>

### 75 Dynamic Binary Translator & CPU Emulator (`p075_dynamic_binary_translator_cpu`)

<details><summary>Hint 1</summary> Implement `sign_extend(val, bits)` using `((val << (32 - bits)) as i32) >> (32 - bits)` so I/S/B/J immediates sign-extend cleanly. </details>
<details><summary>Hint 2</summary> Double-check the scrambled B-type (`12|10:5|4:1|11`) and J-type (`20|10:1|11|19:12`) bit positions against the RV32I specification. </details>
<details><summary>Hint 3</summary> Force `self.regs[0] = 0` at the end of every `step` so writes targeting `rd = 0` are silently discarded. </details>

### 76 Continuous eBPF Production Profiler (`p076_continuous_ebpf_production`)

<details><summary>Hint 1</summary> Use a `BTreeMap<String, u64>` so `to_folded()` emits deterministically sorted lines without extra sorting. </details>
<details><summary>Hint 2</summary> When parsing folded text, use `rsplit_once(' ')` so frame names containing spaces (e.g., demangled generics) parse cleanly. </details>
<details><summary>Hint 3</summary> In `top_inclusive`, deduplicate frames per stack using a `BTreeSet<&str>` so recursive functions are not double-counted. </details>

### 77 Software-Defined Radio (SDR) DSP Receiver (`p077_software_defined_radio_sdr_dsp`)

<details><summary>Hint 1</summary> Use `f32::hypot` for magnitude and `imag.atan2(real)` for phase difference so `±π` wraparound never produces spikes. </details>
<details><summary>Hint 2</summary> Compute `curr * conj(prev)` as `real = curr.i * prev.i + curr.q * prev.q` and `imag = curr.q * prev.i - curr.i * prev.q`. </details>
<details><summary>Hint 3</summary> Maintain a running sum in `moving_average` so smoothing runs in O(n) regardless of window width. </details>

### 78 High-Frequency Multicast Feed Handler (`p078_high_frequency_multicast_feed`)

<details><summary>Hint 1</summary> Insert `expected..seq` into `missing` when `seq > expected`, and advance `next_expected = Some(seq + 1)` immediately. </details>
<details><summary>Hint 2</summary> For `seq < expected`, call `self.missing.remove(&seq)`: `true` means `OutOfOrderRecovered`, `false` means `Duplicate`. </details>
<details><summary>Hint 3</summary> Build `missing_ranges` in a single linear pass over the sorted `BTreeSet`, extending `last.end` whenever `seq == last.end + 1`. </details>

### 79 Static Taint & Symbolic Execution Engine (`p079_static_taint_symbolic_execution`)

<details><summary>Hint 1</summary> Simplify children before pattern-matching identities so nested expressions like `(a - a) * secret` collapse cleanly to `0`. </details>
<details><summary>Hint 2</summary> Avoid folding `Div(_, Const(0))` so concrete evaluation still surfaces `SymError::DivisionByZero`. </details>
<details><summary>Hint 3</summary> Evaluate `is_tainted` on `simplify(expr)` so algebraically canceled secrets (such as `secret * 0`) are not falsely flagged. </details>

### 80 Distributed File System (Mini-GFS / Ceph) (`p080_distributed_file_system_mini_gfs`)

<details><summary>Hint 1</summary> Compare `used_a / cap_a` against `used_b / cap_b` via `(used_a as u128) * (cap_b as u128)` to avoid precision loss and division by zero. </details>
<details><summary>Hint 2</summary> Guard capacity checks with `used_bytes.checked_add(chunk_size)` and skip servers with `capacity_bytes == 0` or `!healthy`. </details>
<details><summary>Hint 3</summary> Do two passes over the utilization-sorted eligible list: first collect unique racks, then fill remaining replicas from `leftovers`. </details>

## Tier 5 — Grandmaster Challenges

Full specs: [tiers/tier_5_grandmaster.md](tiers/tier_5_grandmaster.md)

### 81 Preemptive #![no_std] Operating System Kernel (`p081_preemptive_no_std_operating_system`)

<details><summary>Hint 1</summary> On x86_64 with 4-level paging, bits 63..=48 must equal bit 47; arithmetic right-shift `((vaddr as i64) << 16) >> 16` checks and enforces canonical sign extension cleanly. </details>
<details><summary>Hint 2</summary> Each page-table level (PML4, PDPT, PD, PT) consumes 9 bits (`& 0x1ff`) at shifts 39, 30, 21, and 12; the page offset is the low 12 bits (`& 0xfff`). </details>
<details><summary>Hint 3</summary> In `Scheduler::tick`, decrement `remaining_ticks` and increment `slice_used`; exit when work hits zero, or rotate back to the ready queue only when the quantum expires and another task is waiting. </details>

### 82 Type-1 Hypervisor / Virtual Machine Monitor (VMM) (`p082_type_1_hypervisor_virtual_machine`)

<details><summary>Hint 1</summary> Check `size == 0` first and use `checked_add` for `guest_addr + size` so wrap-around ranges near `u64::MAX` return `MemoryError::AddressOverflow`. </details>
<details><summary>Hint 2</summary> Two half-open intervals `[a, a_end)` and `[b, b_end)` overlap if and only if `a < b_end && b < a_end`. </details>
<details><summary>Hint 3</summary> Compute the slice offset relative to `region.guest_addr` only after verifying the entire `[gpa, gpa + len)` fits inside a single region. </details>

### 83 WebAssembly Runtime & Optimizing JIT Compiler (`p083_webassembly_runtime_optimizing_jit`)

<details><summary>Hint 1</summary> WebAssembly numbers parameters first (`0..params.len()`), followed immediately by declared locals (`params.len()..params.len() + locals.len()`). </details>
<details><summary>Hint 2</summary> For `Select`, pop the `I32` condition first, then `else_ty`, then `then_ty`, verify both value types match, and push that type back. </details>
<details><summary>Hint 3</summary> After processing all instructions, the remaining abstract stack must exactly equal `spec.results`. </details>

### 84 Distributed Transactional SQL Database (`p084_distributed_transactional_sql`)

<details><summary>Hint 1</summary> Each key stores a `Vec<(commit_ts, Option<String>)>` appended in strictly increasing timestamp order; `None` represents a committed deletion. </details>
<details><summary>Hint 2</summary> When reading, check the transaction's local write buffer before scanning the key's committed history backward for the latest entry with `ts <= snapshot_ts`. </details>
<details><summary>Hint 3</summary> On `commit`, verify no key in `writes` has a latest committed version strictly newer than `snapshot_ts` before bumping `commit_ts` and appending all writes atomically. </details>

### 85 Deterministic Simulation Testing Engine (`p085_deterministic_simulation_testing`)

<details><summary>Hint 1</summary> Replace seed `0` with a non-zero constant because `XorShift64` has an absorbing fixed point at zero. </details>
<details><summary>Hint 2</summary> Rust's `BinaryHeap` is a max-heap; reverse `Ord` comparisons on `(at, seq)` so the earliest event (and lowest sequence number on ties) pops first. </details>
<details><summary>Hint 3</summary> Only advance `self.now` when popping an event in `step()`, never when scheduling future events. </details>

### 86 Hardware Ray-Tracing & Global Illumination Engine (`p086_hardware_ray_tracing_global`)

<details><summary>Hint 1</summary> When `ray.dir[axis].abs()` is near zero, avoid dividing by zero: miss immediately if `ray.orig[axis]` lies outside `[min, max]`, otherwise leave `[t_min, t_max]` unchanged. </details>
<details><summary>Hint 2</summary> For negative ray directions, swap the computed `t0` and `t1` before intersecting with the running `[t_min, t_max]` interval. </details>
<details><summary>Hint 3</summary> Sort primitives by box centroid (`min + max`) along the widest bounding-box axis before splitting in half to keep subtrees balanced. </details>

### 87 Self-Hosting Systems Programming Language Compiler (`p087_self_hosting_systems_programming`)

<details><summary>Hint 1</summary> Clone the lexical `HashMap` environment when entering `Let` or `Lam` so inner bindings shadow outer names without leaking outward. </details>
<details><summary>Hint 2</summary> In `Eq`, verify both operands have identical types and return `Type::Bool`; in `If`, require a `Bool` condition and matching branch types. </details>
<details><summary>Hint 3</summary> In `App`, check that the callee evaluates to `Type::Fn(param_ty, ret_ty)` before comparing `param_ty` with the argument type. </details>

### 88 Distributed Object Store with Erasure Coding (`p088_distributed_object_store_with`)

<details><summary>Hint 1</summary> Addition and subtraction in `GF(2^8)` are both bitwise XOR (`^`); multiplication shifts left and XORs `0x1d` whenever the high bit `0x80` overflows. </details>
<details><summary>Hint 2</summary> By Fermat's Little Theorem in `GF(2^8)`, every non-zero element `a` satisfies `a^255 = 1`, so `a^254` is its multiplicative inverse. </details>
<details><summary>Hint 3</summary> For two missing shards `x` and `y`, solve `dx ^ dy = p_xy` and `g^x*dx ^ g^y*dy = q_xy` directly: `dx = (q_xy ^ g^y * p_xy) * inv(g^x ^ g^y)`. </details>

### 89 Browser HTML/CSS Layout & GPU Paint Engine (`p089_browser_html_css_layout_gpu_paint`)

<details><summary>Hint 1</summary> Count `#id` in `ids`; `.class`, `[attr]`, and single-colon `:pseudo-class` in `classes`; type identifiers and double-colon `::pseudo-element` in `elements`; ignore `*` and combinators. </details>
<details><summary>Hint 2</summary> Deriving `PartialOrd` and `Ord` on `Specificity` in field order `(ids, classes, elements)` gives exact lexicographic CSS specificity comparison. </details>
<details><summary>Hint 3</summary> When resolving the cascade, break specificity ties in favor of the larger source index via `max_by_key(|(idx, (sel, _))| (parse_specificity(sel), *idx))`. </details>

### 90 Zero-Knowledge Proof (zk-SNARK / STARK) System (`p090_zero_knowledge_proof_zk_snark`)

<details><summary>Hint 1</summary> Cast operands to `u128` inside `mod_mul` so the product `(P - 1)^2` never overflows `u64` before reducing modulo `MOD`. </details>
<details><summary>Hint 2</summary> Perform the bit-reversal permutation before iterative butterfly stages of length `2, 4, 8, ..., n`, with stage root `PRIMITIVE_ROOT^((MOD - 1) / len)`. </details>
<details><summary>Hint 3</summary> For inverse NTT, invert the stage root and multiply every output entry by `mod_inv(n as u64)` at the end. </details>

### 91 Custom rustc Driver & MIR Static Analyzer (`p091_custom_rustc_driver_mir_static`)

<details><summary>Hint 1</summary> Initialize `dom[entry] = {entry}` and `dom[b] = all_reachable_blocks` for every other reachable block; unreachable blocks keep an empty set. </details>
<details><summary>Hint 2</summary> On each iteration, set `dom[b] = {b} ∪ ⋂_{p ∈ reachable_preds(b)} dom[p]` until no set changes. </details>
<details><summary>Hint 3</summary> Guard against unreachable predecessors so a dead block never intersects an empty set into a live block's dominators. </details>

### 92 Byzantine Fault-Tolerant (BFT) Consensus Engine (`p092_byzantine_fault_tolerant_bft`)

<details><summary>Hint 1</summary> For `n` validators, maximum tolerated Byzantine faults is `(n - 1) / 3` and the quorum size is `2 * f + 1`. </details>
<details><summary>Hint 2</summary> Check every vote's `view`, `block_hash`, membership in `ValidatorSet`, and uniqueness before checking `seen.len() >= quorum_size()`. </details>
<details><summary>Hint 3</summary> Equivocation occurs when the same `(view, voter)` signs two distinct `block_hash` values; repeating the exact same vote is not equivocation. </details>

### 93 Distributed Stream Processing Engine (Mini-Flink) (`p093_distributed_stream_processing`)

<details><summary>Hint 1</summary> Map an `event_time` to its tumbling window start via integer division: `(event_time / window_size) * window_size`. </details>
<details><summary>Hint 2</summary> Never let the watermark move backward when out-of-order events arrive with smaller timestamps. </details>
<details><summary>Hint 3</summary> A window `[start, start + window_size)` is ready to emit as soon as `start + window_size <= watermark`. </details>

### 94 GPU Compute Fluid & Particle Physics Engine (`p094_gpu_compute_fluid_particle_physics`)

<details><summary>Hint 1</summary> Use `.floor()` before casting to `i32` so negative positions like `-0.1` map to cell `-1` instead of truncating toward zero. </details>
<details><summary>Hint 2</summary> XOR products of coordinates with large distinct primes (`73_856_093`, `19_349_663`, `83_492_791`) before taking `% table_size` to avoid axis-aligned clustering. </details>
<details><summary>Hint 3</summary> Loop `dx, dy, dz` over `-1..=1` to cover all 27 cells adjacent to (and including) the query cell. </details>

### 95 Hardware-Accelerated Video Transcoder & Compositor (`p095_hardware_accelerated_video`)

<details><summary>Hint 1</summary> Reject incoming frames whenever `pts <= last_emitted` or `frames.contains_key(&pts)` to keep output strictly monotonic. </details>
<details><summary>Hint 2</summary> Use `BTreeMap::pop_first` to extract the minimum-PTS frame in `O(log n)` while updating `last_emitted`. </details>
<details><summary>Hint 3</summary> `flush()` drains all remaining frames at end-of-stream and advances `last_emitted` so post-flush stale frames remain rejected. </details>

### 96 Formal Verification & SMT Solver Engine (`p096_formal_verification_smt_solver`)

<details><summary>Hint 1</summary> Map signed literal `lit` to variable index `lit.unsigned_abs() as usize - 1` and expected truth value `lit > 0`. </details>
<details><summary>Hint 2</summary> Repeat unit propagation until no clause has exactly 1 unassigned literal and 0 true literals; return `false` immediately if any clause has 0 true and 0 unassigned literals. </details>
<details><summary>Hint 3</summary> Always verify returned models independently with `verify_model` to catch sign bugs. </details>

### 97 Autonomous Robotics SLAM & Motion Planner (`p097_autonomous_robotics_slam_motion`)

<details><summary>Hint 1</summary> Use `rem_euclid(2.0 * PI)` to wrap arbitrary angles cleanly into `(-PI, PI]` even for large negative angles. </details>
<details><summary>Hint 2</summary> The inverse of `(x, y, θ)` is `(-(cos θ · x + sin θ · y), sin θ · x - cos θ · y, -θ)` so `p.compose(p.inverse())` equals identity. </details>
<details><summary>Hint 3</summary> The pose-graph residual between nodes `a`, `b` and measurement `z` is `z^-1 * (a^-1 * b)`, which equals `(0, 0, 0)` when the edge is exact. </details>

### 98 Decentralized P2P Mesh & Kademlia DHT Network (`p098_decentralized_p2p_mesh_kademlia`)

<details><summary>Hint 1</summary> Count leading zero bits across the 32 XOR bytes; the first non-zero byte yields `leading_zeros`, mapping to bucket `255 - leading_zeros`. </details>
<details><summary>Hint 2</summary> Ignore the local node's own ID during `insert`; if a peer is already in its bucket, move it to the tail (most-recently seen). </details>
<details><summary>Hint 3</summary> In `closest`, sorting all known peers by the `[u8; 32]` big-endian XOR distance array compares exact 256-bit unsigned integers lexicographically. </details>

### 99 Distributed Build & Remote Execution System (`p099_distributed_build_remote_execution`)

<details><summary>Hint 1</summary> Domain separation (`0x00` for leaves vs. `0x01` for internal nodes) prevents second-preimage attacks where an attacker feeds concatenated child digests as a fake leaf. </details>
<details><summary>Hint 2</summary> On odd tree levels, pair the final node with itself (`hash_node(last, last)`) both when computing the root and when recording its inclusion proof sibling. </details>
<details><summary>Hint 3</summary> Record `(sibling_digest, sibling_is_left)` at each level so `verify_proof` folds `hash_node` in the exact child order. </details>

### 100 Full-Stack Capability-Based Microkernel OS (`p100_full_stack_capability_based`)

<details><summary>Hint 1</summary> Store `(object_id, rights)` behind an `Option` alongside a monotonically increasing `generation` counter in each slot. </details>
<details><summary>Hint 2</summary> In `derive`, require `parent` to contain `Rights::GRANT` and ensure `parent_rights.contains(new_rights)` so delegated tokens can only attenuate, never escalate. </details>
<details><summary>Hint 3</summary> Increment `slot.generation` on `revoke` so even after slot reuse, stale or forged tokens fail validation with `CapError::InvalidToken`. </details>

## Tier God — Frontier of Technology & Knowledge

Full specs: [tiers/tier_god_frontier.md](tiers/tier_god_frontier.md)

### 101 Formally Verified Microkernel with Machine-Checked Proofs (`p101_formally_verified_microkernel_with`)

<details><summary>Hint 1</summary> Represent `Rights::is_subset_of` as boolean implications `(!child || parent)` for each permission bit. </details>
<details><summary>Hint 2</summary> Half-open intervals `[s1, e1)` and `[s2, e2)` overlap iff both are valid and `s1 < e2 && s2 < e1`; adjacent regions sharing only a boundary byte do not overlap. </details>
<details><summary>Hint 3</summary> In `derive_cap`, validate parent existence and `grant` right before checking domain bounds, region validity, containment, and rights subset. </details>

### 102 Fully Homomorphic Encryption (FHE) Compute Engine (TFHE / CKKS) (`p102_fully_homomorphic_encryption_fhe`)

<details><summary>Hint 1</summary> Use `i128` / `u128` intermediates with `rem_euclid` so subtractions and scalar multiplications never overflow or produce negative residues. </details>
<details><summary>Hint 2</summary> Decryption rounds `(phase * t + q / 2) / q` modulo `t` to snap the noisy phase back to the nearest plaintext slot. </details>
<details><summary>Hint 3</summary> For `noise_estimate`, shift raw residue into the centered interval `(-q/2, q/2]` by subtracting `q` whenever `raw > q / 2`. </details>

### 103 Post-Quantum Cryptographic Suite & Hybrid Protocol Stack (`p103_post_quantum_cryptographic_suite`)

<details><summary>Hint 1</summary> Verify `bitrev7` reverses the 7 least-significant bits so `zetas[k] = 17^bitrev7(k) mod 3329` aligns with each butterfly layer. </details>
<details><summary>Hint 2</summary> In `base_mul_ntt`, consecutive pairs use `+gamma` and `-gamma` from `zetas[64 + i]` because `(X^2 - gamma)` splits pairs of `(X^4 - gamma^2)`. </details>
<details><summary>Hint 3</summary> Write `ct_eq` with bitwise XOR-OR accumulation over the full slice so execution never branches on secret byte mismatches. </details>

### 104 Distributed Sparse-MoE & Speculative LLM Inference/Training Fabric (`p104_distributed_sparse_moe_speculative`)

<details><summary>Hint 1</summary> Use `logits[b].total_cmp(&logits[a]).then_with(|| a.cmp(&b))` to sort floats deterministically without panicking on ties. </details>
<details><summary>Hint 2</summary> In `batch_route`, `f_i` is the fraction of routed assignments landing on expert `i`, while `P_i` is the mean full-softmax probability assigned to expert `i`. </details>
<details><summary>Hint 3</summary> For `verify_speculative`, stop at the first index where `draft_tokens[i] != target_tokens[i]` and append `target_tokens[i]` if still within bounds. </details>

### 105 Real-Time 4D Gaussian Splatting & Differentiable GPU Renderer (`p105_real_time_4d_gaussian_splatting`)

<details><summary>Hint 1</summary> Sort a vector of original indices rather than mutating the input slice so `color_grad` maps gradients back to each splat's original position. </details>
<details><summary>Hint 2</summary> Early-exit optimization is valid when `T` falls below a small threshold (e.g., `1e-4`), though keep exact accumulation for matching finite-difference tests. </details>
<details><summary>Hint 3</summary> Pixel center sampling in `render_tile` evaluates coordinates `(x + 0.5, y + 0.5)` in row-major order. </details>

### 106 Fault-Tolerant Quantum Circuit Simulator & Surface-Code QEC Decoder (`p106_fault_tolerant_quantum_circuit`)

<details><summary>Hint 1</summary> Maintain a `tree_adj` adjacency list whenever a new vertex is activated or two disjoint clusters merge so peeling never encounters cycles. </details>
<details><summary>Hint 2</summary> Track cluster parity as `u8` XORed (`^= 1`) during unions; growth terminates as soon as zero active roots have parity `1`. </details>
<details><summary>Hint 3</summary> In the peeling pass, process BFS vertices in reverse discovery order so each node's defect parity is pushed up to its parent via one flipped edge. </details>

### 107 Dependently Typed Proof Assistant & Verified Code Extractor (`p107_dependently_typed_proof_assistant`)

<details><summary>Hint 1</summary> Search `env` in reverse (`env.iter().rev()`) so inner lambda bindings shadow outer variables of the same name. </details>
<details><summary>Hint 2</summary> Stop `subst` from descending under a `Lam` whose `param` equals the substituted variable name. </details>
<details><summary>Hint 3</summary> In call-by-value `step`, reduce the function to a value, then the argument to a value, before beta-reducing `App(Lam, arg)`. </details>

### 108 RISC-V Zero-Knowledge Virtual Machine (zkVM) (`p108_risc_v_zero_knowledge_virtual`)

<details><summary>Hint 1</summary> Force `regs[0] = 0` both before execution and after every instruction write so `Addi { rd: 0, .. }` cannot mutate `x0`. </details>
<details><summary>Hint 2</summary> Use `wrapping_add`, `wrapping_sub`, and `wrapping_mul` to match deterministic modular arithmetic across all 64-bit values. </details>
<details><summary>Hint 3</summary> Check both intra-row (`row.next_pc == expected_next_pc`) and inter-row (`next_row.pc == expected_next_pc`, `next_row.regs == expected_regs`) constraints. </details>

### 109 Neuromorphic Spiking Neural Network (SNN) & Event-Camera Runtime (`p109_neuromorphic_spiking_neural`)

<details><summary>Hint 1</summary> Reset `self.v` to `self.params.v_reset` (not `v_rest`) immediately on spike threshold crossing to model after-hyperpolarization. </details>
<details><summary>Hint 2</summary> In `stdp_delta`, positive `dt_ms` (pre before post) produces LTP `+a_plus * exp(-dt / tau_plus)`, while negative `dt_ms` produces LTD `-a_minus * exp(dt / tau_minus)`. </details>
<details><summary>Hint 3</summary> Guard against empty weight matrices and out-of-bounds pre-synaptic indices in `propagate_spikes`. </details>

### 110 Whole-System Differentiable Multiphysics & Molecular Dynamics Engine (`p110_whole_system_differentiable`)

<details><summary>Hint 1</summary> In symplectic Euler, `x_{t+1}` uses the *newly updated* `v_{t+1}`, so in reverse mode `adj_v += adj_x * dt` must run before `adj_k` and `adj_x` updates. </details>
<details><summary>Hint 2</summary> Initialize the terminal adjoint to `adj_x = x_T - target_x` and `adj_v = 0.0` matching `L = 0.5 * (x_T - target_x)^2`. </details>
<details><summary>Hint 3</summary> Always validate analytical adjoint gradients against central finite differences `(L(k+eps) - L(k-eps)) / (2*eps)`. </details>

### 111 Real-Time Brain-Computer Interface (BCI) Neural Decoder (`p111_real_time_brain_computer_interface`)

<details><summary>Hint 1</summary> Compute one-pole time constants as `RC = 1 / (2 * pi * f_c)`, then `hp_alpha = RC_hp / (RC_hp + dt)` and `lp_alpha = dt / (RC_lp + dt)`. </details>
<details><summary>Hint 2</summary> Save `prev_x`, `prev_hp`, and `prev_lp` inside `BandpassChannel` so every sample runs in constant O(1) time. </details>
<details><summary>Hint 3</summary> Set `cooldown = refractory_samples` on each detected spike so a single wide action potential is never double-counted. </details>

### 112 Autonomous Swarm Consensus & Spatial Mesh Operating System (`p112_autonomous_swarm_consensus_spatial`)

<details><summary>Hint 1</summary> Reject fewer than 3 anchors or ill-conditioned geometry where `|det(A^T A)| < 1e-10` (e.g., collinear beacons). </details>
<details><summary>Hint 2</summary> Be careful with signs in the linearized right-hand side: `(r0^2 - ri^2) + ||pi||^2 - ||p0||^2` matches `2 * (pi - p0) . p`. </details>
<details><summary>Hint 3</summary> Return `None` from `trimmed_mean_consensus` when `estimates.len() <= 2 * trim` so no empty slice is averaged. </details>

### 113 Rust-to-FPGA / ASIC High-Level Synthesis (HLS) Silicon Compiler (`p113_rust_to_fpga_asic_high_level`)

<details><summary>Hint 1</summary> Map sparse node `id` values to dense `0..nodes.len()` slice indices before running Kahn's algorithm. </details>
<details><summary>Hint 2</summary> Each dependency `d` finishes at `start_cycles[d] + nodes[d].latency`, so the earliest start of `u` is the maximum over all `d`. </details>
<details><summary>Hint 3</summary> Return an error immediately if `max_muls_per_cycle == 0` when the DAG contains any `OpKind::Mul` node. </details>

### 114 DNA Data Storage Codec & Error-Correcting Synthesis Pipeline (`p114_dna_data_storage_codec_error`)

<details><summary>Hint 1</summary> Start the encoder and decoder with the exact same virtual previous base (`0` representing `'A'`). </details>
<details><summary>Hint 2</summary> Invert the rotating step with `trit = (cur + 4 - prev - 1) % 4`, rejecting `cur == prev` or `trit >= 3` as invalid input. </details>
<details><summary>Hint 3</summary> Validate that all reads share the same length before computing column-wise majority votes in `consensus_strand`. </details>

### 115 Confidential Computing & Oblivious RAM (ORAM) Enclave Runtime (`p115_confidential_computing_oblivious`)

<details><summary>Hint 1</summary> For a 1-indexed binary tree of height `H`, leaf `l` lives at node index `(1 << H) + l`; shifting right repeatedly walks straight to root `1`. </details>
<details><summary>Hint 2</summary> A node at depth `d` covers `leaf` iff `((1 << H) + leaf) >> (H - d) == node`. </details>
<details><summary>Hint 3</summary> Use `stash.swap_remove(idx)` when evicting a matching block into a bucket, incrementing `idx` only when the block stays in the stash. </details>

### 116 Neuro-Symbolic Program Synthesizer & E-Graph Equality Prover (`p116_neuro_symbolic_program_synthesizer`)

<details><summary>Hint 1</summary> In `rebuild`, collect colliding `(er, root)` pairs into a `merges` vector while iterating, then apply unions after updating `memo` and `classes`. </details>
<details><summary>Hint 2</summary> Always call `self.rebuild()` at the start of `extract_min_cost` so all node children reference canonical roots. </details>
<details><summary>Hint 3</summary> Fixed-point extraction naturally handles cyclic e-graphs because costs strictly increase along recursive operators. </details>

### 117 Photonic & Analog In-Memory Compute Graph Compiler (`p117_photonic_analog_in_memory_compute`)

<details><summary>Hint 1</summary> Return `scale = 1.0` when `max_abs == 0.0` to avoid division by zero on all-zero matrices or vectors. </details>
<details><summary>Hint 2</summary> Clamp rounded integer values to `[-qmax, qmax]` so extreme inputs saturate cleanly instead of wrapping. </details>
<details><summary>Hint 3</summary> Compute SNR in decibels as `10 * log10(sum(ref^2) / sum((ref - noisy)^2))`, returning `f64::INFINITY` on zero error. </details>

### 118 Interplanetary Delay-Tolerant Networking (DTN) Stack (`p118_interplanetary_delay_tolerant`)

<details><summary>Hint 1</summary> Compute departure time on contact `c` as `depart = now.max(c.start)` and skip the contact if `depart >= c.end`. </details>
<details><summary>Hint 2</summary> Use `BinaryHeap<Reverse<(u64, usize)>>` as a min-heap keyed by arrival time, ignoring stale popped entries with `now > best[node]`. </details>
<details><summary>Hint 3</summary> Record `(parent_node, contact)` in a `prev` map whenever an arrival improves so `earliest_arrival` can reconstruct the exact hop sequence. </details>

### 119 Real-Time Nanopore Basecaller & Pan-Genome Graph Aligner (`p119_real_time_nanopore_basecaller_pan`)

<details><summary>Hint 1</summary> In `invert_bwt`, row `0` corresponds to the smallest suffix `'$'`, so `bwt[0]` is always the last character immediately preceding `'$'`. </details>
<details><summary>Hint 2</summary> Use the `C[r]` cumulative counts table plus `Occ[row][r]` prefix counts so `LF(row) = C[r] + Occ[row][r]` runs in O(1). </details>
<details><summary>Hint 3</summary> In `backward_search`, iterate over `pattern` bytes in reverse, shrinking `[lo, hi)` until either the pattern completes or `lo >= hi`. </details>

### 120 Self-Verifying Proof-Carrying Autonomous Operating System (`p120_self_verifying_proof_carrying`)

<details><summary>Hint 1</summary> Check `steps > cert.step_bound` before decoding each instruction, counting `Halt` as a step. </details>
<details><summary>Hint 2</summary> Update abstract stack depth per opcode: `Push`/`Dup` add 1, `Add`/`Sub`/`Pop` remove 1, `Swap` preserves depth (requires >= 2). </details>
<details><summary>Hint 3</summary> Verify peak depth against `cert.max_stack` after every non-halting instruction so transient overflows are caught immediately. </details>

## LeetCode Tier — Algorithmic & Competitive Mastery

Full specs: [tiers/tier_leetcode.md](tiers/tier_leetcode.md)

### LC-01 Two-Pointer & Sliding-Window Pattern Toolkit (`lc_01_two_pointer_sliding_window_pattern`)

<details><summary>Hint 1</summary> For `two_sum_sorted`, widen operands to `i128` before summing and move the left pointer when the sum is too small or the right pointer when it is too large. </details>
<details><summary>Hint 2</summary> Track the last seen index of each `char` in `longest_unique_substring`, advancing `start` only when `prev >= start` so the window never moves backward. </details>
<details><summary>Hint 3</summary> In `min_window_substring`, collect `s.char_indices()` once so every slice `&s[byte_start..byte_end]` lands on valid UTF-8 boundaries; maintain `formed == required` to shrink greedily. </details>

### LC-02 Stack & Monotonic Queue Pattern Library (`lc_02_stack_monotonic_queue_pattern`)

<details><summary>Hint 1</summary> Push indices rather than values onto monotonic stacks and deques so both distance/width calculations and window expiration are trivial. </details>
<details><summary>Hint 2</summary> In `largest_rectangle_histogram`, append a virtual height `0` at index `heights.len()` to flush every remaining bar from the stack in one loop. </details>
<details><summary>Hint 3</summary> In `sliding_window_max`, evict expired indices from the front with `front + k <= i`, pop smaller-or-equal values from the back, and emit the front once `i + 1 >= k`. </details>

### LC-03 Binary Tree Traversal & BST Operations Suite (`lc_03_binary_tree_traversal_bst`)

<details><summary>Hint 1</summary> Use `let mut cur = root;` and `cur = &mut node.left;` to insert iteratively into a BST without fighting the borrow checker or overflowing the stack. </details>
<details><summary>Hint 2</summary> Never validate a BST by comparing only immediate children—pass inherited `Option<i64>` lower and upper bounds down each subtree. </details>
<details><summary>Hint 3</summary> Track both `found_p` and `found_q` during post-order LCA traversal so querying a node that does not exist returns `None` instead of spuriously returning the other node. </details>

### LC-04 HashMap Frequency & Prefix-Sum Query Engine (`lc_04_hashmap_frequency_prefix_sum_query`)

<details><summary>Hint 1</summary> In `subarray_sum_equals_k`, seed the frequency map with `(0, 1)` before scanning so subarrays starting at index `0` are counted automatically. </details>
<details><summary>Hint 2</summary> In `longest_consecutive_sequence`, only walk upward from values `x` where `x - 1` is absent from the `HashSet` (using `checked_sub`/`checked_add` for overflow safety) to guarantee O(n) total work. </details>
<details><summary>Hint 3</summary> Pad `NumMatrix2D.prefix` with an extra zero top row and left column so `sum_region` never needs boundary `if r1 == 0` branches. </details>

### LC-05 Bit Manipulation & Number Theory Primitives (`lc_05_bit_manipulation_number_theory`)

<details><summary>Hint 1</summary> In `mod_pow`, handle `modulus == 1` early and widen both `base` and `result` to `u128` before multiplying so `(modulus - 1)^2` never overflows. </details>
<details><summary>Hint 2</summary> In `sieve_of_eratosthenes`, start crossing out multiples at `p * p` because smaller composite multiples already have a prime factor less than `p`. </details>
<details><summary>Hint 3</summary> Every integer `i` shares all bits except its least significant bit with `i >> 1`, yielding an O(n) table for `count_set_bits_range`. </details>

### LC-06 Graph Traversal, Topological Sort & Bipartite Checker (`lc_06_graph_traversal_topological_sort`)

<details><summary>Hint 1</summary> In Kahn's algorithm, a cycle exists if and only if the emitted topological ordering contains fewer than `n` vertices. </details>
<details><summary>Hint 2</summary> Use a 3-state enum (`Unvisited`, `Visiting`, `Visited`) for directed cycle detection; encountering a `Visiting` vertex means you found a back edge. </details>
<details><summary>Hint 3</summary> Loop over every starting vertex `0..n` in both cycle detection and bipartite coloring so disconnected components are never skipped. </details>

### LC-07 Dynamic Programming Pattern Solver (1D, 2D & Knapsack) (`lc_07_dynamic_programming_pattern_solver`)

<details><summary>Hint 1</summary> Iterate capacity downward (`(w..=capacity).rev()`) for 0/1 knapsack so each item is used at most once, and upward (`coin..=amount`) for unbounded coin change. </details>
<details><summary>Hint 2</summary> In `edit_distance`, swap the two sequences if `ys.len() > xs.len()` so auxiliary memory stays `O(min(|a|, |b|))`. </details>
<details><summary>Hint 3</summary> In `lis_length`, `tails.partition_point(|&t| t < x)` finds the leftmost element `>= x`, maintaining strict monotonicity without duplicates. </details>

### LC-08 Arena-Backed Trie & Prefix Autocomplete Engine (`lc_08_arena_backed_trie_prefix`)

<details><summary>Hint 1</summary> Check `if self.contains(word) { return; }` before incrementing `prefix_count` along the insertion path so duplicate words do not inflate prefix counts. </details>
<details><summary>Hint 2</summary> Factor exact string traversal into a shared `walk(&self, s: &str) -> Option<usize>` helper reused by `contains`, `starts_with`, and `count_prefix`. </details>
<details><summary>Hint 3</summary> In `search_wildcard`, branch across all non-`NONE` entries of `node.children` when encountering `b'.'`, and return `nodes[node_id].is_word` at the end of the pattern. </details>

### LC-09 Disjoint Set Union (DSU) & Minimum Spanning Tree (`lc_09_disjoint_set_union_dsu_minimum`)

<details><summary>Hint 1</summary> Path halving works purely iteratively without recursion or a second compression pass, yet achieves the same amortized `O(alpha(n))` complexity. </details>
<details><summary>Hint 2</summary> Return `false` from `union` when both roots already match so Kruskal's loop can test `if dsu.union(e.u, e.v)` directly. </details>
<details><summary>Hint 3</summary> Handle `n <= 1` explicitly in `kruskal_mst` returning `Some((0, Vec::new()))` so the `chosen.len() == n - 1` check never underflows. </details>

### LC-10 Priority Queue, Sweep-Line & Interval Scheduler (`lc_10_priority_queue_sweep_line_interval`)

<details><summary>Hint 1</summary> Wrap tuples in `std::cmp::Reverse` because `std::collections::BinaryHeap` is a max-heap by default. </details>
<details><summary>Hint 2</summary> In `min_meeting_rooms`, pop every room whose `end <= start` before pushing the new meeting's end time; the peak heap size is the exact room count. </details>
<details><summary>Hint 3</summary> In `least_interval_cooldown`, compute `(max_freq - 1) * (cooldown + 1) + num_max` and take `.max(tasks.len())` to handle cases with zero idle slots. </details>

### LC-11 Generic Segment Tree & Fenwick (BIT) Range-Query Crate (`lc_11_generic_segment_tree_fenwick_bit`)

<details><summary>Hint 1</summary> Initialize `FenwickTree::from_slice` in O(n) by adding each node's value to its immediate parent `idx + (idx & idx.wrapping_neg())`. </details>
<details><summary>Hint 2</summary> In the iterative `SegTree<M>`, keep separate `acc_l` and `acc_r` accumulators so non-commutative monoids (like matrix multiplication or hash strings) fold in exact left-to-right order. </details>
<details><summary>Hint 3</summary> Always call `push` before recursing into children in `LazySegTree`, and recompute the parent sum immediately after returning. </details>

### LC-12 Shortest Paths & Network Flow (Dijkstra, A*, Dinic) (`lc_12_shortest_paths_network_flow`)

<details><summary>Hint 1</summary> Skip stale Dijkstra heap entries with `if dist[u] != Some(d) { continue; }` instead of implementing decrease-key. </details>
<details><summary>Hint 2</summary> When adding an edge in `Dinic`, record both `fwd_rev` and `bwd_rev` before pushing so the residual reverse edge stays O(1) to update. </details>
<details><summary>Hint 3</summary> Advance `self.iter[v] += 1` only when an edge fails to push augmenting flow; keeping `iter` across DFS calls within one BFS phase prevents re-scanning dead edges. </details>

### LC-13 Advanced String Algorithms (KMP, Z, Manacher, SAM) (`lc_13_advanced_string_algorithms_kmp_z`)

<details><summary>Hint 1</summary> After recording a full KMP match at `j == pattern.len()`, fall back to `j = pi[j - 1]` so overlapping matches like `aba` in `ababa` are all found. </details>
<details><summary>Hint 2</summary> In `z_algorithm`, clamp the initial reused length to `(r - i).min(z[i - l])` whenever `i < r` to stay strictly linear. </details>
<details><summary>Hint 3</summary> Compute Manacher's odd (`d1`) and even (`d2`) radii separately without inserting sentinel bytes, using `isize` only for the right boundary `r = -1`. </details>

### LC-14 Bitmask DP, Digit DP & Tree Rerooting Optimizer (`lc_14_bitmask_dp_digit_dp_tree_rerooting`)

<details><summary>Hint 1</summary> Flatten the TSP table into a single `Vec<u64>` of size `(1 << n) * n` for cache locality and zero nested heap allocations. </details>
<details><summary>Hint 2</summary> Skip masks that do not include bit `0` in TSP—fixing the starting city eliminates `n`-fold rotational symmetry. </details>
<details><summary>Hint 3</summary> When rerooting from parent `p` to child `u`, the `subtree[u]` nodes inside `u` get 1 closer while the remaining `n - subtree[u]` nodes get 1 farther: `ans[u] = ans[p] - subtree[u] + (n - subtree[u])`. </details>

### LC-15 Dual-Heap Sliding Median & Persistent Segment Tree (`lc_15_dual_heap_sliding_median`)

<details><summary>Hint 1</summary> Keep both heap tops unpruned as an invariant at the end of every `insert` and `erase` so `median()` is always O(1). </details>
<details><summary>Hint 2</summary> Track logical element counts (`lower_size`, `upper_size`) separately from raw heap lengths because delayed deletions remain buried until they reach the top. </details>
<details><summary>Hint 3</summary> In `PersistentArray`, allocate only `O(log n)` new nodes per `update`, copying the unchanged sibling index verbatim to share subtrees safely. </details>

### LC-16 Link-Cut Trees (Dynamic Forest Connectivity & Path Queries) (`lc_16_link_cut_trees_dynamic_forest`)

<details><summary>Hint 1</summary> A node `x` is the root of its auxiliary Splay tree if its parent is `NONE` or neither `parent.ch[0]` nor `parent.ch[1]` points back to `x`. </details>
<details><summary>Hint 2</summary> In `splay(x)`, collect ancestors up to the auxiliary root and call `push` top-down so child pointers and `rev` flags are completely fresh before performing zig-zig or zig-zag rotations. </details>
<details><summary>Hint 3</summary> To verify an edge exists in `cut(u, v)`, run `make_root(u)` then `find_root(v) == u`; the direct edge exists if and only if `v.parent == u && v.ch[0] == NONE`. </details>

### LC-17 Heavy-Light Decomposition (HLD) & Centroid Decomposition (`lc_17_heavy_light_decomposition_hld`)

<details><summary>Hint 1</summary> Processing nodes in reverse BFS order gives exact post-order subtree sizes without recursion. </details>
<details><summary>Hint 2</summary> When assigning chain positions, keep pushing light children onto a stack and follow `heavy[u]` straight down so every heavy chain occupies one contiguous interval `[pos[head], pos[u]]`. </details>
<details><summary>Hint 3</summary> In `path_sum` and `lca`, always climb the vertex whose chain `head` is deeper—never the vertex whose own `depth` is deeper. </details>

### LC-18 Fast Fourier Transform (FFT / NTT) & Polynomial Algebra (`lc_18_fast_fourier_transform_fft_ntt`)

<details><summary>Hint 1</summary> Use `u128` for butterfly products `(v * w) % NTT_MOD`, and reduce sums/differences with a single branch rather than slow `%` division. </details>
<details><summary>Hint 2</summary> The inverse twiddle factor is `g^(P - 1 - (P - 1) / len) mod P`, and remember to multiply every coefficient by `n^(P - 2) mod P` after the inverse butterfly passes. </details>
<details><summary>Hint 3</summary> Always compute `out_len = a.len() + b.len() - 1` before rounding up to `next_power_of_two()` and truncate the final result back to `out_len`. </details>

### LC-19 Linear-Time Suffix Tree (Ukkonen) & Palindromic Tree (Eertree) (`lc_19_linear_time_suffix_tree_ukkonen`)

<details><summary>Hint 1</summary> Every non-root node created during `push` has a strictly smaller node index for its `link`, so sweeping `i` from `nodes.len() - 1` down to `2` accumulates exact palindrome multiplicities in one linear pass. </details>
<details><summary>Hint 2</summary> Handle `new_len == 1` directly by linking single-character palindromes to the even empty root (index `1`) rather than searching from `odd_root.link`. </details>
<details><summary>Hint 3</summary> Store `first_end` on each node so `longest_palindrome` recovers the exact byte slice offset as `(first_end + 1 - len, len)` without copying substrings. </details>

### LC-20 Computational Geometry Kernel (Convex Hull, Half-Planes & Voronoi) (`lc_20_computational_geometry_kernel`)

<details><summary>Hint 1</summary> Always pop while `cross <= 0` (not `< 0`) in Andrew's Monotone Chain when you want strictly convex vertices without collinear interior points. </details>
<details><summary>Hint 2</summary> In rotating calipers, advance the antipodal pointer `j` while `|cross(h[i], h[i+1], h[j+1])| > |cross(h[i], h[i+1], h[j])|`, and update `best` against both endpoints `h[i]` and `h[i+1]`. </details>
<details><summary>Hint 3</summary> Handle degenerate hulls (`m <= 1` returning `0`, `m == 2` returning `dist2(h[0], h[1])`) before entering the rotating-calipers loop. </details>

## Algorithms Hall of Fame — 40 Landmark Algorithms

Full specs: [tiers/tier_algorithms_hof.md](tiers/tier_algorithms_hof.md)

### ALG-01 Dijkstra, Bidirectional Dijkstra & A* Search (`alg_01_dijkstra_bidirectional_dijkstra_a`)

<details><summary>Hint 1</summary> Build CSR arrays in two passes: count out-degrees to compute prefix-sum `row_offsets`, then copy a cursor slice to scatter targets and weights. </details>
<details><summary>Hint 2</summary> Push duplicate entries into `BinaryHeap<Reverse<(dist, node)>>` on relaxation and immediately `continue` when a popped distance exceeds the recorded best distance. </details>
<details><summary>Hint 3</summary> For bidirectional Dijkstra, alternate expanding the smaller frontier minimum and stop once `top_forward + top_backward >= best_meet_distance`. </details>

### ALG-02 Quicksort, Timsort & Pattern-Defeating Quicksort (pdqsort) (`alg_02_quicksort_timsort_pattern`)

<details><summary>Hint 1</summary> Maintain the 3-way partition invariants `[0..lt) < pivot`, `[lt..i) == pivot`, `[i..=gt]` unexamined, and `(gt..len) > pivot` while guarding `gt == 0` against underflow. </details>
<details><summary>Hint 2</summary> Use strict inequality (`<`) when scanning descending runs before calling `reverse()` so equal elements never swap relative order. </details>
<details><summary>Hint 3</summary> Only copy the left half `[left..mid]` into the reusable `scratch` buffer during merge; elements remaining in `[mid..right]` are already in place. </details>

### ALG-03 Red-Black Tree & AVL Self-Balancing Maps (`alg_03_red_black_tree_avl_self_balancing`)

<details><summary>Hint 1</summary> Represent empty child links as `Option<usize>` with height `0`, and compute `update_height(idx) = 1 + max(h(left), h(right))` after every rotation. </details>
<details><summary>Hint 2</summary> Check the child's balance factor sign before rotating: if `bf(idx) > 1` and `bf(left) < 0`, rotate left on `left` first (LR case), then rotate right on `idx`. </details>
<details><summary>Hint 3</summary> Pass `(min, max)` optional key bounds through `check_subtree` to verify the global BST invariant, not just local parent-child order. </details>

### ALG-04 PageRank & HITS Link-Analysis Engine (`alg_04_pagerank_hits_link_analysis_engine`)

<details><summary>Hint 1</summary> Separate dangling-node mass collection from outgoing edge scattering so every iteration preserves total probability mass `sum(rank) == 1.0`. </details>
<details><summary>Hint 2</summary> Reuse two `Vec<f64>` buffers (`rank` and `next`) with `std::mem::swap` to avoid per-iteration heap allocations. </details>
<details><summary>Hint 3</summary> For HITS, always L2-normalize `auth` after accumulating from `hubs`, and normalize `next_hubs` after accumulating from `auth` to prevent floating-point overflow. </details>

### ALG-05 Cooley-Tukey Fast Fourier Transform (FFT) (`alg_05_cooley_tukey_fast_fourier`)

<details><summary>Hint 1</summary> Validate `n.is_power_of_two()` upfront (returning `Err(FftError::NotPowerOfTwo(n))`) and treat lengths `0` and `1` as no-ops. </details>
<details><summary>Hint 2</summary> Swap only when `i < j` during the bit-reversal loop so each pair is swapped once instead of twice. </details>
<details><summary>Hint 3</summary> Keep a single `sign` variable (`-1.0` forward, `+1.0` inverse) so both transforms share the exact same butterfly routine. </details>

### ALG-06 Zstandard (Zstd) & Finite State Entropy (tANS) (`alg_06_zstandard_zstd_finite_state`)

<details><summary>Hint 1</summary> Normalize counts so every present symbol gets frequency at least `1`, then adjust the highest-frequency symbol(s) until the sum equals exactly `4096`. </details>
<details><summary>Hint 2</summary> Encode symbols in reverse order (`.iter().rev()`) and emit bytes into a `Vec<u8>`, then pop from the back while decoding forward. </details>
<details><summary>Hint 3</summary> Cast `x` and `x_max` to `u64` during the renormalization threshold check to stay safe when a single symbol has frequency `4096`. </details>

### ALG-07 LZ4 & Snappy Ultra-Fast Compressors (`alg_07_lz4_snappy_ultra_fast_compressors`)

<details><summary>Hint 1</summary> Guard the main loop with `while pos + MIN_MATCH <= input.len()` so inputs shorter than 4 bytes emit cleanly as a literal-only tail sequence. </details>
<details><summary>Hint 2</summary> Remember that the final sequence in an LZ4 block has literals only—stop immediately after copying literals if `pos == compressed.len()`. </details>
<details><summary>Hint 3</summary> Do not use `copy_from_slice` for match copies when `offset < match_len`; overlapping copies must read previously written output bytes. </details>

### ALG-08 Deflate (zlib/gzip) & Brotli Compressor (`alg_08_deflate_zlib_gzip_brotli`)

<details><summary>Hint 1</summary> Handle the degenerate 0-symbol and 1-symbol Huffman cases explicitly: empty inputs yield all zeros, and a single non-zero symbol receives bit-length `1`. </details>
<details><summary>Hint 2</summary> In `canonical_huffman_codes`, compute `code = (code + bl_count[bits - 1]) << 1` for `bits = 1..=max_bits`, then assign incrementing codes per symbol length. </details>
<details><summary>Hint 3</summary> Keep `a` initialized to `1` and `b` initialized to `0` in `adler32`, packing the final checksum as `(b << 16) | a`. </details>

### ALG-09 Burrows-Wheeler Transform (bzip2 Pipeline) (`alg_09_burrows_wheeler_transform_bzip2`)

<details><summary>Hint 1</summary> Compute `last_col[row] = input[(start + n - 1) % n]` and record `primary_idx = row` where `start == 0`. </details>
<details><summary>Hint 2</summary> Build `lf[i] = starts[b] + seen[b]` where `starts` is the cumulative histogram of `last_col`, then walk backward from `primary_idx` filling `out[n-1]` down to `out[0]`. </details>
<details><summary>Hint 3</summary> In MTF encode and decode, `alphabet[..=pos].rotate_right(1)` cleanly shifts the accessed byte to index `0` in one slice operation. </details>

### ALG-10 AES-GCM & ChaCha20-Poly1305 AEAD (`alg_10_aes_gcm_chacha20_poly1305_aead`)

<details><summary>Hint 1</summary> Use `wrapping_add` and `rotate_left` on `u32` everywhere so arithmetic matches the 32-bit modular spec in both debug and release builds. </details>
<details><summary>Hint 2</summary> Always save the initial 16-word matrix before the 20 rounds and add it back word-for-word afterward; omitting the feedforward breaks invertibility resistance and test vectors. </details>
<details><summary>Hint 3</summary> Parse key and nonce bytes with `u32::from_le_bytes` and serialize the final block with `to_le_bytes`. </details>

### ALG-11 RSA Cryptosystem & Miller-Rabin Primality (`alg_11_rsa_cryptosystem_miller_rabin`)

<details><summary>Hint 1</summary> Handle `modulus == 1` returning `0` in `mod_pow`, and reduce `base %= modulus` before entering the binary exponentiation loop. </details>
<details><summary>Hint 2</summary> In `mod_inv`, run the Extended Euclidean Algorithm in `i128` so subtraction cannot underflow, and normalize the result with `rem_euclid(modulus as i128)`. </details>
<details><summary>Hint 3</summary> Factor `n - 1 = d * 2^s` with `n - 1`'s `trailing_zeros()`, then check `x == 1 || x == n - 1` before squaring up to `s - 1` times. </details>

### ALG-12 Elliptic Curve Diffie-Hellman (X25519 / Ed25519) (`alg_12_elliptic_curve_diffie_hellman`)

<details><summary>Hint 1</summary> Clamp the scalar per RFC 7748 (`k[0] &= 248; k[31] &= 127; k[31] |= 64`) and mask off bit 255 of the incoming `u`-coordinate (`o[15] &= 0x7FFF`). </details>
<details><summary>Hint 2</summary> Run carry propagation (`car25519`) twice after multiplication and three times before canonical serialization; subtract `p` conditionally twice to map `[0, 2p)` into `[0, p)`. </details>
<details><summary>Hint 3</summary> In the Montgomery ladder, keep `swap ^= kt` before calling `sel25519` and finish with a final unswap using `swap` before computing `x2 * z2^-1`. </details>

### ALG-13 SHA-256, Keccak (SHA-3) & BLAKE3 (`alg_13_sha_256_keccak_sha_3_blake3`)

<details><summary>Hint 1</summary> Check `if self.buf_len > 56` *after* appending `0x80`: when true, zero-pad and compress the current block first, then write the 64-bit length into a fresh block. </details>
<details><summary>Hint 2</summary> Double-check the difference between message-schedule lowercase `σ0` (rotr 7, rotr 18, shr 3) / `σ1` (rotr 17, rotr 19, shr 10) and compression uppercase `Σ0` (rotr 2, rotr 13, rotr 22) / `Σ1` (rotr 6, rotr 11, rotr 25). </details>
<details><summary>Hint 3</summary> Use `u32::wrapping_add` throughout and serialize the final 8 words with `to_be_bytes()`. </details>

### ALG-14 Reed-Solomon & LDPC Error-Correcting Codes (`alg_14_reed_solomon_ldpc_error_correcting`)

<details><summary>Hint 1</summary> In `gf_mul`, capture `let carry = a & 0x80 != 0` *before* shifting `a <<= 1`, then XOR with `0x1d` when `carry` is set. </details>
<details><summary>Hint 2</summary> Remember that in characteristic 2, subtraction equals addition (XOR), so `(x - root)` is represented as `[1, root]`. </details>
<details><summary>Hint 3</summary> Evaluating syndromes at `2^0, 2^1, ..., 2^(nsym-1)` via Horner's method must produce all zeros for every uncorrupted codeword. </details>

### ALG-15 Viterbi & Baum-Welch (Hidden Markov Models) (`alg_15_viterbi_baum_welch_hidden_markov`)

<details><summary>Hint 1</summary> In `log_sum_exp`, subtract the maximum finite element before calling `.exp()` and guard against all-`-inf` slices so you never compute `inf - inf = NaN`. </details>
<details><summary>Hint 2</summary> Swap two 1D score buffers (`prev_dp`, `curr_dp`) across time steps; only the integer `backptr` table needs `O(T * S)` storage. </details>
<details><summary>Hint 3</summary> Sanity-check that `forward_log_prob(obs) >= viterbi(obs).1` always holds, since the sum of all path probabilities bounds the single best path. </details>

### ALG-16 Kalman Filter, EKF & Particle Filter (`alg_16_kalman_filter_ekf_particle_filter`)

<details><summary>Hint 1</summary> Guard the degenerate case `self.variance + measurement_var == 0.0` so a zero-uncertainty state plus exact measurement never divides by zero. </details>
<details><summary>Hint 2</summary> Check the limiting behavior: `measurement_var == 0` yields `K = 1` (trust sensor completely), while `measurement_var -> ∞` yields `K -> 0` (trust prediction). </details>
<details><summary>Hint 3</summary> Notice that the posterior variance strictly decreases on every update with positive finite `measurement_var`. </details>

### ALG-17 Simplex & Interior-Point Linear Programming (`alg_17_simplex_interior_point_linear`)

<details><summary>Hint 1</summary> Put `-c[j]` in the bottom objective row so improving directions are strictly negative (`tab[m][j] < -EPS`) and the RHS bottom corner holds the current objective value directly. </details>
<details><summary>Hint 2</summary> Apply a small tolerance `EPS = 1e-9` on reduced costs, positive pivot denominators, and ratio tie-breaking to avoid floating-point cycling. </details>
<details><summary>Hint 3</summary> When reading out the optimal primal vector, only basic variables with index `< n` contribute; non-basic decision variables remain `0.0`. </details>

### ALG-18 Backpropagation, SGD & AdamW Optimizer (`alg_18_backpropagation_sgd_adamw`)

<details><summary>Hint 1</summary> Because every node is appended after its inputs, iterating `(0..=root.0).rev()` visits every node strictly after all nodes that depend on it. </details>
<details><summary>Hint 2</summary> Always *add* (`+=`) into parent gradients instead of overwriting (`=`), or expressions like `x * x + x` will lose gradient paths. </details>
<details><summary>Hint 3</summary> In `AdamW::step`, decay `params[i]` directly by `lr * weight_decay * params[i]` without mixing weight decay into the gradient `g` fed to `m` and `v`. </details>

### ALG-19 FlashAttention (IO-Aware Exact Attention) (`alg_19_flashattention_io_aware_exact`)

<details><summary>Hint 1</summary> Handle the first unmasked tile cleanly by setting `alpha = 0.0` when `m_run[r]` is still `-inf`, avoiding `(-inf) - (-inf) = NaN`. </details>
<details><summary>Hint 2</summary> When `causal` is true, skip any `K`/`V` tile where `kv_start > q_end - 1` and mask individual entries where `j > i` before updating `m_tile`. </details>
<details><summary>Hint 3</summary> Normalize `o_acc[r]` by `1.0 / l_run[r]` only once after the inner `K`/`V` tile loop completes for that `Q` block. </details>

### ALG-20 K-Means++, DBSCAN & KD-Tree Clustering (`alg_20_k_means_dbscan_kd_tree_clustering`)

<details><summary>Hint 1</summary> Seed `xorshift64*` with a non-zero fallback if `seed == 0`, because xorshift gets stuck in the all-zero fixed point. </details>
<details><summary>Hint 2</summary> Handle the `total == 0.0` edge case in K-Means++ (e.g. duplicate points) by falling back to a uniform pick so sampling never stalls. </details>
<details><summary>Hint 3</summary> Guard centroid updates with `if counts[ci] > 0` so an empty cluster does not produce `NaN` from division by zero. </details>

### ALG-21 Gradient Boosted Decision Trees (XGBoost / LightGBM) (`alg_21_gradient_boosted_decision_trees`)

<details><summary>Hint 1</summary> Apply L1 soft-thresholding symmetrically: subtract `alpha` when `g > alpha`, add `alpha` when `g < -alpha`, and clamp to `0.0` inside `[-alpha, alpha]`. </details>
<details><summary>Hint 2</summary> Compute `right = total.sub(left)` in O(1) during the left-to-right histogram scan instead of re-summing the right partition. </details>
<details><summary>Hint 3</summary> Only accept a split candidate when both children satisfy `hess >= min_child_hess` and net gain after subtracting `gamma` is strictly positive. </details>

### ALG-22 Monte Carlo Tree Search (MCTS & UCB1) (`alg_22_monte_carlo_tree_search_mcts_ucb1`)

<details><summary>Hint 1</summary> Always return `f64::INFINITY` from `ucb1` when `visits == 0` so every expanded child is sampled at least once before exploiting. </details>
<details><summary>Hint 2</summary> Record `player_who_moved` on each node at expansion time so backpropagation credits `1.0` to wins by the player who entered that node, `0.5` to draws, and `0.0` to losses. </details>
<details><summary>Hint 3</summary> Pick the final root move by highest visit count (robust child) rather than highest average value to avoid noise-inflated rare branches. </details>

### ALG-23 Paxos & Multi-Paxos Distributed Consensus (`alg_23_paxos_multi_paxos_distributed`)

<details><summary>Hint 1</summary> In `Acceptor::handle`, promise strictly greater ballots (`ballot > p`) on `Prepare`, and accept greater-or-equal ballots (`ballot >= p`) on `Accept`. </details>
<details><summary>Hint 2</summary> Deduplicate `Promise` and `Accepted` sender IDs inside `Proposer` so replayed or duplicated network packets cannot fabricate a quorum. </details>
<details><summary>Hint 3</summary> Once a quorum of `Promise` messages arrives, adopt the value associated with the highest `accepted` ballot across those promises; fall back to the proposer's own value only if all promises returned `None`. </details>

### ALG-24 Consistent Hashing, Jump Hash & Maglev (`alg_24_consistent_hashing_jump_hash`)

<details><summary>Hint 1</summary> In `jump_consistent_hash`, use wrapping 64-bit multiplication (`2_862_933_555_777_941_757`) and addition of `1`, then compute `j = ((b + 1) as f64 * (f64::from(1u32 << 31) / (((key >> 33) + 1) as f64))) as i64`. </details>
<details><summary>Hint 2</summary> Mix FNV-1a with a SplitMix64 finalizer when placing virtual nodes so sequentially named servers (`node-a`, `node-b`) scatter uniformly around the `u64` circle. </details>
<details><summary>Hint 3</summary> Use `ring.range(pos..).next().or_else(|| ring.iter().next())` to wrap cleanly from the end of the `BTreeMap` back to the lowest hash slot. </details>

### ALG-25 MapReduce & Multi-Way External Merge Sort (`alg_25_mapreduce_multi_way_external_merge`)

<details><summary>Hint 1</summary> Include `run_idx` as a deterministic tie-breaker in your heap wrapper so equal elements are ordered stably without requiring `V: Ord` in `merge_and_reduce`. </details>
<details><summary>Hint 2</summary> Hold the active `(key, acc_value)` outside `out` during `merge_and_reduce` and emit it only when the popped key changes, avoiding awkward in-place value swaps. </details>
<details><summary>Hint 3</summary> Pre-allocate the output vector with the sum of run lengths in `k_way_merge` to avoid repeated reallocations. </details>

### ALG-26 Myers Diff & Patience Diff Engine (`alg_26_myers_diff_patience_diff_engine`)

<details><summary>Hint 1</summary> Shift diagonal index `k` by `offset = n + m` so negative diagonals `-d..=d` index safely into a contiguous `Vec<isize>` of length `2 * max + 1`. </details>
<details><summary>Hint 2</summary> Choose moving down (`x = v[k + 1]`, insertion) when `k == -d`, or when `k != d && v[k - 1] < v[k + 1]`; otherwise move right (`x = v[k - 1] + 1`, deletion). </details>
<details><summary>Hint 3</summary> During backtracking, record diagonal snake moves (`Equal`) while `x > prev_x && y > prev_y`, then emit the single edit step when `d > 0`, and reverse the collected edits at the end. </details>

### ALG-27 Aho-Corasick & Boyer-Moore-Horspool (`alg_27_aho_corasick_boyer_moore_horspool`)

<details><summary>Hint 1</summary> Set every absent root transition `nodes[0].next[c]` to `Some(0)` before starting the BFS so the failure-link walk always terminates cleanly. </details>
<details><summary>Hint 2</summary> When computing `nodes[v].fail`, start at `nodes[u].fail` and follow failure links until a transition on byte `c` exists, then inherit that target's `outputs` vector. </details>
<details><summary>Hint 3</summary> Track each pattern's byte length in `patterns_len` so `start = end - patterns_len[pid]` recovers overlapping match offsets immediately. </details>

### ALG-28 Smith-Waterman & FM-Index Sequence Aligner (`alg_28_smith_waterman_fm_index_sequence`)

<details><summary>Hint 1</summary> Clamp every cell's score to `0` (`Dir::Stop`); that single rule turns global Needleman-Wunsch into local Smith-Waterman. </details>
<details><summary>Hint 2</summary> Record `(best_i, best_j)` whenever a cell strictly exceeds `best_score`, and stop traceback as soon as `dp[i][j] == 0`. </details>
<details><summary>Hint 3</summary> Push characters onto `rev_a`/`rev_b` during traceback (using `b'-'` for gaps) and reverse both vectors once before returning `LocalAlignment`. </details>

### ALG-29 Baseline JPEG Encoder & Decoder (2D DCT) (`alg_29_baseline_jpeg_encoder_decoder_2d`)

<details><summary>Hint 1</summary> Use scaling factor `alpha(0) = FRAC_1_SQRT_2` and `alpha(k) = 1.0` for `k > 0`, multiplied by `0.25` in both DCT and IDCT to make the transform strictly orthonormal (preserving Parseval energy). </details>
<details><summary>Hint 2</summary> In `dct2_8x8`, sum over spatial `(x, y)` weighted by `cos((2x+1)u*PI/16) * cos((2y+1)v*PI/16)`; in `idct2_8x8`, move `alpha(u) * alpha(v)` inside the frequency sum. </details>
<details><summary>Hint 3</summary> Make `zigzag_scan` read `block[ZIGZAG_ORDER[dst]]` and `zigzag_unscan` write `out[ZIGZAG_ORDER[src]] = scanned[src]`. </details>

### ALG-30 Bresenham, Xiaolin Wu & Scanline Rasterizer (`alg_30_bresenham_xiaolin_wu_scanline`)

<details><summary>Hint 1</summary> For all-octant Bresenham, store `dx = (x1 - x0).abs()`, `dy = -(y1 - y0).abs()`, and `err = dx + dy`, then compare `e2 = 2 * err` against both `dy` and `dx` independently. </details>
<details><summary>Hint 2</summary> Stop the loop after pushing `(x0, y0)` when `x0 == x1 && y0 == y1` so degenerate single-point segments emit exactly one pixel. </details>
<details><summary>Hint 3</summary> In `midpoint_circle`, increment `y` every step, add `2 * y + 1` when `d < 0`, or decrement `x` and add `2 * (y - x) + 1` otherwise, while `x >= y`. </details>

### ALG-31 Marching Cubes & Dual Contouring (`alg_31_marching_cubes_dual_contouring`)

<details><summary>Hint 1</summary> Guard against flat edges in `interpolate_edge` where `(v1 - v0).abs() < 1e-12` by returning the midpoint `t = 0.5` instead of dividing by zero. </details>
<details><summary>Hint 2</summary> Skip cells with mask `0` (all below `iso`) or `15` (all above `iso`) immediately, and compute the four edge crossings once per active cell. </details>
<details><summary>Hint 3</summary> Resolve diagonal saddle cases (`mask == 5` and `mask == 10`) using the cell center average `0.25 * (v0 + v1 + v2 + v3)` compared against `iso`. </details>

### ALG-32 Bowyer-Watson Delaunay Triangulation (`alg_32_bowyer_watson_delaunay`)

<details><summary>Hint 1</summary> Translate all coordinates relative to `c` in `orient2d` and relative to `d` in `incircle` before multiplying in `i128` to reduce intermediate magnitude and simplify determinants. </details>
<details><summary>Hint 2</summary> In `incircle`, check `orient2d(a, b, c)` first: return `0` for degenerate collinear triangles, and negate the determinant if `orient < 0` so strictly-inside tests are always `> 0`. </details>
<details><summary>Hint 3</summary> Return squared radius `r2` from `circumcircle` to avoid an unnecessary `sqrt` during Bowyer-Watson bad-triangle checks. </details>

### ALG-33 Strassen Matrix Multiply & Karatsuba BigInt (`alg_33_strassen_matrix_multiply_karatsuba`)

<details><summary>Hint 1</summary> Use base `1_000_000_000` (9 decimal digits per limb): `BASE * BASE` is `10^18`, which leaves ample headroom inside `u128` during schoolbook accumulation. </details>
<details><summary>Hint 2</summary> Always trim trailing zero limbs after subtraction and carry propagation so canonical representation holds and zero is the empty slice. </details>
<details><summary>Hint 3</summary> Handle uneven operand lengths gracefully by slicing `..m.min(len)` for the low half and `&[]` when `len <= m` for the high half. </details>

### ALG-34 LU, QR & Singular Value Decomposition (SVD) (`alg_34_lu_qr_singular_value_decomposition`)

<details><summary>Hint 1</summary> When swapping rows during partial pivoting, swap the entire row (including already-computed `L` multipliers in columns `0..k`) so `PA = LU` remains exact. </details>
<details><summary>Hint 2</summary> Apply `perm` during forward substitution by reading `b[factor.perm[i]]` as the right-hand side instead of permuting `b` into an extra buffer. </details>
<details><summary>Hint 3</summary> Track `sign = -sign` on every actual row swap (`pivot_row != k`) so `lu_det` produces the true signed determinant. </details>

### ALG-35 Adaptive Runge-Kutta (RK45 / Dormand-Prince) (`alg_35_adaptive_runge_kutta_rk45_dormand`)

<details><summary>Hint 1</summary> Divide the difference `|y_two - y_big|` by `2^4 - 1 = 15` to estimate the local error of the two half-steps, and add `(y_two - y_big) / 15` for Richardson extrapolation. </details>
<details><summary>Hint 2</summary> Clamp step-size adjustment factors (e.g., `[0.2, 4.0]` on accept, `[0.1, 0.5]` on reject) to prevent wild oscillations on stiff transients. </details>
<details><summary>Hint 3</summary> Always clamp the final step `h = t_end - t` when `t + h > t_end` so integration lands on the exact target time. </details>

### ALG-36 Hungarian Algorithm & Edmonds' Blossom (`alg_36_hungarian_algorithm_edmonds`)

<details><summary>Hint 1</summary> Initialize `minv` to a large safe sentinel like `i64::MAX / 4` instead of `i64::MAX` so subtracting potentials never overflows. </details>
<details><summary>Hint 2</summary> Use column `0` as a virtual root sentinel (`p[0] = i`) so the augmenting-path loop terminates cleanly when reaching an unmatched column (`p[j0] == 0`). </details>
<details><summary>Hint 3</summary> Recompute the final total cost directly from `costs[r][assignment[r]]` after extracting `assignment` so negative and shifted costs always yield the exact sum. </details>

### ALG-37 Knuth's Algorithm X & Dancing Links (DLX) (`alg_37_knuth_s_algorithm_x_dancing_links`)

<details><summary>Hint 1</summary> Always traverse `uncover` in the exact reverse order of `cover` (up instead of down, left instead of right) so restored links match the exact pre-cover topology. </details>
<details><summary>Hint 2</summary> When removing a candidate column in `search`, check `self.size[best_c] == 0` immediately to backtrack before allocating or looping. </details>
<details><summary>Hint 3</summary> Keep column header indices 1-based internally (`c = c_zero + 1`) so node `0` unambiguously marks the sentinel root. </details>

### ALG-38 Earley & CYK General Context-Free Parsers (`alg_38_earley_cyk_general_context_free`)

<details><summary>Hint 1</summary> Index the table as `table[span_len - 1][start]` so the final acceptance check is simply `table[n - 1][0].contains(grammar.start.as_str())`. </details>
<details><summary>Hint 2</summary> Borrow rule LHS strings (`&str`) inside the DP table instead of cloning `String`s on every matched split to keep allocations minimal. </details>
<details><summary>Hint 3</summary> Remember that strict CNF without an `S -> ε` rule rejects empty token slices immediately. </details>

### ALG-39 Hindley-Milner Type Inference (Algorithm W) (`alg_39_hindley_milner_type_inference`)

<details><summary>Hint 1</summary> Always call `self.find` on both operands at the top of `unify`, and check `(Var(x), Var(y)) if x == y` before running the occurs check. </details>
<details><summary>Hint 2</summary> Call `self.find` inside `occurs` as well so indirect variable chains (`a -> b -> (a -> Int)`) are caught before binding. </details>
<details><summary>Hint 3</summary> Update `self.parents[x] = Some(root)` during `find` for path compression, keeping deep substitution chains flat. </details>

### ALG-40 Robin Hood Hashing & SwissTable (hashbrown) (`alg_40_robin_hood_hashing_swisstable`)

<details><summary>Hint 1</summary> Use `DefaultHasher` and store the 64-bit `hash` inside each `Entry` so resizing avoids rehashing keys and comparisons short-circuit before calling `Eq`. </details>
<details><summary>Hint 2</summary> Early termination in `get` and `remove` (`e.dist < dist => return None`) depends strictly on maintaining the Robin Hood invariant on every insert and backward shift. </details>
<details><summary>Hint 3</summary> During backward-shift delete, shift entries backward only while `next.dist > 0` and decrement each moved entry's `dist` by `1`; stop at `None` or `dist == 0`. </details>

### ALG-41 HyperLogLog & Flajolet-Martin Cardinality Sketches (`alg_41_hyperloglog_flajolet_martin_cardinality`)

<details><summary>Hint 1</summary> Use the low p bits of the hash as the register index and leading zeros of the remaining bits as rank. </details>
<details><summary>Hint 2</summary> Switch to linear counting when the raw estimate is at most 2.5m and some registers are still zero. </details>
<details><summary>Hint 3</summary> Merging is a register-wise maximum; clear() resets the sketch for reuse. </details>


### ALG-42 Count-Min Sketch & Misra-Gries Heavy Hitters (`alg_42_count_min_sketch_misra_gries_heavy_hitters`)

<details><summary>Hint 1</summary> Use independent hash rows for Count-Min estimates and take the minimum across rows. </details>
<details><summary>Hint 2</summary> In Misra-Gries, increment a counter; when the table reaches k, decrement every counter and delete zeros. </details>
<details><summary>Hint 3</summary> Both structures accept pre-hashed keys for deterministic composition. </details>


### ALG-43 Cuckoo Hashing & Hopscotch Hashing (`alg_43_cuckoo_hashing_hopscotch_hashing`)

<details><summary>Hint 1</summary> For cuckoo hashing, keep probing when both candidate slots are occupied by evicting one entry and retrying. </details>
<details><summary>Hint 2</summary> Rehash by doubling capacity once an insertion chain fails or the load-factor threshold is crossed. </details>
<details><summary>Hint 3</summary> For hopscotch, search only the 32-slot neighborhood and move an entry into a free slot while preserving distances. </details>


### ALG-44 Wavelet Tree & Range Quantile Index (`alg_44_wavelet_tree_range_quantile_index`)

<details><summary>Hint 1</summary> Store prefix_zeros[level][i] = number of zeros in the first i entries at that level. </details>
<details><summary>Hint 2</summary> To descend a level, map [l,r) to zero or one partitions using prefix zeros and the level midpoint. </details>
<details><summary>Hint 3</summary> For kth, decide left/right by comparing k to the number of zeros in the current range. </details>


### ALG-45 MinHash & SimHash Near-Duplicate Detection (`alg_45_minhash_simhash_near_duplicate`)

<details><summary>Hint 1</summary> MinHash signatures need independent hash functions; using a fixed seed per coordinate makes signatures mergeable and reproducible. </details>
<details><summary>Hint 2</summary> SimHash sets each bit from the sign of the weighted feature votes; close documents differ in few bits. </details>
<details><summary>Hint 3</summary> Band the 64-bit SimHash into buckets to reduce candidate comparisons. </details>


### ALG-46 t-digest & Reservoir Sampling Quantile Sketches (`alg_46_t_digest_reservoir_quantile_sketches`)

<details><summary>Hint 1</summary> Use Algorithm R with the number of seen items for unbiased reservoir replacement. </details>
<details><summary>Hint 2</summary> During t-digest compression, cap combined centroid weight by the q-dependent limit so tails stay accurate. </details>
<details><summary>Hint 3</summary> Merge by combining buffers and centroids, then recompress. </details>


### ALG-47 Dinic & Push-Relabel Max Flow (`alg_47_dinic_push_relabel_max_flow`)

<details><summary>Hint 1</summary> Always pair each forward edge with a zero-capacity reverse edge so residual capacity updates are reversible. </details>
<details><summary>Hint 2</summary> In Dinic, advance the current-arc iterator when an edge cannot push so each edge is scanned once per phase. </details>
<details><summary>Hint 3</summary> In push-relabel, maintain valid heights h[u] <= h[v]+1 over residual edges and relabel to min neighbor height + 1. </details>


### ALG-48 Min-Cost Max-Flow (Successive Shortest Paths) (`alg_48_min_cost_max_flow_successive_shortest_path`)

<details><summary>Hint 1</summary> Shortest paths in the residual graph must use residual capacities, including reverse edges with negative cost. </details>
<details><summary>Hint 2</summary> Because negative costs can appear, use SPFA/Bellman-Ford rather than plain Dijkstra on the first iterations. </details>
<details><summary>Hint 3</summary> Augment by the minimum residual capacity along the found path to keep iterations polynomial in practice. </details>


### ALG-49 Link-Cut Tree & Heavy-Light Decomposition (`alg_49_link_cut_tree_heavy_light_decomposition`)

<details><summary>Hint 1</summary> In HLD, assign contiguous positions along heavy chains so path queries decompose into O(log n) intervals. </details>
<details><summary>Hint 2</summary> In a link-cut tree, access(x) exposes the root-to-x path and splay rotations maintain preferred paths. </details>
<details><summary>Hint 3</summary> make_root toggles a reversal flag and swaps children; push lazy flags before rotations. </details>


### ALG-50 Dominator Tree & Lengauer-Tarjan (`alg_50_dominator_tree_lengauer_tarjan`)

<details><summary>Hint 1</summary> Build reverse postorder from the root; only reachable nodes have dominators. </details>
<details><summary>Hint 2</summary> Intersect two predecessor candidates by walking the one with larger postorder index up its idom chain. </details>
<details><summary>Hint 3</summary> Dominance frontier for edge (u,v) walks from u up to idom[v], adding v at each step. </details>


### ALG-51 Gale-Shapley Stable Matching & Deferred Acceptance (`alg_51_gale_shapley_stable_matching_deferred_acceptance`)

<details><summary>Hint 1</summary> Use receiver rank tables so comparisons are O(1) per proposal. </details>
<details><summary>Hint 2</summary> Each proposer proposes down its list once; receivers keep the best proposal seen so far. </details>
<details><summary>Hint 3</summary> Receiver-optimal is obtained by running the same algorithm with roles reversed and inverting the result. </details>


### ALG-52 Simulated Annealing & Genetic Algorithm Metaheuristics (`alg_52_simulated_annealing_genetic_algorithm`)

<details><summary>Hint 1</summary> Use a deterministic PRNG so experimental comparisons are reproducible. </details>
<details><summary>Hint 2</summary> Geometric cooling schedules need t_start > typical cost deltas and t_end small enough to freeze. </details>
<details><summary>Hint 3</summary> For the GA, preserve the best genomes by elitism and keep mutation probability low. </details>


### ALG-53 Suffix Automaton & Eertree Palindromic Tree (`alg_53_suffix_automaton_eertree_palindromic_tree`)

<details><summary>Hint 1</summary> When extending a suffix automaton, clone states as needed to preserve suffix-link endpos classes. </details>
<details><summary>Hint 2</summary> Count occurrences by propagating counts from longer states to suffix links in decreasing len order. </details>
<details><summary>Hint 3</summary> An eertree has roots of length -1 (odd) and 0 (even); follow suffix links until a matching outer character is found. </details>


### ALG-54 Rope, Piece Table & Gap Buffer Text Editors (`alg_54_rope_piece_table_gap_buffer`)

<details><summary>Hint 1</summary> A rope split descends using subtree lengths and rebuilds concatenations on the way back up. </details>
<details><summary>Hint 2</summary> The piece table inserts new text only at the end of the add buffer and splits pieces at edit boundaries. </details>
<details><summary>Hint 3</summary> Gap buffer edits happen at the gap; move_gap slides characters across one at a time. </details>


### ALG-55 Graph-Coloring Register Allocator (`alg_55_graph_coloring_register_allocation`)

<details><summary>Hint 1</summary> Represent live intervals as half-open [start,end) and add interference for strict overlaps. </details>
<details><summary>Hint 2</summary> During simplify, remove nodes of degree < K first; if none exist choose a max-degree node as potential spill. </details>
<details><summary>Hint 3</summary> During select, assign the smallest color not used by already-colored neighbors. </details>


### ALG-56 Arithmetic Coder & rANS Entropy Coding (`alg_56_arithmetic_coder_rans_entropy_coding`)

<details><summary>Hint 1</summary> Arithmetic coding needs the E3 underflow rule (low in upper half and high in lower half) with pending-bit counting. </details>
<details><summary>Hint 2</summary> For rANS, encode symbols backwards and renormalize bytes when state exceeds the frequency-dependent bound. </details>
<details><summary>Hint 3</summary> The decoder must pop emitted bytes in reverse order after restoring the final state. </details>


### ALG-57 Merkle DAG & Content-Addressed Storage (`alg_57_merkle_dag_content_addressed_storage`)

<details><summary>Hint 1</summary> Implement SHA-256 over 512-bit blocks with big-endian length padding and the standard K constants. </details>
<details><summary>Hint 2</summary> Hash leaves by raw data and internal nodes by domain-separated data plus ordered child digests. </details>
<details><summary>Hint 3</summary> Verification must recompute the hash at every node and reject on the first mismatch. </details>


### ALG-58 Raft Leader Election & Log Replication (`alg_58_raft_leader_election_log_replication`)

<details><summary>Hint 1</summary> Use randomized timeouts to break split votes and reset timers on valid AppendEntries. </details>
<details><summary>Hint 2</summary> A leader only commits an index once a majority replicates an entry from its current term chain. </details>
<details><summary>Hint 3</summary> New leaders initialize next_index and back off until peer logs match on term and index. </details>


### ALG-59 Black-Scholes-Merton Pricing & Greeks (`alg_59_black_scholes_merton_greeks`)

<details><summary>Hint 1</summary> Compute d1 and d2 with continuous dividend yield; check expiry and zero-volatility limits separately. </details>
<details><summary>Hint 2</summary> Call delta is e^{-qT} N(d1); put delta is e^{-qT}(N(d1)-1); vega and gamma share the discounted PDF. </details>
<details><summary>Hint 3</summary> Use put-call parity as an invariant test across all parameters. </details>


### ALG-60 Binomial & Trinomial American Option Pricing (`alg_60_binomial_trinomial_american_options`)

<details><summary>Hint 1</summary> Backward induction takes max(continuation, intrinsic) at every node for American exercise. </details>
<details><summary>Hint 2</summary> Trinomial probabilities must match both log drift and variance: pu-pd = mu*dt/h. </details>
<details><summary>Hint 3</summary> Bracket implied volatility with price monotonicity and bisect to tolerance. </details>


### ALG-61 Yield Curve Bootstrapping & Nelson-Siegel-Svensson (`alg_61_yield_curve_bootstrapping_nelson_siegel`)

<details><summary>Hint 1</summary> For each swap pillar, pin earlier coupon dates to the current curve before solving for the new discount factor. </details>
<details><summary>Hint 2</summary> Log-linear discount interpolation keeps positive discounts and reasonable forward rates. </details>
<details><summary>Hint 3</summary> NSS has linear beta parameters and nonlinear lambdas; coordinate descent over both is simple and deterministic. </details>


### ALG-62 Markowitz Mean-Variance Optimization & Risk Parity (`alg_62_markowitz_mean_variance_risk_parity`)

<details><summary>Hint 1</summary> Project weights onto the probability simplex after each gradient step for long-only constraints. </details>
<details><summary>Hint 2</summary> The tangency portfolio solves Sigma y = mu - rf*1 and normalizes y by its sum. </details>
<details><summary>Hint 3</summary> Risk parity updates w_i = 1/(Sigma w)_i then renormalizes to sum one. </details>


### ALG-63 Value-at-Risk, Expected Shortfall & GARCH Volatility (`alg_63_value_at_risk_expected_shortfall_garch`)

<details><summary>Hint 1</summary> Sort losses descending so ES is the mean of the worst ceil(alpha*n) outcomes and is at least VaR. </details>
<details><summary>Hint 2</summary> Parametric normal ES is sigma*phi(z)/alpha - mu. </details>
<details><summary>Hint 3</summary> In GARCH MLE, variance-target omega = sample_var*(1-alpha-beta) and reject unstable alpha+beta near one. </details>


### ALG-64 Almgren-Chriss Optimal Execution (`alg_64_almgren_chriss_optimal_execution`)

<details><summary>Hint 1</summary> For lambda=0, kappa vanishes and the optimal trajectory tends to linear TWAP. </details>
<details><summary>Hint 2</summary> Implement the sinh solution using the limit expansion when kappa is tiny to avoid 0/0 numerical issues. </details>
<details><summary>Hint 3</summary> Execution variance depends on remaining holdings after each period, excluding the final zero holding. </details>


### ALG-65 Barnes-Hut N-Body & Velocity Verlet (`alg_65_barnes_hut_n_body_verlet`)

<details><summary>Hint 1</summary> Octree insertion merges coincident regions carefully and accumulates mass and center of mass. </details>
<details><summary>Hint 2</summary> Use the opening criterion size/theta larger than distance to accept a node as a single mass. </details>
<details><summary>Hint 3</summary> Velocity Verlet updates velocities by half-step forces before and after the position drift. </details>


### ALG-66 Lennard-Jones Molecular Dynamics & Thermostats (`alg_66_lennard_jones_molecular_dynamics`)

<details><summary>Hint 1</summary> Force on particle i points along the negative of (r_j - r_i), so accumulate opposite forces on j. </details>
<details><summary>Hint 2</summary> Use minimum image dx - L*round(dx/L) for periodic boxes before computing separation. </details>
<details><summary>Hint 3</summary> Scale all velocities by sqrt(target_T/T_current) for exact velocity rescaling. </details>


### ALG-67 Ising Model Metropolis & Wolff Cluster Monte Carlo (`alg_67_ising_model_metropolis_wolff`)

<details><summary>Hint 1</summary> Flipping spin s changes energy by 2 J s sum(neighbors) under H = -J sum s_i s_j. </details>
<details><summary>Hint 2</summary> Wolff cluster growth accepts same-spin neighbors with p = 1 - exp(-2 beta J). </details>
<details><summary>Hint 3</summary> Use periodic neighbor indexing with modular arithmetic for the torus. </details>


### ALG-68 Lattice Boltzmann D2Q9 Fluid Solver (`alg_68_lattice_boltzmann_d2q9_fluid_solver`)

<details><summary>Hint 1</summary> Precompute equilibrium distributions and stream by pulling from upstream neighbors. </details>
<details><summary>Hint 2</summary> BGK relaxation omega controls viscosity: nu = (1/omega - 1/2)/3. </details>
<details><summary>Hint 3</summary> Periodic streaming preserves total mass and momentum up to floating-point drift. </details>


### ALG-69 Split-Step Fourier Schrödinger & Spectral Solvers (`alg_69_split_step_fourier_schrodinger`)

<details><summary>Hint 1</summary> Split the kinetic and potential operators symmetrically for second-order accuracy. </details>
<details><summary>Hint 2</summary> Use the FFT frequency ordering (0..N/2, -N/2..-1) when building k values. </details>
<details><summary>Hint 3</summary> Normalize discrete wavefunctions by sqrt(dx) to keep probability integrals consistent. </details>


### ALG-70 Quantum Statevector Circuit Simulator (`alg_70_quantum_statevector_circuit_simulator`)

<details><summary>Hint 1</summary> Index qubit q with bit mask 1<<q and iterate pairs i0/i1 where bit q is zero. </details>
<details><summary>Hint 2</summary> Gate application is a 2x2 matrix multiply on each (i0,i1) amplitude pair. </details>
<details><summary>Hint 3</summary> Measurement zeroes inconsistent amplitudes and renormalizes by the square root of the outcome probability. </details>


### ALG-71 Conjugate Gradient & GMRES Krylov Solvers (`alg_71_conjugate_gradient_krylov_solvers`)

<details><summary>Hint 1</summary> In PCG, apply Jacobi preconditioning to residuals and maintain conjugate directions with beta. </details>
<details><summary>Hint 2</summary> GMRES applies previous Givens rotations to each new Hessenberg column before computing the next rotation. </details>
<details><summary>Hint 3</summary> Back-substitute the upper-triangular Hessenberg to get y and update x with the Krylov basis. </details>


### ALG-72 QR Algorithm & Jacobi Eigensolver (`alg_72_eigenvalue_qr_jacobi_eigensolver`)

<details><summary>Hint 1</summary> In Jacobi, choose theta = 0.5 atan2(2 apq, aqq - app) and apply the rotation to rows/columns and eigenvectors. </details>
<details><summary>Hint 2</summary> For symmetric matrices, Wilkinson-like shifts (bottom-right entry) accelerate QR convergence. </details>
<details><summary>Hint 3</summary> Inverse iteration requires solving (A - sigma I) w = v repeatedly and normalizing. </details>


### ALG-73 Number-Theoretic Transform & Polynomial Arithmetic (`alg_73_number_theoretic_transform_polynomials`)

<details><summary>Hint 1</summary> Use wlen = g^((MOD-1)/len) and its modular inverse for the inverse transform, then scale by n^{-1}. </details>
<details><summary>Hint 2</summary> For long division, subtract lead_coeff * x^shift * divisor repeatedly. </details>
<details><summary>Hint 3</summary> Newton iteration for series inverse: g <- g * (2 - a*g) mod x^k. </details>


### ALG-74 Pollard's Rho & Pollard's p-1 Factorization (`alg_74_pollard_rho_p_minus_one_factorization`)

<details><summary>Hint 1</summary> Use u128 intermediate products for 64-bit modular multiplication. </details>
<details><summary>Hint 2</summary> In Brent rho, batch gcd products over blocks and fall back to single-step gcd when g == n. </details>
<details><summary>Hint 3</summary> Handle even factors and prime inputs before invoking rho; sort the factor multiset. </details>


### ALG-75 Convex Hull, Rotating Calipers & Polygon Clipping (`alg_75_convex_hull_rotating_calipers_clipping`)

<details><summary>Hint 1</summary> Sort points lexicographically and pop while orient(a,b,p) <= 0 to remove collinear interior points. </details>
<details><summary>Hint 2</summary> In rotating calipers, advance the antipodal pointer while triangle area increases. </details>
<details><summary>Hint 3</summary> Sutherland-Hodgman emits intersections when crossing each clip-edge half-plane. </details>


### ALG-76 Aberth-Ehrlich Polynomial Root Finder (`alg_76_aberth_polynomial_root_finder`)

<details><summary>Hint 1</summary> Trim leading/trailing zero coefficients and use the Cauchy bound 1 + max |a_i/a_n| for initial radius. </details>
<details><summary>Hint 2</summary> The Aberth correction is w / (1 - w * sum_{j!=k} 1/(z_k - z_j)) where w = p(z)/p'(z). </details>
<details><summary>Hint 3</summary> Spread initial guesses around a circle to avoid symmetry traps on roots of unity. </details>


### ALG-77 BPE, Unigram & WordPiece Tokenizers (`alg_77_bpe_unigram_wordpiece_tokenizers`)

<details><summary>Hint 1</summary> BPE starts from characters and repeatedly merges the most frequent adjacent pair. </details>
<details><summary>Hint 2</summary> WordPiece prepends ## to pieces that do not start at the beginning of a word. </details>
<details><summary>Hint 3</summary> Unigram segmentation maximizes the sum of token log-probabilities with DP/Viterbi. </details>


### ALG-78 Word2Vec Skip-Gram & Negative Sampling (`alg_78_word2vec_skip_gram_negative_sampling`)

<details><summary>Hint 1</summary> For each positive pair maximize log sigmoid(u·v); for negatives maximize log sigmoid(-u·v). </details>
<details><summary>Hint 2</summary> The gradient of the logistic loss is (label - sigmoid(score)) times lr. </details>
<details><summary>Hint 3</summary> Sample negatives from a unigram^0.75 distribution to flatten frequent words. </details>


### ALG-79 Gaussian Process Regression & Kernel Ridge (`alg_79_gaussian_process_kernel_ridge`)

<details><summary>Hint 1</summary> Cholesky fails when the kernel matrix is not positive definite; add jitter/noise to the diagonal. </details>
<details><summary>Hint 2</summary> GP posterior variance is k(x,x) - k_*^T (K+noise I)^{-1} k_*. </details>
<details><summary>Hint 3</summary> Log marginal likelihood is -1/2(y^T alpha + log|K+noise I| + n log 2pi). </details>


### ALG-80 Apriori & FP-Growth Frequent Itemsets (`alg_80_apriori_fp_growth_itemsets`)

<details><summary>Hint 1</summary> Apriori only joins itemsets sharing a (k-1)-prefix and then checks full support. </details>
<details><summary>Hint 2</summary> FP-tree compresses transactions by sharing prefixes and ordering items by descending frequency. </details>
<details><summary>Hint 3</summary> For each item, collect parent paths as conditional patterns and recurse on the projected tree. </details>


### ALG-81 R-Tree & Hilbert Curve Spatial Indexing (`alg_81_r_tree_hilbert_spatial_index`)

<details><summary>Hint 1</summary> In Hilbert coordinates, rotate and reflect sub-quadrants at each scale bit. </details>
<details><summary>Hint 2</summary> When splitting a full leaf, sort by center along the wider axis and halve into two leaves. </details>
<details><summary>Hint 3</summary> Nearest-neighbor search sorts children by bounding-box distance and prunes distant branches. </details>


### ALG-82 Spectral Clustering & Laplacian Eigenmaps (`alg_82_spectral_clustering_laplacian_eigenmaps`)

<details><summary>Hint 1</summary> For normalized spectral clustering, row-normalize the first k eigenvectors before k-means. </details>
<details><summary>Hint 2</summary> The smallest eigenvalue of the normalized Laplacian is zero with eigenvector sqrt(degrees). </details>
<details><summary>Hint 3</summary> Use farthest-point deterministic initialization in k-means for reproducible clusters. </details>


### ALG-83 scrypt Memory-Hard KDF & PBKDF2-HMAC (`alg_83_scrypt_pbkdf2_hmac_kdf`)

<details><summary>Hint 1</summary> Salsa20/8 core reads 16 little-endian u32 words and performs 4 double rounds. </details>
<details><summary>Hint 2</summary> BlockMix XORs each 64-byte block with a running value, applies Salsa20/8 and reorders even then odd blocks. </details>
<details><summary>Hint 3</summary> ROMix fills V[i] with sequential BlockMix outputs and then randomly XORs V[Integerify(X) mod N]. </details>


### ALG-84 Pedersen Commitments & Schnorr Proofs (`alg_84_pedersen_commitments_schnorr_proofs`)

<details><summary>Hint 1</summary> Pedersen commitment is g^m h^r; additive homomorphism means commitments multiply under addition of messages. </details>
<details><summary>Hint 2</summary> Schnorr signing picks nonce k, computes R=g^k, challenge e=H(R,msg), response s=k+e*x. </details>
<details><summary>Hint 3</summary> Verification recomputes R' = g^s * y^{-e} and checks H(R',msg) == e. </details>


### ALG-85 Fountain Codes (LT) & Erasure Coding (`alg_85_fountain_codes_lt_erasure_coding`)

<details><summary>Hint 1</summary> Both encoder and decoder derive the same source indices from symbol seeds. </details>
<details><summary>Hint 2</summary> In peeling, equations with zero unknowns must be checked for consistency and discarded. </details>
<details><summary>Hint 3</summary> Removing a solved variable XORs its value into every equation containing it and can create new singletons. </details>


### ALG-86 CUBIC Congestion Control & CoDel AQM (`alg_86_cubic_congestion_control_codel`)

<details><summary>Hint 1</summary> CUBIC window is C*(t-K)^3 + W_max where K = cbrt(W_max*(1-beta)/C). </details>
<details><summary>Hint 2</summary> CoDel enters dropping only after sojourn stays above target for a full interval. </details>
<details><summary>Hint 3</summary> Drop spacing shrinks as interval/sqrt(count) to drain persistent queues. </details>


### ALG-87 Kademlia DHT Routing & RPC (`alg_87_kademlia_dht_routing_rpc`)

<details><summary>Hint 1</summary> Bucket index is leading_zeros(id ^ peer), and eviction keeps the k closest peers. </details>
<details><summary>Hint 2</summary> Iterative lookup maintains a shortlist sorted by XOR distance to the target key. </details>
<details><summary>Hint 3</summary> FIND_VALUE returns immediately on a value hit; otherwise the lookup converges to k closest peers. </details>


### ALG-88 Sparse Merkle Tree & Membership Proofs (`alg_88_sparse_merkle_tree_membership_proofs`)

<details><summary>Hint 1</summary> Empty leaves use a canonical zero hash and empty internal nodes hash two zero children. </details>
<details><summary>Hint 2</summary> Update only rehashes the path from the leaf to the root, memoizing (level,prefix) nodes. </details>
<details><summary>Hint 3</summary> Verification recomputes the root from leaf value or empty leaf and sibling list. </details>


### ALG-89 BVH with Surface Area Heuristic & Ray Traversal (`alg_89_bvh_surface_area_heuristic_ray_traversal`)

<details><summary>Hint 1</summary> Ray-AABB slab tests keep t_min/t_max and reject empty intervals. </details>
<details><summary>Hint 2</summary> Binned SAH evaluates left/right surface area times primitive counts over candidate split planes. </details>
<details><summary>Hint 3</summary> Traverse the child whose bounding box entry t is smaller first to tighten the closest-hit bound. </details>


### ALG-90 Perlin/Simplex Noise & Poisson-Disk Sampling (`alg_90_perlin_simplex_noise_poisson_disk`)

<details><summary>Hint 1</summary> Perlin uses quintic fade interpolation between integer lattice gradients. </details>
<details><summary>Hint 2</summary> Simplex noise skews coordinates to a triangular lattice and sums three corner contributions. </details>
<details><summary>Hint 3</summary> Bridson sampling checks candidate points against background grid cells within two cells. </details>


### ALG-91 YIN Pitch Detection & Phase Vocoder (`alg_91_yin_pitch_detection_phase_vocoder`)

<details><summary>Hint 1</summary> The cumulative mean normalized difference avoids choosing lag zero. </details>
<details><summary>Hint 2</summary> Phase vocoder advances synthesis phase by omega*Hs + phase_deviation*(Hs/hop). </details>
<details><summary>Hint 3</summary> Normalize overlap-add output by the sum of squared windows to avoid amplitude modulation. </details>


### ALG-92 ICP & RANSAC Point-Cloud Registration (`alg_92_icp_ransac_point_cloud_registration`)

<details><summary>Hint 1</summary> Closed-form 2D rotation aligns centered point sets using atan2(cross, dot). </details>
<details><summary>Hint 2</summary> ICP composes each incremental transform with the accumulated transform and stops on error/tolerance. </details>
<details><summary>Hint 3</summary> RANSAC tries many minimal samples and keeps the model with the most within-threshold inliers. </details>


### ALG-93 De Bruijn Graph Genome Assembler (`alg_93_de_bruijn_graph_genome_assembler`)

<details><summary>Hint 1</summary> Nodes are (k-1)-mers and each k-mer is a directed edge from prefix to suffix. </details>
<details><summary>Hint 2</summary> Walk maximal paths through 1-in/1-out nodes; start at branch nodes and then consume leftover cycles. </details>
<details><summary>Hint 3</summary> Sort contigs deterministically and verify every observed k-mer is covered. </details>


### ALG-94 Neighbor-Joining & UPGMA Phylogenetics (`alg_94_neighbor_joining_upgma_phylogenetics`)

<details><summary>Hint 1</summary> UPGMA merges the minimum-distance pair with half-distance branches and size-weighted average updates. </details>
<details><summary>Hint 2</summary> Neighbor-joining chooses the pair minimizing Q_ij = (n-2)d_ij - r_i - r_j. </details>
<details><summary>Hint 3</summary> Branch lengths follow li = d_ij/2 + (r_i - r_j)/(2(n-2)) and lj = d_ij - li. </details>


### ALG-95 Treap, Splay Tree & Persistent Segment Tree (`alg_95_treap_splay_persistent_segment_tree`)

<details><summary>Hint 1</summary> Treap insert splits by key, merges with the new node and relies on heap priority ordering. </details>
<details><summary>Hint 2</summary> Splay zig/zig-zig rotations bring accessed nodes to root; remove joins left and right subtrees. </details>
<details><summary>Hint 3</summary> Persistent segment tree updates copy O(log n) nodes and return the new root index. </details>


### ALG-96 CDCL SAT Solver with Watched Literals (`alg_96_cdcl_sat_solver_watched_literals`)

<details><summary>Hint 1</summary> Watch the first two literals of each clause; when one becomes false, find a replacement or propagate/conflict. </details>
<details><summary>Hint 2</summary> During conflict analysis, count current-level literals and resolve reasons until exactly one remains (1-UIP). </details>
<details><summary>Hint 3</summary> Backtrack to the second-highest level in the learned clause and assert its first literal. </details>


### ALG-97 Buddy & Slab Memory Allocators (`alg_97_buddy_slab_allocators`)

<details><summary>Hint 1</summary> Round requests to the next power-of-two order and split a larger free block down to that order. </details>
<details><summary>Hint 2</summary> A block and its buddy differ by one bit at the block order; merge when the buddy is free. </details>
<details><summary>Hint 3</summary> Slab allocators trade internal fragmentation for O(1) alloc/free using per-class free lists. </details>


### ALG-98 LRU-K, CLOCK & ARC Cache Replacement (`alg_98_lru_k_clock_arc_cache_replacement`)

<details><summary>Hint 1</summary> For LRU-K, eviction priority is the timestamp of the k-th most recent access; pages with fewer accesses have lowest priority. </details>
<details><summary>Hint 2</summary> CLOCK clears reference bits during a sweep and evicts the first slot with bit 0. </details>
<details><summary>Hint 3</summary> ARC increases p on B1 hits and decreases p on B2 hits before replacing a resident entry. </details>


### ALG-99 LQR & Model Predictive Control (`alg_99_lqr_model_predictive_control`)

<details><summary>Hint 1</summary> The discrete Riccati iteration is P <- Q + A^T P A - A^T P B (R + B^T P B)^-1 B^T P A. </details>
<details><summary>Hint 2</summary> LQR control is u = -K x with K = (R + B^T P B)^-1 B^T P A. </details>
<details><summary>Hint 3</summary> Constrained MPC projects updated controls onto [-u_limit, u_limit] after each proximal step. </details>


### ALG-100 Job-Shop Scheduling with Branch-and-Bound (`alg_100_job_shop_scheduling_branch_bound`)

<details><summary>Hint 1</summary> A schedule is feasible when job precedences hold and intervals on each machine do not overlap. </details>
<details><summary>Hint 2</summary> The Giffler-Thompson conflict set contains available operations on the pivot machine starting before the pivot finishes. </details>
<details><summary>Hint 3</summary> Prune a branch when max(job-ready + remaining job work, machine-ready + remaining machine work) is not better than the incumbent. </details>


### ALG-101 Tarjan SCC, Bridges & Articulation Points (`alg_101_tarjan_scc_bridges_articulation_points`)

<details><summary>Hint 1</summary> Initialize disc and low to discovery index on entry, push the vertex on the SCC stack, and recurse over unvisited neighbors. </details>
<details><summary>Hint 2</summary> After visiting a neighbor, low[u] = min(low[u], low[v]); for an already-on-stack neighbor use disc[v] instead. </details>
<details><summary>Hint 3</summary> An articulation point is the root with more than one DFS child, or any non-root vertex with a child v where low[v] >= disc[u]. </details>


### ALG-102 Disjoint-Set Union, Kruskal & Prim MSTs (`alg_102_kruskal_prim_mst_dsu`)

<details><summary>Hint 1</summary> Sort Kruskal edges ascending and accept an edge only when find(u) != find(v). </details>
<details><summary>Hint 2</summary> In Prim, push (weight, vertex) for edges leaving the growing tree and skip popped entries whose vertex is already visited. </details>
<details><summary>Hint 3</summary> Return None when fewer than n-1 edges were accepted or n == 0. </details>


### ALG-103 Bellman-Ford & Floyd-Warshall Negative Cycles (`alg_103_bellman_ford_floyd_warshall_negative_cycles`)

<details><summary>Hint 1</summary> Run V-1 relaxation passes over all edges; one more pass returning true means a reachable negative cycle. </details>
<details><summary>Hint 2</summary> Guard relaxations with dist[u] != INF to avoid overflow. </details>
<details><summary>Hint 3</summary> In Floyd-Warshall, diagonal starts at 0 and edge entries take the minimum when parallel edges exist. </details>


### ALG-104 2-SAT via Implication Graph & SCCs (`alg_104_two_sat_implication_graph_scc`)

<details><summary>Hint 1</summary> Handle signed literals with i32: abs()-1 is the variable and sign selects the polarity. </details>
<details><summary>Hint 2</summary> Run first DFS on the graph to get finishing order, then DFS on the reversed graph in reverse finishing order. </details>
<details><summary>Hint 3</summary> If comp[2v] == comp[2v+1] the formula is unsatisfiable; otherwise choose truth based on SCC order. </details>


### ALG-105 KMP, Z-Algorithm & Rabin-Karp Search (`alg_105_kmp_z_rabin_karp_string_search`)

<details><summary>Hint 1</summary> In KMP, set j = prefix[j-1] while j > 0 and bytes differ, then increment on match and report at j == pattern.len(). </details>
<details><summary>Hint 2</summary> For the Z-algorithm, copy min(r - i + 1, z[i - l]) inside the current box before extending. </details>
<details><summary>Hint 3</summary> Rabin-Karp hashes use wrapping arithmetic and always verify candidate matches byte by byte. </details>


### ALG-106 B+ Tree Page Index & Range Scans (`alg_106_b_plus_tree_page_index`)

<details><summary>Hint 1</summary> Separator keys in internal nodes represent the minimum key of the right child; use partition_point to pick the child. </details>
<details><summary>Hint 2</summary> Split an overfull leaf at half its entries and return (separator, new_leaf_index); internal splits do the same. </details>
<details><summary>Hint 3</summary> For range scans, follow next indices from the starting leaf collecting pairs while key <= end. </details>


### ALG-107 LSM-Tree Engine with WAL & Compaction (`alg_107_lsm_tree_engine_wal_compaction`)

<details><summary>Hint 1</summary> Search the memtable first, then SSTables in reverse creation order; the first key found wins even if its value is a deletion tombstone. </details>
<details><summary>Hint 2</summary> BloomFilter uses k hashes derived from one 64-bit mix and checks bit positions in a bit vector. </details>
<details><summary>Hint 3</summary> Compaction merges sorted entries from oldest to newest so newer values overwrite older ones. </details>


### ALG-108 ARIES Write-Ahead-Log Crash Recovery (`alg_108_aries_wal_recovery`)

<details><summary>Hint 1</summary> A transaction is a loser if it has Begin/Update records but no Commit/End in the log. </details>
<details><summary>Hint 2</summary> Redo repeats history: apply an update when the page's stored page_lsn is less than the record's LSN. </details>
<details><summary>Hint 3</summary> Undo loser updates from highest LSN down; when writing a CLR set undo_next to the previous update LSN of that transaction. </details>


### ALG-109 MVCC Snapshot Isolation & Serializability (`alg_109_mvcc_serializable_transactions`)

<details><summary>Hint 1</summary> Each version is (commit_seq, value); a snapshot reads the newest version with commit_seq <= tx snapshot. </details>
<details><summary>Hint 2</summary> Write-write conflict: another transaction committed a version of the key after this transaction's snapshot. </details>
<details><summary>Hint 3</summary> For serializability, also validate the read set: fail if a key read at the snapshot now has a newer committed version. </details>


### ALG-110 State-Based CRDTs: Counters, LWW & OR-Set (`alg_110_crdts_counters_lww_orset`)

<details><summary>Hint 1</summary> Merge for any state-based CRDT must be idempotent, commutative, and associative — usually set union or component-wise max. </details>
<details><summary>Hint 2</summary> LWW-Register needs a total tie-breaker such as replica name when timestamps are equal. </details>
<details><summary>Hint 3</summary> OR-Set members remain present while at least one of their add tags is not in the tombstone set. </details>


### ALG-111 Vector Clocks & Causal Broadcast (`alg_111_vector_clocks_causal_broadcast`)

<details><summary>Hint 1</summary> A happens-before B iff every component of A <= B and at least one component is strictly smaller. </details>
<details><summary>Hint 2</summary> For causal broadcast, a message from p with clock c can be delivered at q when c[p] == delivered[q][p] + 1 and c[k] <= delivered[q][k] for k != p. </details>
<details><summary>Hint 3</summary> On delivery, update the local clock with component-wise max and drain any pending messages that became deliverable. </details>


### ALG-112 Chandy-Lamport Distributed Snapshot (`alg_112_chandy_lamport_distributed_snapshot`)

<details><summary>Hint 1</summary> A process records its local state on its first marker (or at initiation), then records messages arriving on every other incoming channel until that channel's marker arrives. </details>
<details><summary>Hint 2</summary> Channels must be FIFO so markers bound exactly the in-transit messages. </details>
<details><summary>Hint 3</summary> The snapshot is complete when every process has recorded state and every channel has both a marker and recorded messages. </details>


### ALG-113 Two-Phase Commit & Saga Coordinator (`alg_113_two_phase_commit_saga_coordinator`)

<details><summary>Hint 1</summary> Phase 1 asks every participant to prepare and collects boolean votes; a single no forces a global abort. </details>
<details><summary>Hint 2</summary> In 2PC the coordinator's decision must be identical for all participants even if votes differ. </details>
<details><summary>Hint 3</summary> Saga compensation runs in reverse order only for steps that already succeeded. </details>


### ALG-114 RV32I RISC-V Instruction-Set Emulator (`alg_114_riscv_rv32i_emulator`)

<details><summary>Hint 1</summary> Extract fields: opcode = insn & 0x7f, rd = (insn >> 7) & 31, funct3 = (insn >> 12) & 7, rs1 = (insn >> 15) & 31. </details>
<details><summary>Hint 2</summary> I-immediate is a sign-extended arithmetic shift right by 20; B/J immediates require re-assembling scattered bit fields. </details>
<details><summary>Hint 3</summary> Write x0 through a helper that ignores writes so register 0 always stays zero. </details>


### ALG-115 ELF64 Parser & Static Relocation Linker (`alg_115_elf64_parser_relocation_linker`)

<details><summary>Hint 1</summary> Validate every offset + count * entry_size against the byte slice length before reading table entries. </details>
<details><summary>Hint 2</summary> Use little-endian readers and reject non-ELF64 or big-endian files with descriptive errors. </details>
<details><summary>Hint 3</summary> For PcRel32 relocations, patched value = symbol_addr + addend - relocation_address. </details>


### ALG-116 Set-Associative Cache Hierarchy Simulator (`alg_116_cache_hierarchy_simulator`)

<details><summary>Hint 1</summary> Compute index bits = log2(sets), offset bits = log2(line_size), and tag = addr >> (index_bits + offset_bits). </details>
<details><summary>Hint 2</summary> For LRU, store a last-used timestamp per line and evict the smallest timestamp on a miss. </details>
<details><summary>Hint 3</summary> AMAT = L1 hit_latency + L1_miss_rate * (L2 hit_latency + L2_miss_rate * L2 miss_latency). </details>


### ALG-117 Bimodal & Gshare Branch Predictor Simulator (`alg_117_branch_predictor_simulator`)

<details><summary>Hint 1</summary> A 2-bit saturating counter predicts taken for states 2 and 3 and moves within 0..3 on update. </details>
<details><summary>Hint 2</summary> Keep a global history register of history_bits bits and mask it after shifting. </details>
<details><summary>Hint 3</summary> Gshare index = (pc >> 2) XOR history, masked to table size. </details>


### ALG-118 Thompson NFA Regular Expression Engine (`alg_118_thompson_nfa_regex_engine`)

<details><summary>Hint 1</summary> Handle '.', '*', '+', '?', '|', and parentheses with recursive descent: alternation, concatenation, repetition, atom. </details>
<details><summary>Hint 2</summary> An epsilon closure is a DFS over epsilon edges from a set of states. </details>
<details><summary>Hint 3</summary> For full_match, accept only if the final state set contains the accept state after all characters are consumed. </details>


### ALG-119 Salsa-Style Incremental Query Engine (`alg_119_salsa_incremental_query_engine`)

<details><summary>Hint 1</summary> Track dependencies per memo key so changing an input dirties only affected queries. </details>
<details><summary>Hint 2</summary> When a dirty query is recomputed, also validate whether its dependencies' versions changed since storage. </details>
<details><summary>Hint 3</summary> On set_input, return false without dirtying dependents if the value is unchanged. </details>


### ALG-120 TSO Memory-Model Litmus Simulator (`alg_120_tso_memory_model_litmus_simulator`)

<details><summary>Hint 1</summary> In TSO, a write goes into the thread's store buffer and drains to shared memory nondeterministically; reads check the local buffer first. </details>
<details><summary>Hint 2</summary> A fence empties the thread's store buffer before continuing. </details>
<details><summary>Hint 3</summary> Explore states (program counters, buffers, memory, observed reads) with visited-state dedup to enumerate all outcomes. </details>


### ALG-121 Bloom & Cuckoo Filters (`alg_121_bloom_cuckoo_filter`)

<details><summary>Hint 1</summary> Bloom k hashes: use double hashing h1 + i*h2 mod nbits for i in 0..k to avoid recomputing hashes. </details>
<details><summary>Hint 2</summary> Cuckoo alternate bucket index = i1 XOR hash(fp), masked to bucket count. </details>
<details><summary>Hint 3</summary> On insert, try both buckets; if full, kick an existing fingerprint to its alternate bucket until space appears or max kicks is exceeded. </details>


### ALG-122 HPACK Header Compression (RFC 7541) (`alg_122_hpack_header_compression`)

<details><summary>Hint 1</summary> Prefix integers: if value < 2^prefix - 1 encode directly; otherwise emit all ones and continue with 7-bit chunks using the high bit as continuation. </details>
<details><summary>Hint 2</summary> Static table indices are 1..61; dynamic table entries start at index 62 and are addressed newest first. </details>
<details><summary>Hint 3</summary> Dynamic table entry size is name.len() + value.len() + 32 per RFC 7541; evict oldest entries until it fits. </details>


### ALG-123 Token Bucket Policing & WFQ Scheduler (`alg_123_token_bucket_wfq_scheduler`)

<details><summary>Hint 1</summary> Token refill: tokens = min(capacity, tokens + rate * (now - last_time)). </details>
<details><summary>Hint 2</summary> WFQ finish tag: F = max(V, F_prev) + len / weight; pick the smallest finish tag among non-empty flows. </details>
<details><summary>Hint 3</summary> Update the scheduler's virtual time V to the finish tag of the dequeued packet. </details>


### ALG-124 TLS 1.3 Key Schedule over HKDF-SHA256 (`alg_124_tls13_key_schedule_hkdf`)

<details><summary>Hint 1</summary> HKDF-Extract(salt, IKM) = HMAC-Hash(salt, IKM); HKDF-Expand iterates T(i) = HMAC(PRK, T(i-1) || info || i). </details>
<details><summary>Hint 2</summary> HKDF-Expand-Label encodes length as u16, label as 'tls13 ' + label with a u8 length prefix, and context with a u8 length prefix. </details>
<details><summary>Hint 3</summary> TLS 1.3 derived secret = HKDF-Expand-Label(secret, label, transcript_hash, 32). </details>


### ALG-125 Shamir Secret Sharing & Feldman VSS (`alg_125_shamir_secret_sharing_feldman_vss`)

<details><summary>Hint 1</summary> All arithmetic is mod P = 2^61 - 1; multiply using u128 then reduce mod P. </details>
<details><summary>Hint 2</summary> Lagrange at x=0: secret = sum y_i * prod_{j != i} x_j / (x_j - x_i) mod P. </details>
<details><summary>Hint 3</summary> Feldman verification: check g^y == product over k of C_k^(x^k) mod P. </details>


### ALG-126 KD-Tree & Ball-Tree Nearest Neighbors (`alg_126_kd_tree_ball_tree_nearest_neighbor`)

<details><summary>Hint 1</summary> KD-tree nearest-neighbor: recurse into the side containing the query first, then check whether the other child's bounding box could contain a closer point. </details>
<details><summary>Hint 2</summary> Use squared distances to avoid sqrt in comparisons. </details>
<details><summary>Hint 3</summary> Ball tree prune: if dist(query, center) - radius > best_dist, skip the entire subtree. </details>


### ALG-127 Sobol Quasi-Monte Carlo & Variance Reduction (`alg_127_sobol_quasi_monte_carlo_variance_reduction`)

<details><summary>Hint 1</summary> Sobol recurrence: index n uses Gray code n XOR (n >> 1) and XORs direction numbers for set bits. </details>
<details><summary>Hint 2</summary> Antithetic variance reduction pairs U and 1-U to induce negative correlation. </details>
<details><summary>Hint 3</summary> Control-variate estimate = mean(g) - beta * (mean(h) - known_h_mean), where beta = Cov(g,h)/Var(h). </details>


### ALG-128 Crank-Nicolson Heat Equation Solver (`alg_128_crank_nicolson_heat_equation`)

<details><summary>Hint 1</summary> Crank-Nicolson averages explicit and implicit spatial operators: (I - r/2 A) u^{n+1} = (I + r/2 A) u^n with r = alpha*dt/dx^2. </details>
<details><summary>Hint 2</summary> Tridiagonal entries are lower=-r/2, diag=1+r, upper=-r/2 for interior nodes. </details>
<details><summary>Hint 3</summary> Thomas algorithm forward-eliminates modified coefficients, then back-substitutes. </details>


### ALG-129 Exact Rationals & Symbolic Differentiation (`alg_129_exact_rational_symbolic_differentiation`)

<details><summary>Hint 1</summary> Normalize every Rational through gcd and sign adjustment so equal values become identical representations. </details>
<details><summary>Hint 2</summary> Differentiate Sum as a sum of derivatives, Product as f'g + fg', and Pow(base, n) as n * base^(n-1) * base'. </details>
<details><summary>Hint 3</summary> Simplify bottom-up after each derivative to keep expression trees manageable. </details>


### ALG-130 SMILES Parser & Morgan Fingerprints (`alg_130_smiles_parser_morgan_fingerprints`)

<details><summary>Hint 1</summary> Keep a current atom; handle '(' and ')' for branches by saving/restoring the branch point, and ring digits by remembering the atom for each open ring number. </details>
<details><summary>Hint 2</summary> Track bond order: default single, '-' single, '=' double, '#' triple; apply it to the next bond or ring closure. </details>
<details><summary>Hint 3</summary> For each Morgan iteration, new_hash = hash(atom_invariant, radius, sorted list of (bond, neighbor_prev_hash)). </details>


### ALG-131 Fitch Parsimony & Bootstrap Phylogenetics (`alg_131_fitch_parsimony_bootstrap_phylogenetics`)

<details><summary>Hint 1</summary> At a leaf the state set is the observed state; at an internal node intersect child sets and, if empty, take the union and add one to the score. </details>
<details><summary>Hint 2</summary> Represent an alignment as Vec<Vec<u8>> of sites by leaves; transpose as needed. </details>
<details><summary>Hint 3</summary> Bootstrap samples sites with replacement using a deterministic RNG and recomputes the score per replicate. </details>


### ALG-132 Price-Time Limit Order Book Matching Engine (`alg_132_limit_order_book_matching_engine`)

<details><summary>Hint 1</summary> Match incoming orders against the best opposite price while prices cross; the trade price is the resting order's price. </details>
<details><summary>Hint 2</summary> Use BTreeMap for ordered price levels and VecDeque per level for FIFO time priority. </details>
<details><summary>Hint 3</summary> A partially filled incoming order rests with its remaining quantity; a market order remainder is discarded. </details>


### ALG-133 Monte Carlo Options with Antithetic & Control Variates (`alg_133_monte_carlo_options_antithetic_control_variates`)

<details><summary>Hint 1</summary> Terminal GBM price: S_T = S * exp((r - 0.5*sigma^2)*T + sigma*sqrt(T)*Z). </details>
<details><summary>Hint 2</summary> Antithetic pairs use Z and -Z; compute standard error on the pair averages. </details>
<details><summary>Hint 3</summary> Control-variate coefficient beta = Cov(Y, X)/Var(X); adjusted Y' = Y - beta*(X - E[X]). </details>


### ALG-134 CART Decision Trees & Random Forests (`alg_134_cart_decision_tree_random_forest`)

<details><summary>Hint 1</summary> For each feature, sort unique values and test midpoints between adjacent values. </details>
<details><summary>Hint 2</summary> Split gain = parent_gini - weighted_average(child_gini); require at least min_leaf samples on both sides. </details>
<details><summary>Hint 3</summary> Random forest uses bootstrap row sampling plus per-tree feature subsampling; aggregate with majority vote. </details>


### ALG-135 Logistic/Softmax Regression & Classification Metrics (`alg_135_softmax_logistic_regression_metrics`)

<details><summary>Hint 1</summary> Sigmoid gradient for logistic regression is (sigmoid(z) - y) * x; average gradients over samples. </details>
<details><summary>Hint 2</summary> Stabilize softmax by subtracting max(logits) before exponentiating. </details>
<details><summary>Hint 3</summary> ROC AUC is the fraction of (positive, negative) pairs where score_pos > score_neg, with ties contributing 0.5. </details>


### ALG-136 PCA & Whitening via Jacobi Eigendecomposition (`alg_136_pca_whitening_eigendecomposition`)

<details><summary>Hint 1</summary> Compute covariance as the sum of centered outer products divided by n-1. </details>
<details><summary>Hint 2</summary> Jacobi rotation for a symmetric matrix: theta from atan2(2*a_pq, a_qq - a_pp); apply the Givens rotation to rows/columns and accumulate into V. </details>
<details><summary>Hint 3</summary> Whiten by dividing each projected coordinate by sqrt(lambda_i). </details>


### ALG-137 Value Iteration, Q-Learning & SARSA (`alg_137_q_learning_sarsa_value_iteration`)

<details><summary>Hint 1</summary> Bellman backup: V(s) = max_a [r + gamma * V(s')] with V(goal) = 0. </details>
<details><summary>Hint 2</summary> Q-learning is off-policy: its target uses max over next actions; SARSA is on-policy: its target uses the next action actually selected. </details>
<details><summary>Hint 3</summary> Use epsilon-greedy selection with a seeded LCG so runs are reproducible. </details>


### ALG-138 Gaussian Mixture Models with Expectation-Maximization (`alg_138_gaussian_mixture_em`)

<details><summary>Hint 1</summary> E-step responsibility for component k is proportional to pi_k * N(x | mu_k, var_k); compute in log space to avoid underflow. </details>
<details><summary>Hint 2</summary> M-step: pi_k = sum_i r_ik / N, mu_k = sum_i r_ik x_i / sum_i r_ik, var_k = sum_i r_ik (x_i - mu_k)^2 / sum_i r_ik. </details>
<details><summary>Hint 3</summary> Clamp variances to a small floor to prevent collapse onto single points. </details>


### ALG-139 Held-Karp TSP & 2-Opt Local Search (`alg_139_held_karp_tsp_two_opt`)

<details><summary>Hint 1</summary> DP state dp[mask][j] = minimum cost to start at 0, visit exactly mask, and end at j; transition to unvisited k with +dist[j][k]. </details>
<details><summary>Hint 2</summary> Answer = min_j dp[(1<<n)-2][j] + dist[j][0]; mask excludes vertex 0 to halve states. </details>
<details><summary>Hint 3</summary> 2-opt delta for reversing order[i..=j]: d(a,c) + d(b,d) - d(a,b) - d(c,d). </details>


### ALG-140 Sweep-Line Segment Intersection Reporting (`alg_140_sweep_line_segment_intersections`)

<details><summary>Hint 1</summary> Two segments intersect properly when orientation signs are opposite on both pairs; also test endpoint/collinear cases with on-segment bounding boxes. </details>
<details><summary>Hint 2</summary> Event order at equal x must be Add, then Query, then Remove so endpoint touches are reported. </details>
<details><summary>Hint 3</summary> The sweep-line active set stores horizontal segments by y; each vertical reports active segments with y in [y1, y2]. </details>
