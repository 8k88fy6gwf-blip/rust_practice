# Strings, Tries & Automata — Theory & Rust Twists

String problems in Rust need one extra mental step that C and Python programmers often skip: Rust `String`/`&str` is **UTF-8**, not a `char*` or a list of code points. For the ASCII inputs common on LeetCode, working on `s.as_bytes()` (`&[u8]`) is fast and indexable; for Unicode semantics use `.chars()` / char boundaries and remember byte indexing can panic if not on a char boundary.

## 1. Tries

A trie is a prefix tree: nodes hold children by character/byte and often a terminal flag/word index.

- **212 Word Search II:** insert all words; DFS board along trie edges; collect terminal words; mark visited in place; optionally prune nodes after finding words.
- **472 Concatenated Words:** sort words by length; incrementally insert; query whether word splits into ≥2 existing words via trie DFS/DP.
- **Implementation choices in Rust:**
  - `children: [Option<usize>; 26]` + `Vec<Node>` arena: fast, no hash overhead, great for lowercase ASCII.
  - `HashMap<u8, usize>` per node: flexible for arbitrary bytes, extra hashing overhead.
  - `Rc<RefCell<Node>>` children: idiomatic tree but slower and borrow-heavy — avoid for performance problems.
- **Terminal handling:** in word search, store word index at terminal so duplicates dedupe naturally; in concatenated words, mark end-of-word flag.
- **Complexity:** O(total characters) memory; queries O(L) plus branching DFS when needed.

## 2. String BFS & transformation graphs

- **127 Word Ladder / 126 Word Ladder II:** words are graph nodes; edges are one-character differences. Generate neighbors via wildcard buckets (`"h*t"` → words) or mutate each position over `a..z`.
  - Word Ladder II: BFS distances from start, then DFS only along edges `dist[v] == dist[u]+1` to enumerate shortest paths. Store adjacency from wildcard map so DFS doesn't repeatedly mutate strings.
- **854 K-Similar Strings:** BFS over permutations/strings; swap first mismatching position with a later matching char; visited set; small n (≤20) but state explosion controlled by useful-swap pruning.
- **336 Palindrome Pairs:** `HashMap<String, usize>` of reversed words; for each word split at every index; combine palindromic prefix/suffix conditions. Reverse lookup string keys; be careful empty string and index pair ordering (`i != j`).
- **Rust twist:** `HashMap<String, ...>` owns keys; lookup with `&str` works via `Borrow<str>`; avoid cloning strings in BFS by id-interning (`Vec<String>` + `HashMap<String, usize>` + `VecDeque<usize>`).

## 3. Suffix automaton / substring structures

- **1044 Longest Duplicate Substring:** suffix automaton (SAM) built in O(n) over bytes:
  - Each state has `len`, `link`, `next` transitions, `occurrences` (endpos count).
  - After building, propagate endpos counts in decreasing `len` order (counting sort by length); answer = max `len` of states with count ≥ 2.
  - Alternative: binary search length + rolling hash + set; hash collisions must be handled (`u64` double hash or direct verify); SAM is deterministic.
- **Rust twist:** SAM state transition map `HashMap<u8, usize>` or `Vec<[(u8, usize); ...]>`; `Vec` of states preallocated `2*n`; clone links carefully; recursive `extend` not needed (iterative loop over suffix links); propagate counts with arrays instead of `HashMap`.
- **Node count bound:** ≤ 2n−1 states; allocate `Vec::with_capacity(2*n)`.

## 4. Palindrome algorithms

- **132 Palindrome Partitioning II:** DP palindrome table `pal[i][j]`; fill by increasing length; then min cuts DP.
- **730 Count Different Palindromic Subsequences:** interval DP with first/next equal character occurrences; inclusion-exclusion mod 1e9+7; see DP deep dive.
- **336 Palindrome Pairs:** palindrome check on prefixes/suffixes; O(total chars²) naive palindrome tests — use pair of pointers or precomputed hashes; in practice n small.
- **564 Find the Closest Palindrome:** mirror prefix; candidates around prefix ±1 and power-of-10 boundaries; handle overflow with `i128`/string arithmetic.
- **5? not in set?** (Longest palindromic substring not present), but center expansion/Manacher general knowledge.

## 5. Parsing & expression evaluation

- **224 Basic Calculator:** single scan with `(result, sign)` stack; fold terms on operators/parentheses; bytes iteration.
- **1106 Parsing Boolean Expression:** stack frames `(op, Vec<bool>)`; on `)` reduce frame (`!`, `&`, `|`).
- **726 Number of Atoms:** recursive/stack map merge; parse element + optional digits; multiply counts on closing parenthesis; output sorted atom names (use `BTreeMap` or sort keys).
- **282 Expression Add Operators:** backtracking splits with `eval`, `last_term` to handle `*` precedence; build expression string.
- **301 Remove Invalid Parentheses:** compute mismatch counts, DFS with removals and duplicate skipping.
- **Rust twist:** iterating bytes with index gives lookahead easily; keep a `Vec<u8>`/`String` accumulator; parse multi-digit numbers with loops; for nested frames, define an enum/struct rather than ambiguous tuples. `BTreeMap` gives deterministic sorted output for 726.
- **C/Python:** C string scanning with pointer/length and manual buffers; Python can use regex/slicing/`split` for quick parsing, but stack parsers are still clearest for nested grammar.

