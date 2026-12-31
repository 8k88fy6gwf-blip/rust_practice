# Rust from First Principles: Values, Ownership & Borrowing

Rust manages memory automatically without a garbage collector at runtime. The
compiler enforces a small set of rules about who owns each value, who may read
it, and who may mutate it. Once those rules become intuition, most borrow-checker
errors stop looking arbitrary and start looking like arithmetic that does not add up.

This primer builds the model from the machine upward: storage and values,
bindings and mutability, ownership and moves, references and borrows, and finally
slices, strings, and composite data. Explicit lifetime annotations stay brief here;
the lifetimes primer covers that notation in depth.

## Stack, Heap, and the Shape of a Value

A value is interpreted bytes. Its type fixes how many bytes it occupies (possibly
zero), its alignment, and which bit patterns are valid. Two storage regions matter
most. The **stack** holds call frames: locals and temporaries sit at fixed offsets,
entering and leaving a function adjusts one pointer, and a frame's storage is
reclaimed on return. The **heap** is an allocator-managed pool; asking for memory
returns a block of chosen size that can outlive the requesting call. Ownership
types such as `Box<T>`, `Vec<T>`, and `String` hold a pointer to heap data and are
responsible for releasing it.

On a 64-bit target, a `Vec<i32>` local is conceptually three machine words —
pointer, length, capacity (24 bytes) — while its elements live in a separate heap
buffer. A slice reference `&[i32]` is a *fat pointer*: an address and a length.
A shared reference `&i32` is conceptually one address.

```text
 stack frame of main()                     heap
 ┌───────────────────────────┐
 │ nums: Vec<i32>            │
 │   ptr ────────────────────┼──────────> [10, 20, 30]  (buffer, capacity 3)
 │   len = 3                 │
 │   cap = 3                 │
 └───────────────────────────┘
 let view: &[i32] = &nums;   // (address of first element, length 3)
```

Separate two ideas. A **value** is data of a type, such as `5i32` or a `String`.
A **place** is a location that can store a value: a local variable, struct field,
slice element, or dereference target. Expressions produce values, while
assignment, borrowing, and moving act on places. Compiler diagnostics become
clearer when you ask: *which place is being moved, borrowed, or mutated here?*

Some types are `Copy`: duplicating them is a bitwise copy that leaves the source
usable. Integers, floats, `bool`, `char`, `&T`, and arrays or tuples of `Copy`
types qualify. `String`, `Vec<T>`, and `Box<T>` do not, because copying their
header bits would create two owners of one allocation.

```rust
use std::mem::size_of;

fn main() {
    let nums: Vec<i32> = vec![10, 20, 30];
    let view: &[i32] = &nums;
    println!("{} {}", size_of::<Vec<i32>>(), size_of::<&[i32]>());
    println!("{}", view.len());
}
```

## Bindings, Places, and Mutability

`let x = 5;` introduces a binding whose place holds an `i32`. Bindings are
immutable by default; adding `mut` permits mutation of that place and mutable
borrows of it. Mutability belongs to the place, not to the type. A struct field
can be mutated only through a mutable place for the whole struct or a `&mut`
reference. Shadowing (`let x = x + 1;`) creates a new binding, works without
`mut`, and may change the type; mutation (`x += 1;`) writes the existing place
and requires `mut` and a compatible type.

```rust
fn main() {
    let mut total = 0;
    total += 1;

    let label = String::from("score");
    let moved = label;          // ownership moves; `label` becomes unusable
    // println!("{label}");     // error[E0382]: borrow of moved value: `label`

    let copied = total;         // i32 is Copy: `total` remains valid
    println!("{moved} = {copied}");

    let input = "  42 ";
    let input: u32 = input.trim().parse().unwrap_or(0); // shadowing changes type
    println!("{input}");
}
```

Assignment `let b = a;` never leaves two owners of heap data. If the type is
`Copy`, the bits are duplicated and both names stay usable. Otherwise the value
is *moved*: the destination becomes the owner and the source binding is treated
as uninitialized. The compiler tracks this state and rejects any later read,
write, move, or borrow of the moved-from place.

## Ownership, Moves, and Drop

Three rules define ownership:

1. Every value has exactly one owner at a time.
2. Ownership transfers by moving, never by silent duplication.
3. When the owner goes out of scope, the value is dropped.

