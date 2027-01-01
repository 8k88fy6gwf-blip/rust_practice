# Core Data Structures Deep Primer

A systems-level guide to memory layout, invariants, asymptotic trade-offs, and
idiomatic Rust representations.

---

## 1. Memory Hierarchy Mental Model

Big-O ignores hardware reality. On modern CPUs, a cache miss costs ~200 cycles
while an L1 hit costs ~4 cycles — roughly a **50x** gap.

```text
  CPU Registers  (~1 KB,   ~1 cyc)   <-- locals, loop counters
  L1 Cache       (~32 KB,  ~4 cyc)   <-- hot working slice
  L2 / L3 Cache  (~256KB-64MB, 12-40 cyc)
  Main RAM       (~GBs,    ~200 cyc) <-- pointer chasing dies here!
  NVMe / Disk    (~TBs,    ~10^5 cyc)

  Cache line = 64 bytes (16 x i32, or 8 x u64)
  Contiguous Vec (AoS / SoA): hardware prefetcher streams lines at full speed.
  Pointer-chasing nodes:      1 random DRAM stall per hop.
```

- **Stack vs Heap:** Fixed-size local values live on the stack (bump pointer,
  zero allocator overhead). `Vec`, `Box`, and `HashMap` keep a small header on
  the stack pointing to a contiguous heap allocation.
- **AoS vs SoA:** Prefer `Vec<Node>` (Array of Structs) when accessing all
  fields of one node together; prefer SoA (`struct Nodes { val: Vec<i32>, ... }`)
  when scanning one hot field (e.g., keys during search) across many items.

---

## 2. Complexity & Trade-Off Matrix

| Structure | Access | Search | Insert | Delete | Locality | Rust Std / Crate |
| :--- | :-: | :-: | :-: | :-: | :-: | :--- |
| `Vec<T>` | `O(1)` | `O(n)` | `O(1)*` back | `O(1)` back | Best | `std::vec::Vec` |
| `VecDeque<T>` | `O(1)` | `O(n)` | `O(1)*` ends | `O(1)` ends | Best | `std::collections::VecDeque` |
| Linked list | `O(n)` | `O(n)` | `O(1)` at ref | `O(1)` at ref | Worst | Avoid (`slotmap`/arena) |
| HashMap (Swiss) | `-` | `O(1)*` | `O(1)*` | `O(1)*` | Good | `HashMap` (`hashbrown`) |
| B-Tree (`B=6`) | `-` | `O(log n)` | `O(log n)` | `O(log n)` | Great | `std::collections::BTreeMap` |
| AVL / RB Tree | `-` | `O(log n)` | `O(log n)` | `O(log n)` | Poor | Custom / rare in Rust |
| Binary Heap | top `O(1)` | `O(n)` | `O(log n)` | pop `O(log n)` | Good | `BinaryHeap` |
| Trie | `O(L)` | `O(L)` | `O(L)` | `O(L)` | Fair | Custom `Vec<Node>` |
| DSU | `-` | `O(a(n))` | `O(a(n))` | Rollback | Good | Custom `Vec<usize>` |
| Fenwick (BIT) | pref `O(log n)` | `-` | `O(log n)` | `-` | Great | Custom `Vec<i64>` |
| SegTree (iter) | rng `O(log n)` | `-` | `O(log n)` | `-` | Good | Custom `Vec<T>` (`2n`) |
| Sparse Table | rng `O(1)` | `-` | static | static | Great | Custom `Vec<Vec<T>>` |
| Skip List | `-` | `O(log n)` exp | `O(log n)` exp | `O(log n)` exp | Poor | `crossbeam-skiplist` |

`*` = amortized expected time. `a(n)` = inverse Ackermann (`<= 4` for all
practical `n`). `L` = key length.

---

## 3. Deep Dives

### 3.1 Dynamic Array (`Vec`), Ring Buffer (`VecDeque`) & `SmallVec`
- **Mental model:** `Vec` = `(ptr, len, cap)` owning contiguous slots; grows
  by 2x when `len == cap`. `VecDeque` wraps a single buffer with modular `head`
  and `len` indices so both ends push/pop in `O(1)*`. `SmallVec<[T; K]>` keeps
  up to `K` items inline on the stack (enum-like) and spills to the heap only
  when `len > K`.
- **Invariants:** `0 <= len <= cap`; slots `0..len` initialized, `len..cap`
  uninitialized. `VecDeque` uses modular head/len indexing; wraparound is handled by a branch/subtract, not power-of-two masking.
- **Use vs avoid:** Default to `Vec` for almost everything. Use `swap_remove(i)`
  for `O(1)` unordered deletion. Avoid `Vec::remove(0)` in loops (`O(n)` shift)
  — use `VecDeque::pop_front()`.
