# Rust Patterns for Hard LeetCode Problems

This is a Rust-specific survival guide distilled from the 100 solutions in `../src/`. It complements the algorithm deep dives by focusing on **data representation, ownership/borrowing, collections, and integer/string handling** in Rust.

---

## 1. Choosing the right representation

| Problem shape | Rust representation | Notes |
|---|---|---|
| Resizable array / grid | `Vec<T>` / `Vec<Vec<T>>`; flat `Vec<T>` with `r*cols+c` for speed | bounds checked; flat avoids many allocations |
| Fixed-size small state | arrays `[i32; N]`, `u8/u16/u32/u64` bitmasks | `Copy`, stack/local, no heap |
| Hash map / set | `std::collections::HashMap`/`HashSet` | default hasher random; deterministic output needs sort or `BTreeMap` |
| Ordered map/set | `BTreeMap`/`BTreeSet` | O(log n) range/min/max queries; no sortedcontainers needed |
| Min/max heap | `BinaryHeap<T>` is **max**; use `BinaryHeap<Reverse<T>>` | no decrease-key; use lazy duplicates |
| FIFO/LIFO/deque | `VecDeque<T>` / `Vec<T>` stack | `VecDeque` O(1) both ends |
| Linked list/tree node | LeetCode API: `Option<Box<ListNode>>` or `Option<Rc<RefCell<TreeNode>>>` | prefer index arena for custom speed |
| Graph adjacency | `Vec<Vec<usize>>` or `Vec<Vec<(usize,i32)>>` | use edge ids for bridges |
| Counts / frequencies | `HashMap<T, usize>` or `BTreeMap<T, usize>` | remove zero entries to keep queries clean |
| State `(r,c,mask)` | pack into `usize`: `((r*C+c) << k) | mask` | compact `HashSet` or array index |
| LRU/LFU/Linked buckets | `Vec<Node>` + `usize` links (arena) | fast, no `Rc<RefCell>` graph headaches |

---

## 2. Ownership & borrow-checker wall patterns

### Linked lists / trees
- **Owned `Box` list reversal (25):** moving nodes requires taking ownership of `next`: `let mut next = cur.next.take();` then relink. Recursion/loop with `Option<Box<ListNode>>`.
- **LeetCode tree APIs (124, 297, 968):** nodes are `Option<Rc<RefCell<TreeNode>>>`. Sequence to avoid borrow panics:
  ```rust
  let (left, right) = {
      let b = node.borrow();
      (b.left.clone(), b.right.clone())
  };
  // recurse on left/right without holding `b`
  ```
  Never hold `Ref`/`RefMut` across recursive calls or mutations.
- **Arena indices (460 LFU, 432 AllOne, custom lists):**
  ```rust
  struct Node { key: i32, value: i32, prev: usize, next: usize, freq: usize }
  let mut nodes: Vec<Node> = ...;
  // link/unlink by updating fields at indices; no borrows of multiple &mut at once
  ```
  Use `usize::MAX` or `Option<usize>` sentinel for null links.
- **Borrow splits:** to mutate two fields of a struct/vector element across helper calls, copy indices/values into locals first; avoid holding `&mut vec[i]` while calling functions that receive `&mut vec`.
- **Struct methods:** `&mut self` methods keep invariants encapsulated and satisfy borrowck cleanly for DP/caches (`Dsu::{find,union}`).

### Backtracking / DP recursion
- Pass index/state by value; keep mutable accumulators (`path: &mut Vec<T>`, bitmasks by value) as parameters.
- **Memoization:** check memo, compute child recursively without holding a mutable borrow of memo, then insert:
  ```rust
  if let Some(v) = memo[idx] { return v; }
  let result = solve(...);
  memo[idx] = Some(result);
  result
  ```
  For `HashMap`, use `if let Some(&v) = memo.get(&key)` then insert after recursion.
- **Output collection:** push at leaf, pop after; for memo returning `Vec<String>` (140), clone on return.

### Grids / graphs
- `usize` indexing vs negative neighbor math: check with `isize` casts or guard `r > 0`, `r+1 < rows` before subtraction/addition.
- Flattening and visited arrays (`Vec<u8>`/`Vec<bool>`) avoid hash map overhead; bounds-checked indexing is fast and safe.
- **Iterative DFS** when depth can be O(n) (1192 bridges): stack of frames instead of recursion; avoids stack overflow and borrow issues.

---

## 3. Common std APIs and idioms used