All three are checked at compile time. A move is cheap: for `String` or `Vec`,
only the fixed-size header transfers; the heap buffer stays put. Passing a value
to a function, returning it, storing it in a struct, or pushing it into a
collection moves ownership unless the type is `Copy`.

`Clone` is the explicit alternative: `.clone()` runs code that produces an
independent value, often allocating and deep-copying. `Copy` is an implicit,
cheap bitwise duplicate; `Clone` is an explicit method with arbitrary cost. A
type implementing `Drop` cannot be `Copy`, because duplication would run the
destructor twice.

| Operation | `Copy` type (`i32`, `&T`) | Non-`Copy` type (`String`, `Vec<T>`, `Box<T>`) |
| :--- | :--- | :--- |
| `let b = a;` | copies bits; `a` still usable | moves; `a` becomes unusable |
| `a.clone()` | permitted, cheap copy | permitted, cost set by `Clone` |
| `Drop` implementation | forbidden | allowed |
| `&mut T` | neither `Copy` nor `Clone` | moves, so exclusivity is never duplicated |

Scopes anchor cleanup. When a function returns or a block ends, its local owners
are dropped automatically, in reverse order of declaration. The `Drop` trait lets
a type run cleanup — freeing memory, closing files, releasing locks — in
`drop(&mut self)`. Calling `std::mem::drop(value)` moves a value and drops it
immediately, ending its life early.

```rust
struct Buffer { data: Vec<u8> }

impl Drop for Buffer {
    fn drop(&mut self) {
        println!("releasing {} bytes", self.data.len());
    }
}

fn consume(buf: Buffer) -> usize { buf.data.len() } // `buf` dropped here

fn main() {
    let buf = Buffer { data: vec![1, 2, 3] };
    let n = consume(buf);            // moved into `consume`
    println!("consumed {n} bytes");  // "releasing 3 bytes" prints first
}
```

This is deterministic destruction like C++ RAII, with two differences: values do
not copy implicitly, and use-after-move is a compile error rather than a
convention. C requires manual `free` and permits use-after-free and double-free;
Rust forbids both statically. Python keeps objects alive via GC while references
exist and lets any reference mutate shared state; Rust ties lifetime and access
rights together at compile time.

## Borrowing: Shared and Mutable References

Borrowing uses a value without taking ownership. `&T` grants shared read access;
`&mut T` grants exclusive read and write access. A reference is itself a value,
but it never owns its referent: that value must stay alive and unmoved while the
reference is used. The central rule is **aliasing XOR mutability**. For a given
value, at any instant you may have:

- any number of shared references `&T`, or
- exactly one mutable reference `&mut T`,

never both overlapping, and never two mutable references at once. While shared
references exist, the value cannot be mutated or moved; while a mutable reference
exists, no other reference may access the value. This single rule eliminates data
races and iterator invalidation at compile time. Interior mutability types such as
`Cell` and `RefCell` move these checks to runtime.

```rust
fn total(xs: &[i32]) -> i64 {
    xs.iter().map(|&x| x as i64).sum()
}

fn push_twice(xs: &mut Vec<i32>) {
    xs.push(1);
    xs.push(2);
}

fn main() {
    let mut xs = vec![5, 10];
    println!("{}", total(&xs));   // shared borrow ends after the call
    push_twice(&mut xs);          // exclusive borrow
    println!("{xs:?}");
}
```

Choose parameter types from what the function must do: `&T` to inspect, `&mut T`
to mutate in place, owned `T` to store, consume, or return. Taking ownership tells
the caller the value is gone; borrowing keeps it reusable. A function may return
a reference only when the result points into data that outlives the call, usually
an input borrow. With one input reference the compiler ties output to input
automatically; with several inputs, annotate the relation, as in
`fn longer<'a>(a: &'a str, b: &'a str) -> &'a str`. The `'a` is not a runtime
duration but a promise that the returned reference is valid for the overlap of
the inputs. The lifetimes primer explains the full system.

## Reborrowing and the Borrow Checker

A mutable reference is exclusive, so it is not `Copy`. Yet functions taking
`&mut T` are convenient inside loops: if passing `r` moved it, you could call the
function only once. Rust inserts an implicit *reborrow* — `&mut *r` — when a
`&mut T` is passed where `&mut T` is expected. The explicit form uses the same
syntax and ends when the new reference's last use ends.

