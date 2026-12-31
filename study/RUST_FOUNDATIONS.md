# Rust Foundations — Active Recall Q&A Bank

Ownership, types, traits, errors, lifetimes, smart pointers, and iterators. Use this deck after reading primers 08–12.

<details><summary>What are the three rules of ownership?</summary>
Each value has exactly one owner; when the owner goes out of scope the value is dropped; ownership can be transferred by moving or temporarily lent by borrowing. These rules are enforced at compile time and give Rust memory safety without a garbage collector.
</details>

<details><summary>When does Rust move a value, and when does it copy?</summary>
Rust moves by default for types that are not `Copy` (e.g., `String`, `Vec<T>`, `Box<T>`). Types implementing `Copy` (all primitives, `bool`, `char`, shared references, and tuples/arrays of `Copy` types) are copied bitwise on assignment, leaving the original usable. `Clone` is explicit and may be expensive; `Copy` implies `Clone`.
</details>

<details><summary>What is the difference between `&T` and `&mut T`, and what aliasing rule governs them?</summary>
`&T` is a shared reference allowing many readers but no mutation through it; `&mut T` is a unique mutable reference excluding all other live references to the same data. At any time you may have either any number of `&T` or exactly one `&mut T`. This is what lets Rust prevent data races at compile time.
</details>

<details><summary>What is a slice, and what is its in-memory representation?</summary>
A slice (`&[T]` or `&mut [T]`) is a dynamically sized view into a contiguous sequence: a fat pointer containing a pointer and a length. `&str` is the same for UTF-8 bytes, always valid UTF-8. Slices are unsized (`!Sized`) and are used behind references, boxes, or `Rc`, and indexing is bounds-checked at runtime.
</details>

<details><summary>Why does this fail to compile: `fn first() -> &str { let s = String::from("hi"); &s }`?</summary>
The returned reference would borrow a local `s` that is dropped when the function returns, so the reference would dangle. Lifetime analysis rejects it. Fix by returning `String`, returning a `&'static str` literal, or passing an input reference whose lifetime `'a` the output borrows.
</details>

<details><summary>What is elided lifetime inference and what are Rust's three lifetime elision rules?</summary>
Elision lets you omit lifetime annotations in common cases while the compiler inserts them. (1) Each elided input reference gets its own lifetime. (2) If there is exactly one input lifetime, it is assigned to all elided output lifetimes. (3) If there is a `&self` or `&mut self`, its lifetime is assigned to all elided output lifetimes. Rules are applied in order.
</details>

<details><summary>What does `'static` mean, and why do spawned threads require a `'static` bound?</summary>
`'static` means the reference is valid for the entire program (string literals, leaked allocations, statics), or for a type parameter it means the type contains no non-static borrows (owned types like `String` qualify). Spawned threads can outlive the parent stack frame, so they may not borrow locals; `thread::scope` relaxes this by guaranteeing threads join before scope exit.
</details>

<details><summary>What is the difference between `Box<T>`, `Rc<T>`, and `Arc<T>`?</summary>
`Box<T>` is unique ownership on the heap (cheap moves, enables recursive types and trait objects). `Rc<T>` is single-threaded reference-counted shared ownership with non-atomic counts. `Arc<T>` is thread-safe shared ownership using atomic counts, implemented only when `T` meets thread-safety bounds. Both `Rc`/`Arc` give shared immutable access; interior mutability is needed to mutate.
</details>

<details><summary>What problem does `Weak<T>` solve, and what does `upgrade()` return?</summary>
`Weak<T>` holds a non-owning reference that does not increment the strong count, so it does not keep the allocation alive. It breaks reference cycles that would otherwise leak (`Rc`<->`Rc`) and is used for parent pointers/observers/caches. `Weak::upgrade()` returns `Option<Rc<T>>`/`Option<Arc<T>>`: `Some` if strong count > 0, `None` if value was dropped.
</details>

<details><summary>What is `Cow<'a, str>` and when should you use it?</summary>
`Cow` (Clone on Write) is an enum of `Borrowed(&'a str)` or `Owned(String)`. Use it when a function usually returns its input unchanged but sometimes must allocate (e.g., normalization, trimming, escaping). Callers avoid allocation on the common path; if mutation is needed, `to_mut()` clones into an owned value.
</details>

<details><summary>What is interior mutability, and how do `Cell<T>` and `RefCell<T>` differ?</summary>
Interior mutability lets you mutate data through a shared `&T` using controlled runtime checks. `Cell<T>` moves `Copy` values in/out and never hands out references to the interior, so it has no borrow flags (also supports `replace`/`take` for any `T`). `RefCell<T>` gives out temporary `Ref<T>`/`RefMut<T>` guards and tracks borrows at runtime, panicking on conflicting borrows (or returning `Err` with `try_borrow*`).
</details>

