# Lifetimes, Smart Pointers & Interior Mutability

Every reference in Rust carries a lifetime: the region of validity during which the referenced data is guaranteed to live. Most lifetimes are inferred; annotations only appear when a function or type signature has to express a relationship the compiler cannot guess. This primer covers lifetime notation and elision, variance, then the ownership toolbox — `Box`, `Rc`, `Arc`, `Weak`, `RefCell`, `Cell`, `Cow`, `OnceLock`, and `Pin` — with guidance on when each is the right tool.

---

## 1. Lifetimes as Contracts

A reference `&'a T` is a borrow valid for some region `'a`. The borrow checker verifies:

1. The referent outlives `'a` (no dangling references).
2. While the borrow is live, the referent respects aliasing rules (many shared or one mutable).
3. Values are not moved or mutated in ways that invalidate outstanding references.

Lifetime annotations do not change runtime behavior; they *describe* relationships so callers and callees can be checked separately.

```rust
// Without annotations this fails: which input does the output borrow?
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

The signature says: for any inputs valid for `'a`, the output is valid for at most `'a`. The compiler then chooses a concrete `'a` at each call site as the intersection of the inputs' regions.

### Elision Rules

Lifetime elision lets you omit annotations in common cases:

1. Each elided input reference gets its own fresh lifetime parameter.
2. If there is exactly one input lifetime, it is assigned to all elided output lifetimes.
3. If there is `&self` or `&mut self`, its lifetime is assigned to all elided output lifetimes.

```rust
fn first_word(s: &str) -> &str { /* elided: fn first_word<'a>(s: &'a str) -> &'a str */ }
impl Parser<'_> {
    fn next_token(&mut self) -> Option<&str> { /* output borrows self */ }
}
```

If a function has multiple input references and returns a reference, you must annotate which input it borrows from.

### Structs, Enums, and Traits with Lifetimes

A struct that stores a reference needs a lifetime parameter:

```rust
struct Tokenizer<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Tokenizer<'a> {
    fn new(input: &'a str) -> Self { Self { input, pos: 0 } }
    fn rest(&self) -> &'a str { &self.input[self.pos..] }
}
```

`rest` returns `&'a str`, not `&self`-bound: the slice points into the original input, so it can outlive the `Tokenizer`. This distinction is central to zero-copy parsers.

Trait objects with lifetimes: `Box<dyn Iterator<Item = &'a str> + 'a>` means the boxed iterator may borrow data for `'a`. The `+ 'a` bound says the object itself is valid for `'a`.

### `'static`

`'static` means the reference is valid for the entire program (string literals, leaked allocations, static items), or a type parameter has no borrowed data. A `T: 'static` bound means `T` contains no non-static borrows; it does **not** mean the value must live forever — owned values like `String` satisfy it too. Spawned threads and stored futures require `'static` because they may outlive the current stack frame.

### Variance (Why `&'static str` Fits in `&'a str`)

Variance describes how lifetimes in a generic type relate:

| Type | Variance in `'a` | Meaning |
| :--- | :--- | :--- |
| `&'a T` | covariant | a longer lifetime can be used where a shorter is expected |
| `&'a mut T` | covariant in `'a`, invariant in `T` | you can shorten the borrow, but not change `T`'s lifetime |
| `fn(&'a T)` | contravariant in `'a` | callers must accept any lifetime the function requests |
| `Cell<&'a T>` / `UnsafeCell<&'a T>` | invariant | interior mutability blocks lifetime shortening |
| `PhantomData<fn(&'a T)>` | contravariant | marker to influence variance |

Invariance is why `&mut Vec<&'static str>` cannot be passed where `&mut Vec<&'a str>` is expected: allowing it would let the callee store a short-lived reference into a long-lived vector.

---

## 2. Box, Rc, Arc, and Weak

### `Box<T>`

`Box<T>` uniquely owns a heap allocation. Uses:

- recursive types (`enum List { Cons(i32, Box<List>), Nil }`),
- trait objects (`Box<dyn Error>`, `Box<dyn Fn()>`),
- large values moved cheaply (only the pointer moves),
- `Box::new`, `Box::leak` (returns `&'static mut T`), `Box::from_raw` (unsafe).

Deref coercion means `&Box<T>` can call `T` methods and coerce to `&T`.

### `Rc<T>` and `Arc<T>`

Reference counting allows shared ownership:

- `Rc<T>` — single-threaded, non-atomic count; cheapest.
- `Arc<T>` — thread-safe via atomic increment/decrement; requires `T: Send + Sync` to share across threads.
- `Rc::clone(&x)` / `Arc::clone(&x)` (or `.clone()`) bumps the count, never deep-clones the inner `T`.
- `Rc::strong_count`, `Rc::weak_count`, `Rc::ptr_eq`.