## 6. Serialization & reconstruction

- **297 Serialize and Deserialize Binary Tree:** preorder with `#` null markers; split/parse tokens; recursive builder.
- **Rust twist:** LeetCode tree type (`Option<Rc<RefCell<TreeNode>>>`) requires deciding ownership for serialization/deserialization. For local design, define `enum Node` or `Option<Box<TreeNode>>`; `Rc<RefCell>` requires cloning child handles to avoid overlapping `Ref` borrows. Use `Vec<&str>` tokens or `split(',')` iterator; parse integers with `parse::<i32>()`.
- **C/Python:** C manual buffer growth + tree node allocation/free; Python strings/`split` + objects; in Rust, ownership of tree nodes is the main lesson.

## 7. Lexicographic/prefix counting & superstrings

- **440 K-th Smallest in Lexicographical Order:** virtual decimal prefix tree; count subtree range `[prefix, next_prefix)` in O(log n) and step through k; use i64 to prevent `prefix*10` overflow.
- **943 Shortest Superstring:** duplicate removal, overlap matrix, subset DP (Held-Karp), reconstruction. String overlap checks with `.starts_with`/slicing; n≤12 after dedup.
- **1092 Shortest Common Supersequence:** LCS DP + backtrack interleaving; bytes output.
- **Rust twist:** string slicing requires char boundaries for `&str`; for ASCII bytes use `&bytes[i..]` and `Vec<u8>` result then `String::from_utf8(...).unwrap()`.

## Rust string API cheat sheet

| Task | Rust | Notes |
|---|---|---|
| Byte view | `s.as_bytes()` | O(1), indexable, ASCII fast path |
| Char iteration | `s.chars()` | UTF-8 decoding; not O(1) indexing |
| Build result | `String::with_capacity`, `push`, `push_str`, `Vec<u8>` + `String::from_utf8` | preallocate when length known |
| Split/join | `split(',')`, `split_whitespace()`, `collect::<Vec<_>>().join(",")` | iterator-based |
| Pattern check | `.starts_with`, `.ends_with`, `.contains` | slice patterns |
| Substring | `&s[a..b]` | panics if not char boundary; okay for ASCII |
| Parse | `str::parse::<i32>()` / `.parse().ok()` | returns `Result` |
| HashMap lookup by &str | `map.get(word)` with `String` keys | `Borrow<str>` |
| Lexicographic compare | `&str` implements `Ord` | handy for choosing merge/subsequence |
| Byte digit conversion | `b - b'0'` | guard ASCII digits |

## C / Python contrasts

- **C:** strings are NUL-terminated byte arrays; length tracking and buffer growth manual (`snprintf`, `realloc`); no built-in hash/trie; string functions (`strstr`, `strchr`) can be used carefully; UTF-8 manual. Overflow/casts in parsing; `strtok` mutates.
- **Python:** strings immutable Unicode; slicing/copying cheap; dict/set for tries/maps; `str.split`/`join`; regex; `int()` arbitrary precision; easiest for parsing but loops/slices can allocate; recursion limit for DFS.
- **Rust:** `&str`/`String` UTF-8 guarantees eliminate many bugs but impose char-boundary rules; bytes view recovers C-like speed for ASCII; ownership in maps/tries/BFS needs `String` vs indices decisions; `Option`/`Result` for parsing.

## Checklist

- ASCII bytes vs UTF-8 chars: choose explicitly before indexing/slicing.
- Trie: arena indices vs `HashMap`; avoid `Rc<RefCell>` in hot paths.
- BFS string states: interning indices to avoid cloning; visited set correctness.
- Palindromic DP: fill order and modulo handling (negative values).
- Parsing: nested frames, operator precedence, multi-digit numbers, trailing tokens.
- Superstring/lexicographic: overflow-safe integer arithmetic for prefix*10, counts in i64.
- Output: deterministic ordering (BTreeMap/sort) when hash maps used.

## Exercises

1. Implement a trie for 212 with `[Option<usize>; 26]` arena nodes; compare memory/allocation to `HashMap<u8, usize>` children.
2. In 126 Word Ladder II, build wildcard buckets and explain why BFS distances + forward DFS yields all shortest paths without duplicates.
3. Derive the SAM endpos propagation order proof for 1044.
4. Rewrite 224 Basic Calculator iteratively with an enum token stream; associate stack frames with parentheses.
5. For 440, compute `subtree_count(prefix, n)` by hand for `n=13`, `prefix=1` and `prefix=10`.
