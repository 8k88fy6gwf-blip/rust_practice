# Data Structures & Design — Theory & Rust Twists

Design problems test **which operations must be fast** and how to maintain invariants across updates. Start by writing the required operation complexity table (`get/put/add/remove/query`), then choose structures. Amortized analysis matters: e.g., a move-to-front list is O(1) per access because each node is relinked, and heaps with lazy deletion are amortized O(log n).

## 1. Heaps & two-heap patterns

- **28/295 Find Median from Data Stream:** lower half max-heap, upper half min-heap, balanced sizes; O(log n) insertion, O(1) median.
- **239 Sliding Window Maximum** is monotonic deque (see search deep dive); **480 Sliding Window Median** uses two ordered halves with deletion.
- **23 Merge k Sorted Lists**, **55 Smallest Range K Lists**, **77/871 Refueling**, **407 Rain Water II**, **778 Swim**, **632** use min/max heaps.
- **Rust:** `BinaryHeap<T>` is max-heap; `BinaryHeap<Reverse<T>>` for min. Tuples derive `Ord` lexicographically, handy for `(cost, node)`. Peek with `.peek()`, pop/push O(log n). No built-in decrease-key (use lazy duplicates + stale checks).
- **Lazy deletion:** for sliding median with heaps, maintain `delayed: HashMap<T, usize>` counts; clean tops lazily. Rust `BTreeMap` halves can avoid lazy heaps entirely (see below).

## 2. Ordered maps & multisets (`BTreeMap`)

`BTreeMap<K,V>` is Rust's std balanced ordered map: O(log n) insert/remove/range queries, iteration sorted, `first_key_value`/`last_key_value`, `range(..=x).next_back()` predecessor, `range(x..).next()` successor. Great for:

- **352 Data Stream as Disjoint Intervals** / **715 Range Module:** interval merging/splitting with predecessor/successor search.
- **48 Sliding Window Median:** two `BTreeMap<i32, usize>` count maps for lower/upper halves; min/max via first/last key; duplicates handled by counts.
- **732 My Calendar III:** dynamic segment tree or ordered event map; range add/max.
- **975 Odd Even Jump:** right-to-left `BTreeMap<value, index>` for next ≥ / ≤ values.
- **218 Skyline:** active heights multiset via `BTreeMap<height, count>` or heap+lazy deletion.
- **C/Python contrast:** C has no std ordered map (hand-roll treap/AVL/sorted arrays); Python lacks std trees (`sortedcontainers` external); bisect on lists has O(n) insert/delete. Rust std's `BTreeMap` is a big ergonomic win.

## 3. Caches & O(1) design