<details><summary>Why is `Rc<RefCell<T>>` unsafe to send across threads?</summary>
Neither `Rc<T>` nor `RefCell<T>` is `Send` or `Sync`: `Rc` uses non-atomic refcounts and `RefCell` uses unsynchronized runtime borrow flags. The compiler rejects moving or sharing `Rc<RefCell<T>>` across threads. Use `Arc<Mutex<T>>` or `Arc<RwLock<T>>` for shared mutable multithreaded state.
</details>

<details><summary>What does `Deref` coercion do, and for which types should you implement `Deref`?</summary>
`Deref` coercion automatically converts `&U` to `&T` when `U: Deref<Target = T>` (and `DerefMut` for mutable), e.g. `&String` -> `&str`, `&Vec<T>` -> `&[T]`, `&Box<T>` -> `&T`. Implement `Deref` only for smart pointers and newtypes that transparently behave like their target; do not use it to emulate inheritance because it creates surprising method resolution and weakens encapsulation.
</details>

<details><summary>What is the orphan rule (coherence), and how does the newtype pattern work around it?</summary>
You may implement a trait for a type only if the trait or the type is defined in your crate (ignoring generic parameters covered by similar rules). This guarantees no overlapping impls across crates. To implement a foreign trait for a foreign type, wrap it in a local newtype `struct MyString(String)` and implement the trait on `MyString`, then expose conversions with `From`/`AsRef`.
</details>

<details><summary>When should you use a generic parameter versus an associated type on a trait?</summary>
Use an associated type when each implementing type has exactly one natural output type (e.g., `Iterator::Item`, `Add::Output`) — it keeps signatures simple and inference strong. Use a generic parameter when a type should be able to implement the trait for multiple type arguments (e.g., `From<u32>` and `From<u64>`, `AsRef<str>` and `AsRef<[u8]>`).
</details>

<details><summary>What is monomorphization, and how does it differ from dynamic dispatch?</summary>
Generic code is compiled into a separate specialized copy for each concrete type (monomorphization), enabling inlining and zero-cost abstraction at the cost of code size and compile time. `dyn Trait` uses a vtable and pointer indirection at runtime, allowing heterogeneous collections and smaller code at the cost of indirection and no inlining across the dynamic call. Generic bounds are resolved statically; `dyn Trait` requires object safety.
</details>

<details><summary>What are the differences between `Fn`, `FnMut`, and `FnOnce`?</summary>
They describe what a closure does to its captures: `Fn` borrows captures immutably and can be called repeatedly; `FnMut` mutably borrows captures and can be called repeatedly; `FnOnce` consumes captures and can be called once. Every `Fn` is `FnMut`, and every `FnMut` is `FnOnce`. APIs should require the weakest bound they need.
</details>

<details><summary>Why are iterator adapters lazy, and what is a zero-cost abstraction example?</summary>
Adapters like `map`, `filter`, and `zip` return lazy iterator structs that do no work until a consumer (`collect`, `sum`, `fold`, `for_each`, `find`) calls `next()`. The compiler inlines each `next()` so a chain compiles to roughly the same loop as hand-written code, while avoiding intermediate allocations. `Iterator` is thus a zero-cost abstraction.
</details>

<details><summary>What must a custom `Iterator::next` implementation guarantee once it returns `None`?</summary>
By convention (and for `FusedIterator`), after returning `None` the iterator should keep returning `None` on subsequent calls; callers and adapters may rely on not restarting. It should also avoid panics when exhausted and provide `size_hint` if the remaining length is cheap to compute.
</details>

<details><summary>In what cases should a function take `impl AsRef<str>` or `impl Into<String>` instead of `&str` or `String`?</summary>
`impl AsRef<str>` accepts `&str`, `String`, `&String`, `Cow<str>`, etc. without allocation and avoids forcing callers to slice. `impl Into<String>` accepts owned or borrowed strings but allocates for `&str`; use it when you need to store ownership. Avoid generic input parameters when they hurt type inference or documentation clarity.
</details>

<details><summary>What is the Newtype pattern and what three benefits does it provide?</summary>
A newtype is a tuple struct wrapping one inner type (e.g., `struct Meters(u64)`). Benefits: (1) type safety — prevents mixing units or IDs; (2) trait disease — lets you implement foreign traits on foreign types; (3) encapsulation/invariants — private fields let constructors validate and expose narrow operations instead of arbitrary inner methods.
</details>

<details><summary>How do you model invalid states out of existence with enums?</summary>
Instead of a struct with `Option` fields and type flags that can disagree at runtime, define one enum variant per valid state, each carrying only the data valid in that state. Pattern matching then forces every consumer to handle each state, and invalid combinations cannot be constructed. E.g., enum `Request { Get { path }, Post { path, body, token } }` instead of a struct with optional fields and a `method: String`.
</details>

<details><summary>What is the typestate pattern, and how does it achieve compile-time protocol checking?</summary>
Encode the state in a type parameter (often a zero-sized marker type via `PhantomData<State>`), and only implement transition methods for the valid source state, consuming `self` and returning the new state. Calling an invalid transition fails to compile. There is zero runtime cost, though error messages and API ergonomics need care.
</details>