| Need | Idiom |
|---|---|
| Sort custom order | `v.sort_unstable_by(|a,b| b.cmp(a));` / `.sort_by(|a,b| key(a).cmp(&key(b)))` |
| Binary search on slice | `.binary_search(&x)`, `.partition_point(|&v| v <= x)` |
| Min-heap | `BinaryHeap<Reverse<(i32, usize)>>`; import `std::cmp::Reverse` |
| Pop top safely | `if let Some(Reverse((cost, node))) = heap.pop() { ... }` |
| HashMap count | `*map.entry(key).or_insert(0) += 1;` or `map.get(&k).copied().unwrap_or(0)` |
| Remove zero keys | `if map[&k]==0 { map.remove(&k); }` (or use entry API) |
| Hash map get/insert without double lookup | `map.entry(k).and_modify(...).or_insert(...)` |
| BTreeMap min/max | `.first_key_value()`, `.last_key_value()`, `.iter().next_back()` |
| BTreeMap range query | `map.range(..=x).next_back()` predecessor; `map.range(x..).next()` successor |
| Split disjoint slices | `let (a, b) = slice.split_at_mut(mid);` |
| Windows/chunks | `.windows(k)`, `.chunks(k)`, `.chunks_exact(4)` |
| Byte iteration | `s.as_bytes()`, `b - b'a'`, `b.is_ascii_digit()` |
| String build | `String::with_capacity(n)`, `push`, `push_str`, `s.push(char)` |
| Parsing ints | `s.parse::<i32>()`, `unwrap_or`, `ok()?` |
| Count bits | `x.count_ones()`, `x.leading_zeros()`, lowbit `x & x.wrapping_neg()` |
| Random without crates | `Cell<u64>` xorshift state (381) |
| Shared counter in tree DFS | return tuple `(state, count)` instead of global mutable (968) |
| Send messages between threads | not needed for LeetCode; atomics/channels covered in sort-bench docs |

---

## 4. Integer, casting & overflow walls

- **Debug vs release:** Rust debug panics on overflow/underflow; release wraps. LeetCode runs optimized; do not rely on wrap to be "fine" — pick types deliberately.
- **Widening before multiplying:** `nums[j] as i64 * 2`, `(b.x-a.x) as i64 * ...`; use `i128` when coordinate/product ranges allow overflow (geometry cross products, closest palindrome around 1e18, modular products).
- **Narrowing casts:** `as i32` silently truncates; only do after bounds are proven. Prefer `i32::try_from(x).unwrap()` in non-hot code.
- **`usize` subtraction:** guard `i > 0`; DP indices built from `len` operations; `nums.len() - k` when k≤len is safe if checked.
- **Sentinels:** use `i32::MIN/4` (or `i64::MIN/4`) not `i32::MIN` when adding costs; `i64::MAX` for INF when taking min.
- **Modulo negatives:** after subtraction use `.rem_euclid(MOD)` or add `MOD`; Python's `%` differs.
- **`abs()` on MIN:** cast to wider signed or use unsigned; constraints usually avoid.
- **Index into arrays:** `Vec` indexing panics on out-of-bounds; for grid loops check bounds before computing flattened index. `get()` returns Option (ergonomic in boundary-heavy code).

---

## 5. Strings: bytes vs chars vs String ownership

- LeetCode inputs are almost always ASCII; **`as_bytes()`** gives O(1) indexing/comparison and avoids UTF-8 boundary panics. Only use `.chars()` when Unicode semantics are needed.
- Slicing `&s[a..b]` requires boundaries; for ASCII okay, for general UTF-8 use `char_indices` or build via iteration.
- Avoid unnecessary `String` clones in BFS/maps by interning: map `String → usize`, keep nodes in `Vec<String>`, queue `usize`.
- `HashMap<String, V>.get("str")` works due to `Borrow<str>`; keys owned, lookups borrowed.
- Build output from `Vec<u8>` via `String::from_utf8(buf).unwrap()` for ASCII; `char` pushes for Unicode.
- Serialization problems: tokenize via `split(',')`/byte scan; return owned `String`; recursive parser returning `Option<Box<Node>>`.

---

## 6. Collections decision table