The borrow checker enforces three obligations for every reference: the referent
outlives the borrow, moves do not happen while borrowed, and aliasing XOR
mutability holds. It models each borrow as a *loan* of a place and computes where
that loan is **live**. Under non-lexical lifetimes (NLL), a loan is live from
creation through its last use, not necessarily until the closing brace. This is
why `first`'s shared borrow ends after its `println!` below, allowing `push`. NLL
is an analysis, not a runtime feature: borrows leave no trace in compiled code.

```rust
fn inc(x: &mut i32) { *x += 1; }

fn main() {
    let mut n = 0;
    let r = &mut n;
    inc(r);                 // implicit reborrow: `&mut *r`
    inc(r);                 // `r` was not moved
    let r2 = &mut *r;       // explicit reborrow
    *r2 += 10;
    assert_eq!(n, 12);

    let mut data = vec![1, 2, 3];
    let first = &data[0];
    println!("{first}");    // last use of `first`: shared loan ends
    data.push(4);           // allowed under NLL

    let mut xs = [1, 2, 3, 4];
    let (left, right) = xs.split_at_mut(2); // proven-disjoint mutable halves
    left[0] = 10;
    right[0] = 30;
    assert_eq!(xs, [10, 2, 30, 4]);
}
```

When an error occurs, the compiler reports the conflicting places and the spans
where the loans begin and end. Read the message as a timeline problem, not a
syntax problem:

| Error | What the compiler is enforcing | Typical repair |
| :--- | :--- | :--- |
| `E0382` borrow of moved value | A non-`Copy` value was moved, then used | Borrow instead of moving; return ownership; clone deliberately |
| `E0502` mutable borrow while immutable borrow live | A shared loan is used after the mutation request | Move the last shared use before the mutation, or use indices |
| `E0499` two mutable borrows at once | Exclusive access would be duplicated | Scope the first borrow; reborrow; use `split_at_mut` for disjoint parts |
| `E0505` move while borrowed | The owner would be destroyed while a reference exists | End the borrow first, or clone the referenced data |
| `E0515` / `E0597` reference outlives referent | A reference would dangle | Return owned data or borrow from an input |
| `E0106` missing lifetime specifier | Output reference could come from several inputs | Tie the output to inputs with a lifetime annotation |

For example, `push` may reallocate a vector's buffer, which would invalidate a
reference to an element; E0502 forbids the mutation while that reference is still
live. Two mutable borrows of disjoint halves are usually rejected because the
compiler reasons about whole places, so `split_at_mut` provides the disjointness
proof once in the standard library. Explicit `let (a, b) = (&mut xs[..2], &mut
xs[2..]);` is rejected for the same reason.

## Slices, Strings, and Composite Values

A slice `[T]` is a contiguous sequence whose length is known only at runtime, so
it is unsized and accessed behind a reference or box. `&[T]` and `&mut [T]` are
fat pointers holding address and length. Slicing an array or `Vec` with
`&xs[1..4]` borrows a view without copying elements; out-of-range indexing panics,
while `.get(i)` returns an `Option`. `iter()` yields `&T`, `iter_mut()` yields
`&mut T`, and `into_iter()` consumes the collection and yields owned `T`.

Text mirrors this split. `String` owns a growable UTF-8 buffer; `&str` borrows
UTF-8 text and is the type of string literals, which live for the whole program.
Read-only functions should accept `&str`: a `String`, a literal, and a slice all
coerce to it via deref coercion, without allocating or transferring ownership.
Return `String` when producing new owned text. Indexing `s[0]` on a `String` is
not allowed, because bytes are not characters and UTF-8 code points vary in
length; use `chars()`, `bytes()`, or slice at a known character boundary.

Arrays `[T; N]` store elements inline with length in the type; `Vec<T>` stores a
pointer, length, and capacity on the stack with elements on the heap, reallocating
to grow. Both borrow as slices: `&arr` coerces to `&[T]`, and `Vec<T>` derefs to
`[T]`. Composite types own their contents: a struct owns each field, and an enum
owns the fields of its active variant. Moving a whole struct moves all fields;
behind a shared reference you cannot move one field out. Recursive data needs
indirection to have finite size, so `enum List<T> { Cons(T, Box<List<T>>), Nil }`
stores the rest of the list behind a pointer.