- **Rust idiom:** Pre-size with `Vec::with_capacity(n)`. Use `make_contiguous()`
  when you need a single `&mut [T]` slice view of a `VecDeque`.

### 3.2 Linked Lists vs Arena Indices (Generational Handles)
- **Mental model:** Classic heap-allocated doubly linked lists fight Rust's
  borrow checker and trash CPU cache. Instead, store nodes in a `Vec<Slot<T>>`
  and refer to them by integer indices (or `(index, generation)` handles to
  catch use-after-free).
- **Invariants:** Each free slot sits in an intrusive free-list; freeing increments
  `slot.gen` so stale handles fail `slot.gen == handle.gen`.
- **Use vs avoid:** Use arenas for graphs, DOMs, LRU caches, ASTs, and ECS.
  Almost never write `Option<Box<Node<T>>>` in production Rust.
```rust
#[derive(Copy, Clone, Eq, PartialEq)]
struct Handle { idx: u32, gen: u32 }
struct Slot<T> { gen: u32, val: Option<T> }
struct Arena<T> { slots: Vec<Slot<T>>, free: Vec<u32> }
impl<T> Arena<T> {
    fn insert(&mut self, val: T) -> Handle {
        if let Some(i) = self.free.pop() {
            let s = &mut self.slots[i as usize];
            s.val = Some(val);
            Handle { idx: i, gen: s.gen }
        } else {
            let i = self.slots.len() as u32;
            self.slots.push(Slot { gen: 0, val: Some(val) });
            Handle { idx: i, gen: 0 }
        }
    }
    fn get(&self, h: Handle) -> Option<&T> {
        self.slots.get(h.idx as usize).filter(|s| s.gen == h.gen)?.val.as_ref()
    }
    fn remove(&mut self, h: Handle) -> Option<T> {
        let s = self.slots.get_mut(h.idx as usize)?;
        if s.gen != h.gen { return None; }
        s.gen = s.gen.wrapping_add(1);
        self.free.push(h.idx);
        s.val.take()
    }
}
```

### 3.3 Hash Tables (Chaining, Open Addressing, Robin Hood & SwissTable)
- **Mental model:** Map key -> 64-bit hash -> bucket index.
  - *Separate chaining:* array of linked lists; handles high load factor but
    suffers cache misses per node.
  - *Linear probing (open addressing):* store entries inline; probe `i, i+1, ...`.
    Needs tombstones on delete (or backward-shift deletion).
  - *Robin Hood:* steal from the rich (short probe distance) to keep variance
    tight; early-stop lookup once `probe_dist > entry.dist`.
  - *SwissTable (`std::collections::HashMap` via `hashbrown`):* derives the bucket
    index from the low hash bits and uses the **top 7 bits** as the fingerprint
    `H2`. A parallel 16-byte control array stores `EMPTY = 0xFF`, `DELETED = 0x80`,
    or a full slot's 7-bit `H2` (high bit 0), so SIMD compares 16 tags in ~2
    instructions before ever touching a key!
```text
Hash (64b): [ bucket-index bits ... | H2 (top 7 bits) ]
Ctrl[g]:    [ 0xFF | 0x1A | 0x7F | 0x1A | ... ]  <-- 16B SIMD tag compare (0xFF empty, 0x80 deleted)
Slots[g]:   [  --  | K,V  | K,V  | K,V  | ... ]  <-- deref ONLY on H2 hit
```
- **Use vs avoid:** Default to `HashMap` (SipHash DoS-safe); swap to `FxHashMap`
  or `AHashMap` for trusted keys in hot loops. Note: `BTreeMap` beats `HashMap`
  when you need range queries or deterministic iteration order.

### 3.4 Balanced BSTs (AVL vs Red-Black) & B / B+ Trees
- **Mental model:** Binary search trees with height guarantees:
  - *AVL:* `|height(L) - height(R)| <= 1` -> tighter height (`<= 1.44 log2 n`),
    faster reads, slightly more rotations on writes.
  - *Red-Black:* black-height equal on all root-to-leaf paths, no two adjacent
    reds -> `height <= 2 log2(n+1)`, at most 2 rotations per insert, 3 per delete.
  - *B-Tree (`B=6` in Rust std):* wide nodes (`B-1` to `2B-1` keys) pack keys
    into cache lines (or 4KB–16KB disk pages in databases!). Height shrinks by
    factor `log2(B)`.
  - *B+ Tree:* stores all values in leaves connected by sibling pointers —
    higher internal fanout and blazing sequential range scans (InnoDB, Postgres).
- **Use vs avoid:** In Rust, `BTreeMap`/`BTreeSet` beats pointer-based AVL/RB
  trees on both speed and memory due to cache locality. Use `range(l..=r)` for
  predecessor/successor queries.