Shared ownership is immutable by default (`Rc<T>` only exposes `&T`). To mutate shared data, combine with interior mutability: `Rc<RefCell<T>>` (single-threaded) or `Arc<Mutex<T>>` (thread-safe).

### `Weak<T>`

`Weak<T>` holds a non-owning reference that does not keep the allocation alive. `Weak::upgrade() -> Option<Rc<T>>` returns `Some` if strong count is non-zero. Use `Weak` to break reference cycles in graphs, parent pointers in trees, observers, and caches.

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

let parent = Rc::new(Node { value: 1, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) });
let child = Rc::new(Node { value: 2, parent: RefCell::new(Rc::downgrade(&parent)), children: RefCell::new(vec![]) });
parent.children.borrow_mut().push(Rc::clone(&child));
assert_eq!(child.parent.borrow().upgrade().unwrap().value, 1);
assert_eq!(Rc::strong_count(&parent), 1); // child's parent link is weak
```

Cycle with only strong links leaks: `a.next = b`, `b.next = a` keeps counts at 2 forever. Keep at least one edge weak. Detect leaks in tests with `Rc::strong_count` or `Weak::upgrade().is_none()`.

### Thread-Safe Sharing

`Arc<T>` alone provides shared immutable access. For mutation use `Arc<Mutex<T>>` or `Arc<RwLock<T>>`; for lock-free sharing use atomics or `arc-swap`. `Arc<RefCell<T>>` is not `Send`/`Sync` and will not compile across threads — the compiler catches the mistake.

### `Cow<'a, B>` — Clone on Write

`Cow<'a, str>` is `Borrowed(&'a str)` or `Owned(String)`. Use it when a function usually returns input unchanged but sometimes must allocate:

```rust
use std::borrow::Cow;

fn normalize(input: &str) -> Cow<'_, str> {
    if input.bytes().all(|b| !b.is_ascii_uppercase()) {
        Cow::Borrowed(input)
    } else {
        Cow::Owned(input.to_lowercase())
    }
}
```

No allocation on the common path, owned `String` when normalization is needed. `Cow` requires `ToOwned` (`str` -> `String`, `[T]` -> `Vec<T>`).

---

## 3. Interior Mutability

Interior mutability lets you mutate through a shared reference `&T`. It is opt-in and runtime- or hardware-checked.

| Type | Thread-safe? | Borrow checking | Best for |
| :--- | :--- | :--- | :--- |
| `Cell<T>` | No | Copy in/out, no references to interior | Small `Copy` values, counters, flags |
| `RefCell<T>` | No | Runtime borrow flags, panics on conflict | Graphs, caches, testing, single-threaded shared state |
| `Mutex<T>` | Yes | Blocking lock, guard RAII | Shared mutable state across threads |
| `RwLock<T>` | Yes | Many readers or one writer | Read-heavy shared state |
| `Atomic*` | Yes | Lock-free operations with orderings | Counters, flags, lock-free structures |
| `OnceLock<T>` / `OnceCell<T>` | `OnceLock` yes | Initialize once | Global/lazy configuration, `OnceLock` in statics |
| `UnsafeCell<T>` | Depends | None (unsafe primitive) | Building your own abstractions |

### `Cell<T>`

Works for `T: Copy` via `get`/`set`, and for any `T` via `replace`, `take`, `swap`. Never hands out a reference into the cell, so no borrow flag is needed.

```rust
use std::cell::Cell;
let hits = Cell::new(0);
hits.set(hits.get() + 1);
assert_eq!(hits.get(), 1);
```

### `RefCell<T>`

`borrow()` returns `Ref<T>` and `borrow_mut()` returns `RefMut<T>`. Multiple shared borrows are allowed; a mutable borrow excludes all others. Violations panic (use `try_borrow`/`try_borrow_mut` to recover). The borrow flags are dropped when guards drop, so avoid holding a `RefMut` across a function call that also borrows.

```rust
use std::cell::RefCell;
use std::rc::Rc;

let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
let clone = Rc::clone(&shared);
clone.borrow_mut().push(4);
assert_eq!(shared.borrow().len(), 4);
// let a = shared.borrow(); let b = shared.borrow_mut(); // panics: already borrowed
```

A common runtime panic is calling a method that borrows while you hold a `borrow_mut()`. Minimize guard lifetimes: do `let value = cell.borrow().clone();` or scope the borrow in a block.

### `OnceLock` and Lazy Statics

`std::sync::OnceLock<T>` initializes once with `get_or_init(|| ...)`, thread-safe and lock-free on the fast path. `OnceCell` is the single-threaded variant. Use for parsed configuration, regex/automaton tables, and global registries.

