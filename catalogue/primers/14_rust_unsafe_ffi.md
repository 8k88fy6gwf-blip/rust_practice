# Unsafe Rust & FFI: Contracts and Soundness

Safe Rust is a proof assistant: the compiler checks ownership, lifetimes, bounds, and thread safety so that safe code cannot cause memory corruption or data races. `unsafe` opens a narrow door for capabilities the compiler cannot verify — raw pointers, uninitialized memory, FFI, inline assembly, and custom trait implementations. The rule of the game: **safe code must never be able to trigger undefined behavior through a safe API**, even when it uses an `unsafe` implementation underneath. That property is called *soundness*.

---

## 1. What `unsafe` Unlocks (and What It Does Not)

The main operations that require `unsafe` include:

1. Dereference raw pointers `*const T` / `*mut T`.
2. Call an `unsafe fn` (including `extern` functions and trait methods marked `unsafe`).
3. Access or modify `static mut` items (and mutable statics via `&mut`).
4. Implement an `unsafe trait` (`Send`, `Sync`, custom marker traits).
5. Use inline assembly (`asm!` / `global_asm!`).
6. Read or write fields of a `union`.

`unsafe` does **not** disable the borrow checker, type checker, bounds checks (in safe indexing), or drop checking. Safe code inside an `unsafe fn` still obeys safe rules; the block only grants these specific operations.

```rust
let mut x = 10;
let p: *mut i32 = &mut x;
unsafe {
    *p += 1; // the only reason unsafe is needed
}
assert_eq!(x, 11);
```

### Safety Comments

Every `unsafe` block should carry a comment explaining the invariant that makes it sound:

```rust
// SAFETY: `p` was created from `&mut x` above, `x` is still alive,
// and no other reference to `x` exists for the duration of this block.
unsafe { *p += 1; }
```

If the comment is hard to write, the block probably needs a narrower helper function or a safer abstraction.

## 2. Raw Pointers and Aliasing

Raw pointers do not have lifetimes or borrow rules enforced. Creating them is safe; dereferencing them is unsafe. They may be null, dangling, misaligned, or alias anything.

```rust
let mut data = vec![1u32, 2, 3, 4];
let ptr = data.as_mut_ptr();
unsafe {
    // SAFETY: `data` has 4 elements, index 2 is in bounds, and `ptr` is properly aligned.
    *ptr.add(2) = 30;
    assert_eq!(*ptr.add(2), 30);
}
```

Rules for sound raw-pointer code:

- **Provenance:** a pointer must be derived from a valid allocation; computing out-of-bounds addresses with `add` is only allowed if the result stays within the allocation or one past the end, and must not be dereferenced.
- **Aliasing:** while a `&mut T` exists, no other reference or pointer may be used to read or write the same bytes. `&mut` is a noalias guarantee; creating two `&mut` to overlapping data is UB even if they are not used concurrently.
- **Alignment:** `*mut T` must be aligned to `align_of::<T>()` to dereference.
- **Initialization:** reading uninitialized memory as a typed value is UB (except through `MaybeUninit` APIs and types like `MaybeUninit<T>` whose validity is defined).
- **Validity:** values of a type must satisfy its validity invariant (no invalid `bool`/`char`, no null function pointers, no NaN where disallowed by layout contracts, etc.).
- **Stacked/Tree Borrows:** creating a reference from a pointer grants borrow permissions that must be respected for the reference's lifetime.

Use `std::ptr::{addr_of!, addr_of_mut!}` to take raw pointers to places without creating intermediate references (`&mut (*p).field` can create a reference and violate aliasing when you only wanted a pointer). `NonNull<T>` encodes a non-null invariant and powers `Vec`/`Box` internals. `std::slice::from_raw_parts(ptr, len)` requires non-null, aligned, initialized elements and a total size ≤ `isize::MAX`.

## 3. Memory Layout, `repr`, and `MaybeUninit`

Rust's default `repr(Rust)` may reorder fields, so do not rely on layout for serialization or FFI. Use:

- `#[repr(C)]` — C-compatible field order and alignment; required for FFI structs and unions.
- `#[repr(transparent)]` — same layout as the single non-zero-sized field; ideal for newtypes in FFI.
- `#[repr(u8)]` etc. — choose enum discriminant width.
- `#[repr(align(64))]` / `#[repr(packed)]` — control alignment; packed access to unaligned fields needs `read_unaligned`/`write_unaligned` or copying.

```rust
use std::mem::{size_of, align_of, offset_of};

#[repr(C)]
struct Header {
    magic: u32,
    version: u16,
    flags: u16,
    length: u64,
}

assert_eq!(size_of::<Header>(), 16);
assert_eq!(align_of::<Header>(), 8);
assert_eq!(offset_of!(Header, length), 8);
```

