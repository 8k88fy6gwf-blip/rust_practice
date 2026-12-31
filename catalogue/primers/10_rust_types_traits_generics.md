# Types, Traits & Generics: Designing with the Compiler

Rust's type system is a design tool, not just a checker. Enums make invalid states hard to represent, traits describe capabilities, generics let one implementation serve many concrete types without runtime cost, and iterators/closures turn control flow into composable values. This primer builds those tools from first principles and shows how to use the compiler as a collaborator.

---

## 1. Structs, Enums, and Algebraic Data Types

A `struct` is a **product type**: a value is the tuple of its fields. An `enum` is a **sum type**: a value is exactly one of its variants, and each variant may carry its own data. Together they are algebraic data types (ADTs).

```rust
#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
    Triangle([f64; 3]),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rect { width, height } => width * height,
            Shape::Triangle(sides) => {
                let [a, b, c] = *sides;
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).max(0.0).sqrt()
            }
        }
    }
}
```

The compiler checks exhaustiveness: add a variant and every `match` that lacks a wildcard fails to compile, pointing at exactly the places that need updating. Prefer enums over `bool` flags or "type code + optional fields" structs:

```rust
// Bad: invalid combinations are representable.
struct Request { method: String, body: Option<Vec<u8>>, query: Option<String>, auth: bool }

// Better: each variant carries exactly the data it needs.
enum Request {
    Get { path: String, query: Vec<(String, String)> },
    Post { path: String, body: Vec<u8>, token: String },
    Delete { path: String, token: String },
}
```

**Newtypes** wrap an existing type to add meaning and prevent mixing units:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Meters(u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Milliseconds(u64);

fn travel_time(distance: Meters, speed_mps: u64) -> Milliseconds {
    Milliseconds(distance.0 * 1000 / speed_mps.max(1))
}
```

Because `Meters` and `Milliseconds` are distinct types, passing the wrong one is a compile error rather than a silent unit bug. Add constructors and accessors when invariants matter (for example, a `NonZero` or validated email type whose field is private).

**Typestate** encodes protocol state in the type parameter so invalid transitions do not compile:

```rust
struct Connection<State> { stream: u32, _state: std::marker::PhantomData<State> }
struct Disconnected;
struct Connected;

impl Connection<Disconnected> {
    fn connect(self) -> Connection<Connected> { Connection { stream: 1, _state: std::marker::PhantomData } }
}
impl Connection<Connected> {
    fn send(&self, _bytes: &[u8]) {}
}
// `Connection<Disconnected>` has no `send` method.
```

---

## 2. Pattern Matching and Control Flow

`match` is an expression, so it can produce values, and patterns can destructure nested data, bind with `@`, ignore with `_`, and constrain with guards.

```rust
fn classify(input: &str) -> &'static str {
    match input.trim() {
        "" => "empty",
        s if s.len() > 100 => "long",
        "yes" | "y" | "true" => "truthy",
        _ => "other",
    }
}

let point = (3, -4);
match point {
    (0, 0) => println!("origin"),
    (x, 0) | (0, x) => println!("on axis at {x}"),
    (x, y) if x == y => println!("diagonal {x},{y}"),
    (x, y) => println!("general {x},{y}"),
}
```

Useful forms:

- `if let Some(x) = opt { ... }` and `let Some(x) = opt else { return; };` for one-variant checks.
- `while let Some(item) = iter.next() { ... }` for draining an iterator.
- Slice patterns: `match slice { [] => ..., [first, .., last] => ..., [a, b, rest @ ..] => ... }`.
- Binding modes: matching on `&Option<T>` gives `&T` automatically via match ergonomics; use `ref`/`ref mut` rarely, and prefer `match &value` when you need borrows.

Exhaustiveness is a feature. Avoid `_ => unreachable!()` unless the invariant is genuinely enforced elsewhere; when a new variant appears, you want the compiler to tell you about it.

---

## 3. Traits: Shared Behavior and Coherence

A trait is a set of methods a type can implement. It can provide default method bodies, associated types, associated constants, and supertrait requirements.

```rust
trait Summary {
    fn summarize(&self) -> String;
}

trait Summarize {
    fn headline(&self) -> &str;
    fn summarize(&self) -> String {
        format!("{}…", self.headline())
    }
}