### 3.5 Binary Heap & Indexed Priority Queue
- **Mental model:** Complete binary tree packed into a `Vec<T>` with no pointers:
  `parent(i) = (i - 1) / 2`, `left = 2i + 1`, `right = 2i + 2`.
  Invariant: `a[parent(i)] >= a[i]` (max-heap).
- **Indexed PQ:** Maintain a parallel `pos[id] -> heap_index` array (updated on
  every swap) to support `decrease_key(id, new_val)` and `remove(id)` in
  `O(log n)`.
- **Use vs avoid:** In Dijkstra, a plain `BinaryHeap` with lazy deletion (skip
  stale pops) is usually faster than an Indexed PQ in practice because of fewer
  indirections and smaller memory footprint. Build a heap from a slice in `O(n)`
  via `BinaryHeap::from(vec)` (Floyd bottom-up sift-down).

### 3.6 Trie, Radix/Patricia Tree & Suffix Automaton
- **Mental model:**
  - *Trie:* prefix tree where edges are symbols; shared prefixes share nodes.
    Store nodes in a `Vec<Node>` with `next: [u32; 26]` (or `HashMap` for sparse).
  - *Radix / Patricia tree:* compresses single-child chains into multi-byte edge
    labels — huge memory reduction for sparse keys (IP routing, caches).
  - *Suffix Automaton (SAM):* minimal deterministic automaton accepting *every*
    substring of `s`. Constructed online in `O(n)` time and `<= 2n - 1` states!
    Each state represents an equivalence class of substrings with the same
    `endpos` set; `link[v]` points to the longest proper suffix in a smaller class.
- **Use vs avoid:** Use a binary trie (`[u32; 2]`) for max-XOR queries over
  integers. For general string matching with small alphabet, prefer KMP/Z or
  Aho-Corasick (multiple patterns) over raw tries.

### 3.7 Disjoint Set Union (Path Halving + Union by Size + Rollback)
- **Mental model:** Forest of rooted trees representing partitioned sets.
- **Invariants:** `size[root]` >= `size` of any single subtree; every union
  attaches the smaller tree under the larger (`depth <= log2 n` even without
  path compression!). Adding path halving (`p[x] = p[p[x]]`) yields `O(a(n))`.
- **Rollback DSU (for offline dynamic connectivity / D&C on time):** *Disable*
  path compression (keep union by size -> `O(log n)` find). Push `(b, old_sz_a)`
  to a history stack on every union and restore in `O(1)` when backtracking!
```rust
struct RollbackDsu { p: Vec<usize>, sz: Vec<usize>, hist: Vec<(usize, usize)> }
impl RollbackDsu {
    fn find(&self, mut x: usize) -> usize { while self.p[x] != x { x = self.p[x]; } x }
    fn unite(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b { self.hist.push((usize::MAX, 0)); return false; }
        if self.sz[a] < self.sz[b] { std::mem::swap(&mut a, &mut b); }
        self.hist.push((b, self.sz[a]));
        self.p[b] = a; self.sz[a] += self.sz[b]; true
    }
    fn rollback(&mut self) {
        let (b, old_sz) = self.hist.pop().unwrap();
        if b != usize::MAX { let a = self.p[b]; self.p[b] = b; self.sz[a] = old_sz; }
    }
}
```

### 3.8 Fenwick Tree (BIT) & Segment Tree
- **Fenwick Tree (BIT):** 1-indexed array where `bit[i]` aggregates the range
  `(i - lsb(i), i]`, with `lsb(i) = i & -i` (`i & i.wrapping_neg()` in Rust).
  Prefix query strips `lsb`; point update adds `lsb`. Only `n` elements!
```text
index i:  1     2     3     4     5     6     7     8
range:   [1]  [1..2] [3]  [1..4] [5]  [5..6] [7]  [1..8]
```
  To compute `sum(1..=7)`: `bit[7] + bit[6] + bit[4]` (`7 -> 6 -> 4 -> 0`).
  To add at `i = 3`: update `bit[3], bit[4], bit[8]` (`3 -> 4 -> 8`).
- **Iterative Segment Tree (`2n` array):** Leaves live at `t[n..2n]`, internal
  nodes at `t[1..n]`. Non-recursive, tiny constant factor, great locality.
```rust
struct SegTree { n: usize, t: Vec<i64> } // range sum, half-open [l, r)
impl SegTree {
    fn new(a: &[i64]) -> Self {
        let n = a.len();
        let mut t = vec![0; 2 * n];
        t[n..].copy_from_slice(a);
        for i in (1..n).rev() { t[i] = t[2 * i] + t[2 * i + 1]; }
        Self { n, t }
    }
    fn set(&mut self, mut i: usize, v: i64) {
        i += self.n; self.t[i] = v;
        while i > 1 { i >>= 1; self.t[i] = self.t[2 * i] + self.t[2 * i + 1]; }
    }
    fn query(&self, mut l: usize, mut r: usize) -> i64 {
        let (mut s, n) = (0, self.n); l += n; r += n;
        while l < r {
            if l & 1 == 1 { s += self.t[l]; l += 1; }
            if r & 1 == 1 { r -= 1; s += self.t[r]; }
            l >>= 1; r >>= 1;
        }
        s
    }
}
```
- **Lazy propagation:** Store a pending `lazy[node]` tag for range updates;
  push tags down to children only when descending into them (`O(log n)`).