Feature-gated helpers (`offset_of!` stabilized in Rust 1.77; `align_of_val_raw` unsafe) change across versions — prefer deriving offsets from `std::mem::offset_of!` where available.

### Uninitialized Memory

`MaybeUninit<T>` represents possibly-uninitialized storage and avoids eagerly constructing `T`. Read it only after initialization with `assume_init` / `assume_init_read` / `assume_init_drop` and maintain the rule that each value is dropped exactly once.

```rust
use std::mem::MaybeUninit;

fn make_array() -> [String; 3] {
    let mut arr: [MaybeUninit<String>; 3] = std::array::from_fn(|_| MaybeUninit::uninit());
    for (i, slot) in arr.iter_mut().enumerate() {
        slot.write(format!("item-{i}"));
    }
    // SAFETY: every element was written above; `assume_init` consumes each slot once.
    arr.map(|slot| unsafe { slot.assume_init() })
}
```

If a panic can occur mid-initialization, you need drop guards to clean up the already-initialized prefix; otherwise the initialized values leak (memory-safe but a leak, or worse if handled incorrectly). Consider `Vec`'s `set_len` discipline or `MaybeUninit` arrays with an explicit count.

## 4. Soundness of Safe Abstractions

The central obligation: if a function is safe, no sequence of safe calls (including from other threads and including panics) may cause UB. This involves subtle interactions:

- **Unwind safety:** a panic during a mutation must leave invariants intact or leak consistently. Use `std::panic::catch_unwind` tests. `UnwindSafe`/`RefUnwindSafe` are auto traits; unsafe code must not leave values in invalid states during unwinding.
- **Leaking:** safe code can `mem::forget` values. A safe API must remain sound even if a destructor never runs; use `ManuallyDrop` where leaking is required (e.g., `Rc::into_raw` transfers ownership to caller).
- **Drop order and double-free:** track initialization precisely. `ptr::drop_in_place` once.
- **Send/Sync:** implementing `Send` or `Sync` unsafely asserts that moving/sharing is sound for all uses. If a type contains `*mut T` or `Rc`, the compiler does not auto-implement them; your `unsafe impl` is a proof obligation. A classic bug: `unsafe impl<T> Send for MyPtr<T>` without `T: Send` lets you send non-Send types across threads.
- **Variance:** interior mutability (`UnsafeCell`) makes a type invariant in its lifetime and type parameters where needed. `PhantomData<T>` vs `PhantomData<*const T>` vs `PhantomData<fn(T)>` changes drop-check, auto traits, and variance.
- **No references to uninitialized or invalid data:** even creating `&T` (not just using it) requires `T` valid.
- **`&mut T` uniqueness:** no aliases while the reference lives. Use raw pointers or `UnsafeCell` when you need shared mutation, then expose a safe API that enforces rules at runtime if needed.

Test unsafe code with:

- **Miri** (`cargo +nightly miri test`) — detects UB, out-of-bounds, alignment, uninitialized reads, Stacked Borrows violations, data races in supported cases.
- **Loom** for concurrency (`loom` crate), **cargo-fuzz**/AFL for parsers, and **Kani** for bounded proofs.
- **Debug assertions** and custom invariant checks in tests.

## 5. FFI: Calling C from Rust and Rust from C

Rust can call C via `extern "C"` blocks and be called by C via `#[no_mangle] pub extern "C" fn`. The ABI must match exactly (`extern "C"`, `extern "system"` on Windows, etc.).

### Calling C

```rust
use std::ffi::{c_char, c_int, CStr};
use std::ffi::CString;

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn abs(x: c_int) -> c_int;
}

fn c_strlen(s: &str) -> usize {
    let c = CString::new(s).unwrap();
    // SAFETY: `c` is a valid NUL-terminated string alive for the call.
    unsafe { strlen(c.as_ptr()) }
}
assert_eq!(c_strlen("hello"), 5);
```

In Rust 2024, `extern` blocks must be marked `unsafe extern "C"`. For most projects, the `cc` crate compiles a C file in `build.rs` and emits `cargo:rustc-link-lib=...`; or bindgen generates bindings. Prefer vetted crates (`libc`, `windows-sys`, `nix`, `rustix`) over hand-rolled declarations.

Rules for FFI boundaries:

- **ABI types:** use `#[repr(C)]` structs, `core::ffi::{c_char, c_int, c_void}`, `usize` (or `libc::size_t`; `c_size_t` is currently unstable), and fixed-width integers. Never pass Rust `String`, `Vec`, `Box`, or trait objects across C directly without a defined ABI (or `#[repr(C)]` wrappers).
- **Strings:** C strings are NUL-terminated and not length-delimited. Use `CString`/`CStr`; validate interior NULs. Free memory with the matching allocator (`CString` frees its own; do not pass to `free`).
- **Ownership:** document who owns and frees every pointer. Rust -> C: keep alive for the call, or transfer via `Box::into_raw` and reclaim with `Box::from_raw` in an explicit destroy function. Add a `destroy` function to your C-facing API.
- **Panics:** never unwind across `extern "C"` (it is UB on most ABIs; `panic = "abort"` also kills the process). Use `catch_unwind` at the boundary and return error codes.
- **Null and validation:** C APIs may pass NULL, invalid UTF-8, or bogus lengths. Check before dereferencing, return `Option`/`Result` in the safe wrapper.
- **Thread safety:** document whether handles are thread-safe; wrap with `Send`/`Sync` impls only when the C library guarantees it.

### Exposing Rust to C

```rust
use std::ffi::c_int;

#[repr(C)]
pub struct Pair { pub a: c_int, pub b: c_int }

#[unsafe(no_mangle)]
pub extern "C" fn pair_sum(p: Pair) -> c_int {
    p.a.wrapping_add(p.b)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pair_add(p: *mut Pair, delta: c_int) -> c_int {
    if p.is_null() { return -1; }
    // SAFETY: caller guarantees `p` is a valid, aligned, mutable pointer for this call,
    // with no aliasing mutable reference alive.
    let p = unsafe { &mut *p };
    p.a = p.a.wrapping_add(delta);
    p.a
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_pair(p: *mut Pair) {
    if !p.is_null() {
        // SAFETY: `p` came from `Box::into_raw` and has not been freed yet.
        unsafe { drop(Box::from_raw(p)); }
    }
}
```

The Rust `unsafe` marker documents the pointer/ownership contract without changing the C ABI; C callers are still responsible for passing valid pointers and calling `free_pair` exactly once.

(`#[unsafe(no_mangle)]` is the Rust 2024 form; use `#[no_mangle]` on older editions.) Provide a C header (`cbindgen` or hand-written) and test linking from a tiny C program.

## 6. `no_std`, Inline Assembly, and Low-Level Crates

- `#![no_std]` removes `std` and requires `core` + an allocator (`alloc`) if heap is needed; `panic_handler` and `#[panic_handler]` must be defined for binaries, plus a global allocator if using `alloc`.
- `asm!` is stable on many targets; keep asm in tiny audited functions with explicit clobbers/options and document register/flag contracts.
- `volatile` reads/writes via `read_volatile`/`write_volatile` are for memory-mapped I/O and signal-shared memory; they are not synchronization primitives.
- `UnsafeCell<T>` is the only legal way to opt out of shared immutability; custom `Sync` types must ensure no data races.

## 7. Soundness Review Checklist

1. Can safe code cause UB using any public function? Check all `unsafe` blocks and public trait impls.
2. Are every raw pointer's provenance, alignment, initialization, and aliasing guaranteed at the point of dereference?
3. Does every `unsafe impl Send/Sync` carry the needed bounds and invariants?
4. What happens on panic, on early return, and on `mem::forget`?
5. Are FFI lengths/nulls/ownership/panics handled at the boundary?
6. Does Miri pass the test suite? Do fuzzing or property tests cover parser/unsafe paths?
7. Do all `unsafe` blocks have `SAFETY:` comments that state the actual invariant?

## Exercises

1. Implement a `SplitVec<T>` with a fixed-size inline buffer and heap spill using `MaybeUninit`, with correct `Drop`, `Deref`, and panic safety. Run Miri.
2. Write a safe wrapper around C `qsort` (or a fake C comparator in `build.rs`) that validates lengths and catches no panics across the boundary.
3. Implement `our_rc::Rc<T>` using `UnsafeCell` for the count and `ptr::read`/`drop` for values; test cycles and drop order under Miri.
4. Create a `#[repr(C)]` binary packet struct, parse it from bytes with alignment-safe reads (`u32::from_le_bytes`, `ptr::read_unaligned`), and serialize it back.
5. Add an `unsafe impl<T: Send> Send for MyChannel<T>` with bounds, then write a compile-fail test showing `Rc` cannot be sent.
6. Write an `extern "C"` callback API that passes a Rust closure through a `void*` context, catches panics, and frees the context exactly once.
7. Use `cargo +nightly miri test` and fix all Stacked Borrows violations in a deliberately aliasing pointer exercise.