| Need | Use | Avoid when |
|---|---|---|
| Fast average lookup | `HashMap` | need sorted iteration/range → `BTreeMap` |
| Ordered/range queries | `BTreeMap`/`BTreeSet` | pure lookups → HashMap faster |
| Key-value with counts | `HashMap<K, usize>` | need min/max key → BTreeMap |
| Priority queue | `BinaryHeap<Reverse<T>>` | need decrease-key → lazy entries or indexed heap |
| Sliding deque | `VecDeque` | random indexing heavy → Vec |
| Multi-set (duplicates) | `BTreeMap<T,usize>` or heap+lazy | BTreeSet loses duplicates |
| Small fixed alphabet trie | `[Option<usize>; 26]` + arena Vec | arbitrary bytes → HashMap children |
| Grid visited | `Vec<Vec<bool>>` / flat `Vec<u8>` | sparse huge grid → HashSet |
| Undirected graph | `Vec<Vec<usize>>` | need parallel edges/edge ids → `(to,id)` tuples |

---

## 7. Performance notes specific to Rust

- **Bounds checks:** often optimized away when loop bounds relate directly to slice length; if a hot loop doesn't eliminate checks, consider iterators or localized `get_unchecked` (with proven invariant). For LeetCode sizes, safe code is usually fast enough.
- **Allocation:** preallocate with `Vec::with_capacity`, reuse buffers, flatten 2D arrays for DP; avoid `String` formatting in hot loops.
- **HashMap hashing:** default SipHash is DoS-resistant but slower; fine for constraints, but coordinate-compress to vectors/arrays when keys are small ints (Fenwick, DP, grids).
- **Clone cost:** cloning `Vec`/`String` per recursion or per BFS state can dominate; borrow indices/arenas instead.
- **`Rc<RefCell>` overhead:** runtime borrow flag + refcount; prefer `Box` trees or arenas for performance-critical custom structures; only use `Rc<RefCell>` to match LeetCode API or shared graph needs.
- **Recursion:** Rust stack default ~8MB; recursion depth of 1e5 can overflow. Use iterative DFS/BFS/DP for large graphs/paths (1192, 545? not present, 1044 SAM iterative).
- **Numeric types:** `i64` arithmetic is as fast as `i32` on 64-bit; default to `i64` for money/sums/counts then narrow when required.
- **Tests:** each file has `#[cfg(test)]` with examples and edges; run `cargo test` after edits. `cargo test p0004` filters by module name.

---

## 8. Cross-language quick contrast (Rust vs C vs Python)

| Concern | Rust | C | Python |
|---|---|---|---|
| Memory safety | safe by default; `unsafe` localized | manual pointers/malloc/free; UB easy | GC, no manual memory |
| Collections | std HashMap/BTreeMap/BinaryHeap/VecDeque | mostly manual arrays/custom structs | dict/set/heapq/deque/list |
| Ordered map | BTreeMap built-in | implement/third-party | no std (bisect/sortedcontainers) |
| Strings | UTF-8 String/&str; bytes view | char* bytes, manual length | immutable Unicode str, slicing |
| Mutable linked structures | Box/arena/Rc<RefCell> choices | raw pointers | object references GC |
| Overflow | debug panic, release wrap; explicit casts | signed overflow UB | arbitrary precision ints |
| Recursion depth | OS stack; risk | OS stack; risk | default ~1000, raise manually |
| Min-heap | BinaryHeap<Reverse<T>> | implement manually | heapq (min) |
| Random | no built-in fast RNG; custom PRNG | rand() | random module |
| Performance | near-C with safe abstractions; borrowck can force redesign | highest control/verbosity | concise/slow loops; big ints |

---

## 9. Study exercises

1. Rewrite 460 LFU using `Rc<RefCell<Node>>` with weak prev pointers and compare complexity/readability to the arena version; why are cycles a concern without `Weak`?
2. Implement 297 Serialize/Deserialize with an owned `Option<Box<Node>>` tree instead of `Rc<RefCell<TreeNode>>`; list what API adaptation LeetCode would require.
3. Convert 1192 Tarjan from recursive to iterative (or vice versa) and explain stack behavior on a 100k chain.
4. Take 1125 Smallest Sufficient Team; compare storing `Vec<usize>` per mask vs parent arrays; estimate memory.
5. In 381, replace `Cell<u64>` with a precomputed/LCG PRNG; discuss uniform distribution and bias of modulo.
6. For 149 Max Points, rewrite slope key as a custom struct implementing `Hash, Eq`; when is tuple simpler?
7. Rewrite 1044 with the `u8` byte suffix automaton using `HashMap<u8, usize>` transitions; then replace transitions with a flat sorted vector for performance.