impl Summarize for Shape {
    fn headline(&self) -> &str {
        match self {
            Shape::Circle { .. } => "circle",
            Shape::Rect { .. } => "rect",
            Shape::Triangle(_) => "triangle",
        }
    }
}
```

Rules worth internalizing:

- **Orphan rule (coherence):** you may implement a trait for a type only if the trait or the type is local to your crate. This prevents overlapping impls across crates and keeps inference honest. Newtype wrappers are the standard escape hatch.
- **Blanket impls** (`impl<T: Display> MyTrait for T`) are powerful but can conflict with later specific impls; use them for generic behavior like `Debug` forwarding, not for ad-hoc cases.
- **Supertraits:** `trait Foo: Bar` means any `Foo` is also `Bar`; users can call `Bar` methods on a `Foo` bound.
- **Default methods** can call required methods; they are resolved statically and may be overridden.

### Associated Types vs Generic Parameters

Use an associated type when each implementation has exactly one natural output type (e.g. `Iterator::Item`, `Add::Output`). Use a generic parameter when a type can implement the trait for many different parameters (e.g. `From<T>`, `AsRef<T>`).

```rust
trait Parser {
    type Output;
    type Error;
    fn parse(&self, input: &str) -> Result<Self::Output, Self::Error>;
}

// A type may implement From<u32>, From<u64>, ... simultaneously.
impl From<u32> for Meters { fn from(v: u32) -> Self { Meters(v as u64) } }
```

### Marker Traits and Auto Traits

`Copy`, `Clone`, `Send`, `Sync`, `Unpin`, `Sized` describe properties, not methods. `Send`/`Sync` are auto traits: the compiler derives them structurally from fields, and unsafe code may opt out with negative impls only on nightly. `PhantomData<T>` tells the compiler a struct acts *as if* it owns or borrows `T`, affecting variance, drop-check, and auto traits.

---

## 4. Generics, Monomorphization, and Trait Objects

Generic functions are compiled per concrete type (**monomorphization**): zero runtime dispatch cost, but code size grows with each instantiation.

```rust
fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut best = iter.next()?;
    for item in iter {
        if item > best { best = item; }
    }
    Some(best)
}
```

Where clauses keep complex bounds readable:

```rust
fn merge_sorted<K, V>(a: Vec<(K, V)>, b: Vec<(K, V)>) -> Vec<(K, V)>
where
    K: Ord,
    V: Clone,
{
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (a.into_iter().peekable(), b.into_iter().peekable());
    loop {
        match (i.peek(), j.peek()) {
            (Some((ka, _)), Some((kb, _))) if ka <= kb => out.push(i.next().unwrap()),
            (Some(_), Some(_)) => out.push(j.next().unwrap()),
            (Some(_), None) => out.push(i.next().unwrap()),
            (None, Some(_)) => out.push(j.next().unwrap()),
            (None, None) => break,
        }
    }
    out
}
```

### Static vs Dynamic Dispatch

| Aspect | Generic `fn f<T: Trait>(x: T)` / `impl Trait` | Trait object `&dyn Trait` / `Box<dyn Trait>` |
| :--- | :--- | :--- |
| Dispatch | Static, inlined | Vtable lookup at runtime |
| Code size | One copy per type | One copy total |
| Heterogeneous collections | No (each `Vec<T>` is one type) | Yes (`Vec<Box<dyn Trait>>`) |
| Object safety required | No | Yes (no generic methods, no `Self: Sized` returns) |
| Best for | Hot paths, small known set of types | Plugins, handlers, heterogeneous lists |

`impl Trait` in argument position is generic sugar; in return position it hides a concrete type (useful for iterators/closures). Note that `impl Trait` return types are opaque: callers cannot name the type, and different branches must return the same concrete type.

```rust
fn evens(n: usize) -> impl Iterator<Item = usize> {
    (0..n).filter(|x| x % 2 == 0)
}

fn handlers() -> Vec<Box<dyn Fn(&str) -> String>> {
    vec![
        Box::new(|s| s.to_uppercase()),
        Box::new(|s| format!("[{s}]")),
    ]
}
```

### Common Trait Bounds

`AsRef<T>`, `Borrow<T>`, `Into<T>`, `From<T>`, `TryFrom<T>`, `Deref`, `Index`, `PartialEq`/`Eq`, `PartialOrd`/`Ord`, `Hash`, `Default`, `Display`/`Debug`, `Read`/`Write`, `FromIterator`, `Extend`. Prefer `AsRef<str>` / `AsRef<Path>` in APIs to accept `&str`, `String`, `&Path`, `PathBuf` without allocation. Implement `From` rather than `Into` directly; the blanket impl gives you `Into` for free.

---

## 5. Closures and Iterator Adapters

Closures capture by reference, mutable reference, or move, chosen minimally by the compiler. `move` forces capture by value, needed when sending closures to threads or storing them beyond the stack frame. Closure traits:

- `Fn` — callable multiple times with shared access.
- `FnMut` — callable multiple times, may mutate captured state.
- `FnOnce` — callable once, may consume captures.

Every `Fn` is `FnMut`, and every `FnMut` is `FnOnce`. Generic APIs accept the least restrictive bound they need (`impl FnMut` if mutation allowed, `impl FnOnce` if called once).

```rust
fn apply_n(mut f: impl FnMut(usize) -> usize, n: usize, start: usize) -> usize {
    let mut x = start;
    for _ in 0..n { x = f(x); }
    x
}
```

Iterators are lazy and compose without intermediate allocations. Common adapters (`map`, `filter`, `filter_map`, `flat_map`, `take_while`, `skip`, `zip`, `chain`, `scan`, `enumerate`, `inspect`, `peekable`) run in one pass once a consumer (`collect`, `sum`, `fold`, `for_each`, `try_fold`, `count`, `any`, `all`, `find`, `position`, `min_by_key`, `max_by_key`) pulls items.

```rust
let numbers = vec![3, 1, 4, 1, 5, 9, 2, 6];
let top_even: Vec<i64> = numbers.iter().copied()
    .filter(|n| n % 2 == 0)
    .map(|n| n * n)
    .take(3)
    .collect();