```rust
enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
}

struct Scene {
    shapes: Vec<Shape>,
    title: String,
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
    }
}

fn main() {
    let owned = String::from("rust ownership model");
    let slice: &str = &owned[5..14];   // borrows "ownership", no copy
    let scene = Scene {
        shapes: vec![
            Shape::Circle { radius: 1.0 },
            Shape::Rect { width: 2.0, height: 3.0 },
        ],
        title: String::from("demo"),
    };
    let total: f64 = scene.shapes.iter().map(area).sum();
    println!("{} {slice}: {total:.2}", scene.title);
}
```

## Why Ownership Works: Safety and Performance

Ownership delivers memory safety without a runtime tracing collector. Every
resource has a static release point: the end of its owner's scope. There is no GC
pause, no reference-count bookkeeping unless you opt into `Rc<T>` or `Arc<T>`,
and no hidden allocation for passing data to a function. The compiler proves
references never dangle, frees happen once, moves leave no valid alias behind,
and shared data is not mutated while observed.

| Concern | C | Python | Rust |
| :--- | :--- | :--- | :--- |
| Deallocation | Manual `free` | GC / reference counting | Deterministic at scope end |
| Use-after-free | Possible | Prevented by GC | Compile-time error |
| Aliasing mutation | Unrestricted | Unrestricted | `&T` XOR `&mut T` |
| Cleanup hook | Manual | `__del__`, context managers | `Drop`, run automatically |
| Cost | Manual, error-prone | Runtime object and GC overhead | Static checks, zero-cost borrows |

The model has boundaries. Shared mutable graphs and cycles fit poorly with single
ownership: `Rc<RefCell<T>>` trades compile-time checks for runtime checks and can
leak cycles. Some valid designs — doubly linked lists, self-referential structs —
need arena indices or carefully encapsulated `unsafe`. The borrow checker is also
conservative, occasionally forcing you to shorten a borrow or restructure code.
The common path gets safety and performance for free; the exceptional path is
explicit and reviewable.

## Check yourself

1. **Why is moving a `Vec<T>` cheap while cloning it can be expensive?**
   - A move transfers only the fixed-size header (pointer, length, capacity); the heap buffer is untouched. Cloning allocates a new buffer and clones every element.
2. **What is the difference between `Copy` and `Clone`?**
   - `Copy` is implicit bitwise duplication for types without a destructor whose copied bits form independent values. `Clone` is an explicit `.clone()` call that can perform arbitrary work such as allocation.
3. **What does aliasing XOR mutability allow at one instant?**
   - Any number of shared `&T` references, or exactly one mutable `&mut T` reference, never overlapping; no mutation or move while shared borrows are live.
4. **When does a borrow end under NLL?**
   - After its last use, not necessarily at the end of the enclosing block. Storing a reference and using it later extends its live range.
5. **Why does `let first = &v[0]; v.push(4); println!("{first}");` fail?**
   - The shared borrow is still live at `push`. `push` may reallocate the buffer, which would leave `first` dangling, so E0502 forbids the mutation.
6. **Why can you not return a `&String` created inside a function?**
   - The local `String` is dropped when the function returns, leaving a dangling reference (E0515/E0597). Return the owned `String` or borrow from an input.
7. **What is the difference between `String` and `&str`, and which belongs in a read-only parameter?**
   - `String` owns a growable UTF-8 buffer; `&str` borrows UTF-8 text. Read-only parameters should take `&str` so literals, slices, and `&String` all work without allocation.
8. **What does `Drop` guarantee, and how do you drop early?**
   - An owned value's `drop` runs automatically when its owner leaves scope, with locals dropped in reverse declaration order. `std::mem::drop(value)` moves the value and drops it immediately.

## Where to practice

- **Tier 0 — Rust Fluency Ramp:** `0.03 Word Frequency & Text Stats CLI` (owned `String` versus borrowed `&str`), `0.06 Markdown Link Extractor & Plaintext Stripper` (safe `&str` slicing without needless clones), and `0.15 Generic Stack, Queue & Ring Buffer Library` (ownership across push, pop, and iteration).
- **Tier 1 — Educational Foundations:** `01 Binary Format Inspector` (zero-copy `&[u8]` slicing), `03 Zero-Copy Tokenizer & Expression Parser` (explicit lifetimes, recursive enums with `Box`, borrowed tokens), and `13 Streaming CSV & JSON Data Transformer` (reusable buffers and zero-copy field views).
- **Next step:** study the lifetimes primer for annotations, variance, and `'static`, then combine ownership with traits and generics in the companion types primer.
