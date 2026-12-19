# Flashcards & Spaced Repetition Deck

Use these for daily 10–15 minute recall sessions. You can copy rows into Anki/Quizlet (CSV: front, back) or use checkboxes in a markdown viewer. Cover the **Answer** column and say the answer aloud, then check.

## Algorithm patterns

| Front | Back |
|---|---|
| When to use a monotonic **increasing** stack? | Next smaller element, largest rectangle in histogram, trapping rain water, removing bars when a lower value arrives; pop when new value breaks monotonicity; compute contribution with width to previous smaller. |
| Monotonic **decreasing** deque? | Sliding window max/min (239), shortest subarray sum ≥ K prefix deque (862); pop back dominated values, pop front expired; O(n). |
| Merge-path split? | Binary search rank x from A, y=R−x from B so A[a0+x] >= B[b0+y−1] and A[a0+x−1] <= B[b0+y]; splits merge into independent output ranges for lock-free parallel merge (also used in merge sort base). |
| 0-1 principle? | A comparator network sorts all inputs iff it sorts all 0-1 inputs; proves bitonic/odd-even networks and justifies SIMD sorting networks. |
| Odd-even transposition phases? | Alternate disjoint even/odd pair phases; ≤ n phases sufficient; same O(n²) work as bubble; stride-2 disjoint accesses allow parallelism/SIMD. |
| Interval DP pattern? | State [l,r], iterate by increasing length; choose last/first distinguished operation so subintervals are independent (burst balloons 312, strange printer 664, remove boxes 546). |
| Weighted interval scheduling? | Sort by end time; dp[i]=max(dp[i-1], profit_i+dp[p(i)]) where p(i) is last job ending ≤ start_i via binary search. |
| Set cover small universe? | Bitmask DP/BFS over masks; `dist[mask]` state count 2^m; apply each item transition mask | item_mask; reconstruct with parent array (691, 1125, 943). |
| Digit DP counting ≤ N? | Count shorter lengths, then scan digits: for each digit count smaller allowed choices × free suffix combos, continue only if current digit allowed; add N itself if valid (233, 600, 902, 2376). |
| Bipartite graph check? | 2-color via BFS/DFS; odd cycle discovered if neighbor has same color; graph is bipartite iff no odd cycle; used in 2493/68? and matching-style problems. |
| Retrograde game analysis? | Finite game graph states; terminal win/loss; compute outdegree; BFS predecessors: losing successor ⇒ winning predecessor; all successors winning ⇒ losing; unresolved = draw (913 Cat and Mouse). |
| Tarjan bridge condition? | DFS discovery disc[u], low[u]; tree edge (u,v) is a bridge iff low[v] > disc[u]; skip parent **edge id**; update low with back edges; iterative for large graphs (1192). |
| DSU complexity? | Path compression + union by size/rank gives ~O(α(n)) amortized per op; find/union; offline/reverse-time for deletions (803). |
| Kahn topological sort? | Compute indegrees, queue zeros, pop and decrement neighbors; processed count < V ⇒ cycle exists; also layer/longest path DP (329, 1857). |
| Euler trail Hierholzer? | DFS consuming edges, append node postorder, reverse result; sort edges appropriately for lexicographically smallest itinerary (332). |
| 0-1 BFS? | Edge weights 0/1; deque: cost-0 push_front, cost-1 push_back; relax distances; O(V+E) (1368). |
| Minimax Dijkstra? | Minimize maximum edge/cell along path; min-heap state cost; neighbor cost = max(current_cost, edge); first pop target = answer (778, 407). |
| Binary search on answer checklist? | Monotone feasibility predicate; clear lo/hi inclusive/exclusive; midpoint overflow-safe; upper-mid for maximize; greedy check often (410, 719, 2141, 887). |
| Pigeonhole Maximum Gap? | n values, n−1 buckets width ceil((max−min)/(n−1)); max adjacent gap spans buckets; track per-bucket min/max; O(n) (164). |
| Prefix sum + hash pattern? | Count subarrays with sum K: running prefix; map[prefix] counts, initialize {0:1}; answer += map[prefix−K]; (560, 1074). |
| Fenwick BIT operations? | 1-indexed; update i += i & (!i+1) or i & -i; prefix query i -= i & -i; coordinate compress values; point add/prefix count O(log n) (315). |
| Merge sort counting? | During merge count cross pairs with monotonic two pointers (reverse pairs 493, range sum 327) → O(n log n) offline counting. |
| Two heaps median? | Lower half max-heap, upper half min-heap; balance sizes (lo=hi or lo=hi+1); median = top(lo) or average tops (295, 480 variant). |
| Sliding window median without heaps? | Two BTreeMap<value,count> halves; min/max via first/last_key_value; rebalance sizes O(log n) (480). |
| LRU cache design? | HashMap key→node + doubly linked list (recency); get moves node to front; put evicts tail; arena indices avoid Rc<RefCell> overhead (146, 460 extends with freq buckets). |
| LFU cache design? | Freq buckets each with doubly linked LRU list + key→node map + min_freq; access moves to freq+1 bucket; evict LRU from min_freq; O(1) (460). |
| All O`one design? | Buckets by count keyed in doubly linked list of counts (or BTreeMap<count, HashSet<key>>) for O(1)/O(log n) inc/dec/getMin/getMax (432). |
| Randomized O(1) collection? | Dense Vec + HashMap<value, set of indices>; delete swaps last element into removed slot updating indices; getRandom picks random index (381). |
| Trie implementation? | Arena Vec<TrieNode> with HashMap<u8,usize> or [Option<usize>;26] children + terminal bool/word; insert/query O(L) (208, 212, 472). |
| Suffix automaton essentials? | States {len, link, next}, ≤2n−1 states; extend adds transition clones; propagate endpos counts descending len; longest repeated substring = max len with count≥2 (1044). |
| Bitmask subset enumeration? | `sub = mask; loop { ...; if sub==0 break; sub=(sub-1)&mask; }` iterates all submasks O(2^popcount). |
| `i64` overflow triggers in geometry? | Cross product (b−a)×(c−a) with coordinates 1e9 gives ~4e18 near i64 max; use i128 for safety; nearest-palindrome around 1e18 needs i128. |
| Weighted median minimization? | Minimize Σ w_i |x−a_i|: sort by value, pick first value where cumulative weight ≥ total/2; compute cost with i64; convex piecewise linear (2448). |
| Sweep line skyline? | Events (x, start/end, height); sort x asc with start before end; active multiset max; emit when max height changes (218). |
| Top-k with heap? | Keep min-heap of size k for k largest (pop smallest when size>k); avoid sorting entire array; or quickselect O(n) average (215, 347). |

## Rust language cards

| Front | Back |
|---|---|
| Ownership rules? | One owner; drop when owner out of scope; move or borrow (`&`/`&mut`). Prevents double free/use-after-free/dangling. |
| Borrow rules? | Many shared `&T` OR one exclusive `&mut T`, never both; references always valid; NLL ends borrow at last use. |
| `Copy` vs `Clone`? | Copy is implicit bitwise copy for trivial types; Clone explicit deep/duplicate (`clone()`); String/Vec are Clone not Copy (owns heap buffer). |
| Lifetime elision rules? | Each input ref gets a lifetime; one input → output gets it; `&self`/`&mut self` output gets self's; otherwise annotate. |
| `'static` meaning? | `&'static T` valid whole program; bound `T: 'static` means no non-static references (owned/self-contained), not "lives forever". |
| `split_at_mut`? | Safely split `&mut [T]` into two disjoint mutable slices; enables parallel mutable chunk work and dual borrows without unsafe. |
| Trait object safety requirements? | No generic methods, no `Self` by value returns (unless `where Self: Sized`), no associated consts unconstrained; object-safe methods dispatch via vtable. |
| Generics vs `dyn Trait`? | Generics monomorphized/static dispatch/inlined, larger code; dyn vtable/runtime dispatch, heterogeneous, smaller code/no inlining, object-safe only. |
| Orphan rule? | Impl trait for type only if trait or type is local; newtype wrapper enables foreign trait on foreign type. |
| Associated type vs generic param? | Associated type: one impl choice per type (`Iterator::Item`); generic param allows multiple impls for different types (`Add<Rhs>`). |
| `Box` vs `Rc` vs `Arc`? | Box single owner heap; Rc single-thread shared refcount; Arc atomic shared refcount; Rc/Arc immutable without interior mutability; cycles leak unless `Weak`. |
| `Cell` vs `RefCell`? | Cell Copy data, get/set no guards/no panic; RefCell runtime borrow flags, borrow/borrow_mut guards, panic/try on violation, non-Copy allowed; both !Sync. |
| `UnsafeCell` role? | Only legal interior mutability primitive; tells compiler shared ref may mutate; safety/synchronization manual; foundation of Cell/RefCell/Mutex/atomics. |
| `Pin` why? | Self-referential types (async futures) cannot move after polling; Pin guarantees !Unpin pointee stays put; Waker polls. |
| `Cow`? | Clone-on-write: Borrowed(&T) or Owned(T); avoid allocation when input needs no transformation; `Into<Cow>` flexible APIs. |
| `?` operator? | Unwrap Ok/Some; on Err/None early return after `From::from` conversion; requires Result/Option/Try return type. |
| Result vs Option vs panic? | Option absence; Result recoverable failure/context; panic invariant bug/unrecoverable (unwinds by default, abort profile, not across FFI). |
| Library vs app error design? | Library: typed error enum implements Error/Display/From, no unwrap on user input; App: anyhow context/Box<dyn Error> aggregation allowed. |
| `Fn` vs `FnMut` vs `FnOnce`? | Capture by shared ref / mutable ref / value; hierarchy Fn ⊂ FnMut ⊂ FnOnce; move closure captures values for threads. |
| `impl Iterator` return? | Opaque concrete iterator type, static dispatch/no allocation; lifetime ties to input `+ '_`; unlike `Box<dyn Iterator>` no vtable. |
| Iterator zero-cost? | Adapters are lazy monomorphized wrappers inlined into loops; no allocation; collect decides output container. |
| `Send` vs `Sync`? | Send: safe to move across threads; Sync: &T safe to share (T:Sync iff &T:Send); Rc/raw ptr neither; Cell !Sync; Mutex<T:Sync? Sync if T:Send>. |
| Mutex vs RwLock? | Mutex exclusive one mode; RwLock many readers or one writer; both poison on panic; not async-aware; don't hold across await. |
| Condvar wait rule? | Always wait in while loop with MutexGuard because spurious wakeups and stolen notifications; notify doesn't hold lock; two condvars bounded queue. |
| `thread::scope` advantage? | Threads guaranteed joined before scope returns; can borrow non-'static local data; scope propagates panics; avoids Arc for shared borrows. |
| Atomic orderings? | Relaxed=atomicity only; Release store publishes prior writes; Acquire load syncs with release; AcqRel RMW; SeqCst global order (simplest/slowest). |
| What is a Future? | Trait `poll(Pin<&mut Self>, &mut Context) -> Poll<T>`; lazy state machine; Ready/Pending; Waker re-schedules; async/await sugar; std no runtime. |
| Why no blocking in async? | Blocks executor worker thread starving other tasks; use async sleep/I/O, spawn_blocking for CPU/blocking, yield_now/chunk CPU. |
| Why MutexGuard across await bad? | Guard !Send → future !Send on multi-thread Tokio; deadlock risk; drop before await or use tokio::sync::Mutex. |
| panic vs abort? | Unwind runs destructors, JoinHandle returns Err, catches with catch_unwind; panic=abort terminates immediately, smaller/faster, no destructors. |
| `unsafe` permits? | Deref/arithmetic raw pointers, call unsafe fn, impl unsafe traits, UnsafeCell mutation, static mut, unions, transmute; still borrow checked; program must uphold invariants or UB. |
| Soundness vs safety? | Safe API must not cause UB for any safe input; unsound = safe fn causing UB (wrong lifetime, bad Send impl, uninit read, invalid transmute); unsafe fn can require preconditions but sound when met. |
| FFI essentials? | extern "C" decls, #[repr(C)] types, CString/CStr/CStr, same allocator free, no unwind across FFI, validate pointers/null, document thread safety; bindgen optional. |
| Cargo workspace? | Multi-crate repo sharing Cargo.lock/target/versions via [workspace] members; path deps; run `cargo test -p crate`. |
| Clippy/fmt/CI? | cargo fmt --check, cargo clippy -- -D warnings, cargo test (+ doctests/integration), audit/deny, MSRV; run in CI. |
| Common Rust perf traps? | Unneeded clone/String, format! in hot loops, HashMap for small ints, Rc<RefCell> graphs, bounds checks in hot loops, contention, debug build, DCE microbench. |
| `BTreeMap` vs `HashMap`? | BTreeMap O(log n) ordered/range/first/last_key_value deterministic; HashMap avg O(1) unordered randomized SipHash; ranges need BTree. |
| `BinaryHeap` min-heap? | Max-heap by default using Ord; wrap in `std::cmp::Reverse<T>` for min; no decrease-key; tuples implement lexicographic Ord. |
| `Vec` iterator invalidation? | Iterating borrows Vec; mutating (push/remove) needs &mut and may reallocate/invalidate; collect or use indices/retain/drain. |
| `String` vs `str` indexing? | UTF-8 byte storage; `&str` slice ptr+len; no O(1) char index; use `as_bytes()` for ASCII or `.chars()`/char_indices; slicing panics off char boundary. |
| Rust editions? | 2015/2018/2021/2024 opt-in breaking changes; crates on different editions interoperate; set in Cargo.toml. |
| Idiomatic API guidelines? | Flexible inputs (&str/&[T]/AsRef/Into), return impl Iterator/Result, newtypes, enums for state, common traits, doc Panics/Errors/Safety, #[non_exhaustive], encapsulate unsafe. |
| Rust vs C/Python? | Rust: ownership/RAII + compile-time safety like C speed; C: manual memory/UB; Python: GC/exceptions/duck typing, slower loops, big ints. |

## How to use with Anki

1. Copy the tables into a CSV (`front,back`) or create cards manually; keep 10–20 new cards/day.
2. Interleave algorithm cards and Rust cards. Review daily; mature cards at 21+ day intervals.
3. For missed cards, open the linked deep dive/problem and re-derive the concept rather than memorizing prose.