assert_eq!(top_even, vec![16, 4, 36]);
```

### Writing Your Own Iterator

Implement `Iterator` by tracking state in a struct. The `next` method must return `None` forever once exhausted (fused); implement `FusedIterator` when that holds and `size_hint` when the remaining count is cheap.

```rust
struct Fibonacci { a: u64, b: u64 }

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let next = self.a.checked_add(self.b)?;
        self.a = self.b;
        self.b = next;
        Some(self.a)
    }
}

let first: Vec<u64> = Fibonacci { a: 0, b: 1 }.take(8).collect();
assert_eq!(first, vec![1, 1, 2, 3, 5, 8, 13, 21]);
```

Custom iterators let you express lazy pipelines over trees, parsers, hash tables, and numeric ranges without materializing intermediate vectors. Use `impl Iterator<Item = T> + '_` return types for ergonomic APIs.

---

## 6. Smart Design Patterns

- **Builder pattern** with `self -> Self` chaining and a final `build() -> Result<T, Error>` that validates invariants.
- **Sealed traits** (private supertrait in a private module) to prevent downstream implementations while still exposing the trait.
- **Extension traits** in your own crate to add methods to foreign types (e.g. `IteratorExt`).
- **Trait aliases** via a trait with a blanket impl when bounds get unwieldy.
- **`Deref` coercion** only for smart pointers and newtypes that genuinely behave like their target; do not use it for inheritance-like sharing.

```rust
#[derive(Default)]
struct ServerBuilder { port: Option<u16>, workers: usize, tls: bool }

impl ServerBuilder {
    fn port(mut self, port: u16) -> Self { self.port = Some(port); self }
    fn workers(mut self, n: usize) -> Self { self.workers = n; self }
    fn tls(mut self, on: bool) -> Self { self.tls = on; self }
    fn build(self) -> Result<Server, &'static str> {
        let port = self.port.ok_or("port is required")?;
        if port == 0 { return Err("port must be non-zero"); }
        Ok(Server { port, workers: self.workers.max(1), tls: self.tls })
    }
}
struct Server { port: u16, workers: usize, tls: bool }
```

---

## 7. Error Messages and API Ergonomics

The compiler is a user of your API. Make bounds visible, avoid `Box<dyn Error>` in public library signatures, and prefer concrete error enums with `Display` + `std::error::Error`. Implement `Debug` on all public types. Use `#[must_use]` on constructors and pure functions whose result matters. Keep generic parameters minimal; too many bounds make inference fail and docs unreadable.

When a type error is confusing, annotate the variable type and ask the compiler for the full type. Rust's "expected/found" diagnostics are usually pointing at the first place where two constraints disagree.

---

## Exercises

1. Define an enum `Token` for a calculator (`Number(f64)`, `Plus`, `Minus`, `Star`, `Slash`, `LParen`, `RParen`) and write a tokenizer returning `Vec<Token>`.
2. Implement `Iterator` for a `ChunksExact`-like iterator over a slice, and test it with empty, partial, and exact cases.
3. Write a generic `fn zip_longest<A, B>(a: impl IntoIterator<Item = A>, b: impl IntoIterator<Item = B>) -> impl Iterator<Item = (Option<A>, Option<B>)>`.
4. Design a small plugin registry that stores `Box<dyn Fn(&str) -> Result<String, String>>` and supports registering and running named handlers.
5. Use newtypes to model `UserId(u64)` and `OrderId(u64)`; add `From<u64>` and a `Display` impl; write a function that only accepts `UserId`.
6. Write a sealed trait `Repository` with an associated `Error` type and two in-memory implementations.
7. Model a traffic light as a typestate where only valid transitions (`Red -> Green -> Yellow -> Red`) compile.