```rust
use std::sync::OnceLock;
static TABLE: OnceLock<Vec<u32>> = OnceLock::new();
let table = TABLE.get_or_init(|| (0..1024).map(|x| x * x).collect());
assert_eq!(table[10], 100);
```

### `Pin` and Self-Referential Types

`Pin<P>` prevents moving the pointee before it is dropped. Async futures may hold references to their own locals (self-referential state machines), and `Pin<Box<dyn Future>>` is how executors guarantee addresses stay stable. You rarely need to implement `Pin` logic manually: use `Box::pin`, `std::pin::pin!`, and `Pin::new` for `Unpin` types. `PhantomPinned` opts a type out of `Unpin`.

```rust
use std::pin::Pin;
let mut fut = Box::pin(async { 1 + 1 });
// Polling requires a Context; the point is the future's address is fixed once pinned.
let _: Pin<Box<dyn std::future::Future<Output = i32>>> = fut;
```

Never move out of a `Pin<&mut T>` unless `T: Unpin`; `Pin::set` requires `Unpin`. Projection of pinned struct fields is done with unsafe `map_unchecked_mut` and is the foundation of async generators.

---

## 4. Choosing the Right Ownership Model

| Situation | Default choice | Notes |
| :--- | :--- | :--- |
| Single owner | `T`, `Vec<T>`, `Box<T>` | Prefer values and slices; pass `&[T]` |
| Tree/graph with cycles | Arena `Vec<Node>` + indices | Best cache locality and no refcount overhead |
| Shared immutable data, one thread | `Rc<T>` | `Rc<str>`, `Rc<[T]>` to share slices |
| Shared immutable data, threads | `Arc<T>` | Wrap inner data, not the outer API |
| Shared mutable, one thread | `Rc<RefCell<T>>` | Beware borrow panics and cycles |
| Shared mutable, threads | `Arc<Mutex<T>>` / `Arc<RwLock<T>>` | Keep critical sections short; never hold across `.await` |
| Lazy global | `OnceLock<T>` / `LazyLock<T>` | `LazyLock` derefs directly |
| Usually-borrowed string/slice | `Cow<'a, str>` / `Cow<'a, [T]>` | Zero allocation on the common path |
| Self-referential / async | `Pin<Box<T>>` / `pin!` | Let executors and macros handle pinning |

### Arena Pattern

For trees, ASTs, and graphs owned together, store nodes in a `Vec` and refer to them by index (or typed index newtype):

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NodeId(u32);

struct Arena<T> { nodes: Vec<T> }
impl<T> Arena<T> {
    fn alloc(&mut self, value: T) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(value);
        id
    }
    fn get(&self, id: NodeId) -> &T { &self.nodes[id.0 as usize] }
    fn get_mut(&mut self, id: NodeId) -> &mut T { &mut self.nodes[id.0 as usize] }
}

enum Expr { Lit(i64), Add(NodeId, NodeId) }
```

Arenas avoid per-node allocation, make ownership trivial, and let the whole graph drop at once. Removed nodes can be freed with a free list or generational indices.

---

## 5. Common Compiler Messages Translated

- **"borrowed value does not live long enough"** — a reference outlives its owner; either extend the owner's scope, take ownership, or return an owned value.
- **"cannot borrow `x` as mutable because it is also borrowed as immutable"** — finish using the shared borrow before mutating; clone what you need, or restructure with `split_at_mut` / index-based access.
- **"cannot move out of `x` because it is borrowed"** or **"value moved here"** — passing ownership while a borrow is live; reorder, clone, or pass a reference.
- **"`Rc<T>` cannot be sent between threads safely"** — use `Arc`, and ensure inner mutability is a thread-safe primitive.
- **"lifetime may not live long enough"** on a `Box<dyn Trait>` — add `+ '_` or `+ 'static` to state the intended borrow relationship.

## Exercises

1. Write a zero-copy CSV row iterator `struct RowIter<'a>` over `&'a str` yielding `Vec<&'a str>` or `&'a [&'a str]`, with a lifetime-correct API.
2. Build a doubly linked list with `Rc<RefCell<Node>>` and `Weak` next/prev links; verify nodes drop with a `Drop` counter when the head is dropped.
3. Implement a generic arena with typed indices and a tree traversal that finds the maximum path sum.
4. Write a `Cow<'a, str>` function that collapses repeated whitespace and returns `Borrowed` when the input is already clean.
5. Implement a thread-safe memo cache `Arc<Mutex<HashMap<u64, u64>>>` with a function that avoids holding the lock while computing.
6. Use `OnceLock` to cache primes up to 10,000 and write a test that the initialization runs only once (use an `AtomicUsize` counter).
7. Create a small self-referential struct with `Pin<Box<_>>` and explain why it is not `Unpin`; or write an async future block and inspect its type constraints.