- **Persistent SegTree:** Store child indices in an arena `Vec<Node>` and clone
  only the `O(log n)` nodes along the root-to-leaf update path — preserves every
  historical version for range k-th smallest queries.

### 3.9 Sparse Table & Skip Lists
- **Sparse Table:** Precompute `st[k][i] = op(a[i..i + 2^k])` in `O(n log n)`.
  For **idempotent** ops (`min`, `max`, `gcd`, `&`, `|`), overlapping halves
  `op(st[k][l], st[k][r - 2^k])` answer static RMQ in **`O(1)`**!
- **Skip List:** Layered sorted linked list; each node promotes to the next
  level with prob `1/2` (coin flip). Expected `O(log n)` search/insert/delete,
  lock-free friendly (used in Redis ZSETs, LevelDB memtables, `crossbeam`).

### 3.10 Probabilistic Structures (Sublinear Space)
All trade a tiny, tunable error rate for massive memory savings.

| Structure | Answers | Error Mode | Space |
| :--- | :--- | :--- | :--- |
| **Bloom Filter** | Set membership | False positives only (no delete) | `~1.44 log2(1/eps)` bits/key |
| **Cuckoo Filter** | Membership + delete | False positives; compact fingerprints | Better than Bloom for `eps < 3%` |
| **HyperLogLog** | Distinct count `|S|` | ~`1.04 / sqrt(m)` std error | `m` 6-bit regs (e.g. 12 KB -> ~0.8%) |
| **Count-Min Sketch** | Point frequencies | Overestimate only (`<= eps * N` w/p `1-delta`) | `d * w` counters (`w=ceil(e/eps), d=ceil(ln(1/delta))`) |

- **Bloom intuition:** `m`-bit array, `k` hashes; optimal `k = (m/n) ln 2`.
- **HyperLogLog intuition:** Hash items uniformly; seeing a run of `rho` leading
  zeros occurs ~once per `2^rho` unique items. Split into `m` buckets and take
  the **harmonic mean** of `2^max_rho` to crush outlier variance.
- **Count-Min intuition:** `d` independent hash rows of width `w`; increment
  `table[r][h_r(x)]`, query returns `min_r table[r][h_r(x)]`. Always take min!

---

## 4. Choosing a Structure in Rust (Quick Guide)

```text
Need ordered sequence?        -> Vec (or VecDeque for both ends)
Need O(1) lookup by key?      -> HashMap (FxHashMap for trusted hot keys)
Need sorted keys / ranges?    -> BTreeMap / BTreeSet (cache-friendly B=6)
Need dynamic graph/DOM nodes? -> Arena Vec<Slot<T>> + generational Handle
Need top-K / priority queue?  -> BinaryHeap (Reverse for min-heap)
Need connectivity / Kruskal?  -> Dsu (add rollback stack for offline D&C)
Need point upd + range sum?   -> Fenwick Tree (BIT) — 10 lines, tiny RAM
Need range upd + range query? -> Lazy SegTree (non-idempotent)
Need static min/max/gcd RMQ?  -> Sparse Table — O(1) queries
Need huge set membership?     -> Bloom / Cuckoo Filter
Need huge distinct count?     -> HyperLogLog
```

### Compact Bloom Filter Idiom (Double Hashing)
Kirsch-Mitzenmacher shows `h_i(x) = h1(x) + i * h2(x)` matches `k` independent
hashes asymptotically while computing only two hashes:
```rust
struct Bloom { bits: Vec<u64>, m: usize, k: usize }
impl Bloom {
    fn new(m_bits: usize, k: usize) -> Self {
        Self { bits: vec![0; m_bits.div_ceil(64)], m: m_bits, k }
    }
    fn insert(&mut self, h1: u64, h2: u64) {
        for i in 0..self.k as u64 {
            let b = (h1.wrapping_add(i.wrapping_mul(h2)) as usize) % self.m;
            self.bits[b / 64] |= 1 << (b % 64);
        }
    }
    fn maybe_contains(&self, h1: u64, h2: u64) -> bool {
        (0..self.k as u64).all(|i| {
            let b = (h1.wrapping_add(i.wrapping_mul(h2)) as usize) % self.m;
            (self.bits[b / 64] >> (b % 64)) & 1 == 1
        })
    }
}
```