- **146/460 LFU Cache** and LRU variants: hash map value→node + doubly linked list ordered by recency/frequency; O(1) get/put with node relinking. LFU adds freq buckets and `min_freq`.
- **432 All O`one Data Structure:** frequency buckets + ordered bucket keys with min/max; doubly linked list of buckets gives strict O(1); `BTreeMap<freq, HashSet<key>>` gives O(log distinct) and is accepted/cleaner in Rust.
- **381 Insert Delete GetRandom O(1) Duplicates:** dense `Vec` + `HashMap<value, HashSet<usize>>`; remove swaps with last element, updating index sets; random uses a PRNG.
- **895 Maximum Frequency Stack:** per-frequency stacks + counts; O(1) amortized.
- **Design invariants:** always state what `get`, `put`, `remove` do to all auxiliary maps/sets in both branches (new key, existing key, capacity eviction, duplicate indices).

## 4. Linked structures in Rust: ownership patterns

This is where Rust differs most from C/Python:

| Approach | Pros | Cons | Used where |
|---|---|---|---|
| `Option<Box<Node>>` | true ownership, no cycles, simple trees/lists | moving out needs `.take()`; recursive drop can stack-overflow for huge lists; no sharing | linked lists 25, binary trees |
| `Rc<RefCell<Node>>` | shared graph/tree handles; matches LeetCode APIs | runtime borrow checks, cycles leak, overhead | LeetCode tree types (124, 297, 968) |
| Arena + indices (`Vec<Node>`, `usize` links) | fast, cache-friendly, no borrow headaches, safe indexing | manual free-list/linking logic; sentinel indices | LFU 460, AllOne 432, linked structures in hot paths |
| Generational/index keys | prevents stale-index bugs after deletions | slightly more bookkeeping | caches with slots |

- **132-arena-linked lists:** store nodes in `Vec<Node>` with `prev/next: usize` sentinel `usize::MAX` or `Option<usize>`. Relinking is just field updates; no `Rc` allocation per node. This is how efficient Rust LFU is usually written.
- **For LeetCode tree APIs** (`Option<Rc<RefCell<TreeNode>>>`): clone child handles before recursive calls or avoid holding `Ref` borrows across calls; if implementing locally, `Option<Box<TreeNode>>` or arena is simpler/faster.
- **Randomness without crate:** `381` uses deterministic xorshift in a `Cell<u64>` because `get_random(&self)` must mutate RNG state through `&self`. `Cell` gives interior mutability for `Copy` types without borrow overhead; `RefCell` would work too. In production code, add a seed from time/OS; deterministic seed passes LeetCode tests and is reproducible.

## 5. Interval structures

- **38/352 /715 /732:** ordered interval maps; half-open `[l, r)` conventions avoid off-by-one; merging emails adjacent/overlapping intervals; splitting on removal.
- General interval operations: find predecessor/successor, merge, split, sweep; complexity O(log n) per op with BTreeMap; Python list+bisect O(n) per op unless third-party `sortedcontainers`.

## 6. Priority / lexicographic order structures

- **440 K-th Smallest in Lexicographical Order:** virtual trie counting, no explicit tree; O(log² n).
- **218 Skyline:** sort events by x; start before end at same x; max active height multiset.
- **48 Sliding Window Median:** ordered multiset with counts (`BTreeMap`), not order-stat tree; median from extremes works because only need min/max of halves.
- **295 Median Stream:** two heaps simpler than tree.
- **381 Randomized collection:** uniform sampling from dense array is O(1); no tree needed.

## Rust twists & pitfalls

- **`BinaryHeap` max vs min:** reverse ordering with `Reverse`; custom structs need `Ord` (derive `PartialEq, Eq, PartialOrd, Ord` on tuple payloads; careful for ties).
- **`BTreeMap` key mutation:** keys immutable while in map; to update interval bounds remove and reinsert; collect keys to remove into `Vec` before mutating while iterating.
- **`HashSet<usize>` removal:** swap-remove index updates must remove old index from moved value's set and insert new one; order matters when removing last element.
- **Borrowing in doubly linked list arena:** avoid holding `&mut Node` while touching another node; copy indices/fields into locals first; split borrows or use helper methods taking `&mut Vec<Node>`.
- **`usize` index sentinel:** `Option<usize>` is clearer/safer than `usize::MAX`; `Option<usize>` is 16 bytes due to no niche; sentinel + helper methods may be faster; document choice.
- **`Cell<u64>` RNG:** xorshift:
  ```rust
  fn next(&self) -> u64 { let mut x = self.0.get(); x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0.set(x); x }
  ```
  Mask/modulo bias negligible for tests; choose index `(x % len as u64) as usize`.
- **`HashMap` determinism:** default RandomState is seeded randomly; iteration order varies. Sort keys before output (e.g., Number of Atoms output sorted lexicographically) or use `BTreeMap`.
- **Complexity claims:** `BTreeMap` O(log n) may be accepted where problem asks average O(1); strict O(1) designs need linked-list buckets (AllOne) or hash+arrays (LRU/LFU). State expected/amortized barriers in README/doc comments.

## C / Python contrasts

- **C:** no standard hash map/tree/heap — design problems in C mean implementing hash tables, doubly linked lists, heaps, balanced trees manually; pointer bugs (dangling/free order) are common; `qsort` not enough. Rust's std collections are a major advantage.
- **Python:** `dict`/`set` are super concise; `heapq` min-heap; `OrderedDict` for LRU/LFU-ish; no built-in balanced tree (use `bisect`/heaps lazy or external `sortedcontainers`); `random.choice` built in; GC removes memory management.
- **Rust:** `HashMap`, `BTreeMap`, `BinaryHeap`, `VecDeque`, `Cell` cover most needs; the real friction is linked structures (use arenas) and simultaneous borrows of different fields. Learn to lean on indices and small helper methods.

## Exercises

1. Implement LRU cache three ways (arena linked list, `HashMap` + timestamps sorted? no, `VecDeque` naive) and compare complexity.
2. In 460 LFU, explain why storing `min_freq` lets eviction be O(1); what invariant must be maintained on every get/put?
3. Design 352 with `BTreeMap` and check every case: value entirely before/inside/after existing intervals, touching endpoints, merging multiple intervals.
4. For 381, show why the set of positions is needed for duplicates; what goes wrong if you store only one position per value and swap-remove?
5. In 732, compare dynamic segment tree vs offline BTreeMap difference sweep for max overlap; when is each preferable?