<details><summary>What are the differences between `Option<T>` and `Result<T, E>`, and how does `?` work on each?</summary>
`Option<T>` models absence (`Some`/`None`); `Result<T, E>` models success or a typed error. `?` on `Option` returns `None` early from a function returning `Option`; `?` on `Result` unwraps `Ok` or returns `Err(e.into())` via `From`, so it only compiles in functions returning a compatible `Result`. You cannot use `?` on `Result` inside an `Option`-returning function without `ok()`/`transpose()`.
</details>

<details><summary>When should a library define a custom error enum instead of returning `Box<dyn Error>`?</summary>
Libraries should expose concrete error types (often an enum) implementing `Display`, `Debug`, and `std::error::Error`, ideally `#[non_exhaustive]`, so callers can match on variants and recover. `Box<dyn Error>` (or `anyhow`) is appropriate for binaries/applications and tests where callers only need to propagate and report with context.
</details>

<details><summary>What is RAII, and how does `Drop` make it work in Rust?</summary>
RAII (Resource Acquisition Is Initialization) ties resource lifetime to a value's scope: when the value is dropped — at block end, early `return`, `?`, or unwinding — its `Drop::drop` runs automatically. File handles, locks (`MutexGuard`), buffers (`BufWriter`), and custom guards release resources on every exit path, preventing leaks in both normal and error/panic flows.
</details>

<details><summary>When should you panic versus return a `Result`, and what is the danger of panicking in `Drop`?</summary>
Panic for programmer errors and violated invariants (`unwrap` on impossible cases, index out of bounds, assertion failures) that callers cannot reasonably handle; return `Result` for expected failures like I/O, parsing, validation, or network errors. A panic in `Drop` during unwinding aborts the process (double panic), so `Drop` impls must not panic; and panics must not cross an FFI boundary.
</details>

<details><summary>What is the difference between `Vec::len` and `Vec::capacity`, and why do they matter for performance?</summary>
`len` is the number of initialized elements; `capacity` is how many elements fit in the current allocation before reallocation. Growth is amortized O(1) by geometrically increasing capacity, but each reallocation can copy all elements. Preallocate with `with_capacity`/`reserve`/`collect` from a `size_hint` to avoid repeated copies in hot loops.
</details>

<details><summary>What is `Pin` for, and why do async futures sometimes need it?</summary>
`Pin<P>` guarantees that the pointee will not be moved before it is dropped. Async blocks compile to state-machine futures that can hold references to their own locals (self-referential), so once polled their address must stay fixed; executors pin futures on the heap (`Box::pin`) or stack (`pin!`). Types that are `Unpin` can still be moved; `PhantomPinned` opts out.
</details>

<details><summary>Explain notion of variance: why is `&'static str` usable where `&'a str` is expected but `&mut Vec<&'static str>` cannot be passed as `&mut Vec<&'a str>`?</summary>
`&'a T` is covariant in `'a`: a longer lifetime can be shortened where a shorter one is expected. `&mut T` is covariant in its lifetime but invariant in `T`, because a `&mut Vec<&'generic str>` would let the callee push a short-lived `&'a str` and later read it as `&'static str`, causing use-after-free. Interior mutability (`Cell`, `UnsafeCell`) also forces invariance.
</details>

<details><summary>What is a common cause of `RefCell` runtime panics, and how can you avoid it?</summary>
Holding a `RefMut` (or `Ref`) guard across a call that tries to borrow the same `RefCell` again in a conflicting way panics with `BorrowMutError`/`BorrowError`. Avoid by shortening guard lifetimes (copy/clone data out, scope the borrow in a block or `drop(guard)`), using `try_borrow`/`try_borrow_mut`, or restructuring so borrows do not overlap. Use `Cell` for small `Copy` state.
</details>

<details><summary>What is the difference between `String::from` and `str::to_string` and what does `String::from_utf8` return?</summary>
Everything in Rust is a value; `a[start..=end]` is a range expression, and the `RangeInclusive` returned by `start..=end` implements `SliceIndex`, so `&a[start..=end]` produces `&[T]` (or `&str` for strings), with runtime bounds checks. String slicing must land on UTF-8 char boundaries or it panics.
</details>

<details><summary>Why is `fn foo<T: Clone>(x: T)` sometimes better than `fn foo(x: impl Clone)` and vice versa?</summary>
`impl Trait` in argument position is syntax sugar for a generic parameter; they are almost equivalent. Named generics are required when you need the type parameter in multiple places (return type, other bounds, associated types), and explicit `where` clauses help readability for many bounds. `impl Trait` keeps simple signatures short and is fine for one-off parameters.
</details>

<details><summary>What does the compiler's `?Sized` bound mean?</summary>
By default every type parameter has an implicit `Sized` bound (`size_of` must be known at compile time). `T: ?Sized` relaxes it so the generic can also be used with DSTs like `str`, `[T]`, or `dyn Trait`, usually behind a reference or smart pointer (`&T`, `Box<T>`). This is how `Box<dyn Error>` and `&str` APIs work.
</details>
