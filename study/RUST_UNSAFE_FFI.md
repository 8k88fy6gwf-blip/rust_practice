# Unsafe Rust & FFI — Active Recall Q&A Bank

Soundness contracts, raw pointers, layout, interior mutability, FFI, and Miri. Use after reading primer 14.

<details><summary>What are the exactly five capabilities that require `unsafe`?</summary>
(1) Dereferencing raw pointers (`*const T`, `*mut T`). (2) Calling `unsafe` functions (including `extern` functions and `unsafe` trait methods). (3) Accessing or modifying `static mut` items. (4) Implementing an `unsafe trait` (e.g., `Send`, `Sync`, custom marker traits). (5) Using inline assembly (`asm!`, `global_asm!`). `unsafe` does not disable the borrow checker or other safe rules.
</details>

<details><summary>What is the definition of soundness for a safe API?</summary>
A safe function is sound if no combination of safe code (including on other threads, with panics, and with `mem::forget`) can trigger undefined behavior through it. `unsafe` code must uphold all invariants even if safe callers are malicious or adversarial, because safe code is assumed to be free of preconditions.
</details>

<details><summary>Why should every `unsafe` block have a `SAFETY:` comment?</summary>
The comment acts as a proof obligation: it states the invariant(s) being relied on and why the current context satisfies them (valid pointer, alignment, initialization, aliasing, lifetime, thread-safety). If you cannot write one clearly, the block is probably uninspected or needs a narrower utility. Reviewers and future maintainers can then check the reasoning against changes.
</details>

<details><summary>What are the safety requirements for dereferencing a raw pointer?</summary>
The pointer must be non-null, properly aligned for `T`, valid for the access (within a live allocation), the memory must be initialized and hold a valid `T` value, and aliasing rules must be respected: creating `&mut T` requires exclusivity, `&T` requires no concurrent mutation, and the target must not be used after its allocation is freed. Provenance must trace to a valid allocation.
</details>

<details><summary>What is provenance, and why can computing pointers outside an allocation be UB even without dereferencing?</summary>
Provenance is the permission attached to a pointer to access a specific allocation (and its bounds). In Rust's abstract machine (and Miri/Stacked Borrows), arithmetic that would leave the allocation is invalid even if only later used; `ptr::add` requires the result to stay within the allocation or one past the end. Wrapping arithmetic (`wrapping_add`) avoids UB for address computation but must be cast back within bounds before dereference.
</details>

<details><summary>Why is creating two `&mut` references to overlapping memory UB even if they are never used concurrently?</summary>
`&mut T` carries a noalias guarantee to LLVM and encodes exclusive access in Stacked Borrows; two live `&mut` to the same bytes violate the aliasing model and let the compiler optimize assuming no overlap, causing miscompilation. Use raw pointers or `UnsafeCell` for shared mutability, and ensure `&mut` uniqueness for its entire live range.
</details>

<details><summary>What does `NonNull<T>` provide over `*mut T`?</summary>
It is a wrapper guaranteeing non-null at the type level and is covariant in `T` (and benefits from niche optimization, so `Option<NonNull<T>>` is pointer-sized). It is used for safe abstractions like `Vec`/`Box` internals; dereferencing still requires `unsafe` and the same validity/alignment/lifetime conditions.
</details>

<details><summary>What is `MaybeUninit<T>`, and what are the rules for `assume_init`?</summary>
`MaybeUninit<T>` represents storage that may not yet hold a valid `T`; it avoids eagerly constructing a `T` and allows uninitialized arrays. You may call `assume_init()` / `assume_init_read()` only after every byte of a valid `T` has been written, and each initialized value must be dropped exactly once (no double free, no leak of drop glue unless intended). Reading uninitialized memory as a typed value (especially `bool`/references/integers) is UB.
</details>

<details><summary>What is `#[repr(C)]` for, and when do you need `#[repr(transparent)]` or `#[repr(packed)]`?</summary>
`#[repr(C)]` guarantees C-compatible field order, padding, and layout — required for FFI structs and for reading/writing binary formats. `#[repr(transparent)]` guarantees the same layout/ABI as its single non-zero-sized field, useful for newtype wrappers across FFI. `#[repr(packed)]` removes padding; creating references to its (potentially unaligned) fields is an error/UB, so use `read_unaligned`/`write_unaligned` or copy.
</details>

<details><summary>How do you measure the layout of a struct, and why shouldn't you rely on `repr(Rust)` layout?</summary>
Use `std::mem::{size_of, align_of}`, `offset_of!`, `size_of_val`, `align_of_val`, and `size_of::<Option<T>>()` in tests/const assertions. `repr(Rust)` may reorder fields and exploit niche optimizations (e.g., `Option<&T>` is pointer-sized), and its layout is not stable across compiler versions, so serialization/FFI/hashing raw bytes must use explicit reprs and encoders.
</details>

<details><summary>What is the difference between safe and unsafe `extern` blocks and `extern "C"` functions?</summary>
Calling an `extern` function is unsafe unless declared with `unsafe extern` in newer editions; the call requires `unsafe` because the compiler cannot check the foreign code's preconditions. Declaring `extern "C" fn` in Rust exposes a C ABI callable from C or other languages; it must be `#[no_mangle]`/`#[unsafe(no_mangle)]` to keep the symbol name and must not unwind across the boundary.
</details>

<details><summary>What happens if a Rust panic unwinds across an `extern "C"` boundary, and how do you prevent it?</summary>
Unwinding across a C ABI is undefined behavior (often aborts or corrupts the foreign stack). Prevent by wrapping the body in `std::panic::catch_unwind` at the boundary and returning an error code/sentinel, and/or compiling with `panic = "abort"`. `catch_unwind` requires `UnwindSafe`/`AssertUnwindSafe` for closures and only works when unwinding is enabled.
</details>

<details><summary>What are the rules for passing strings across FFI?</summary>
C strings are NUL-terminated, not length-delimited. Use `CString` to create a NUL-terminated owned string (validating no interior NUL) and `CStr` to borrow a foreign string, converting with `to_str()`/`to_string_lossy()`. Never pass a Rust `String`/`&str` directly without a defined representation, and do not free memory with the wrong allocator.
</details>

<details><summary>How do you transfer ownership across FFI safely in both directions?</summary>
Rust to C: `Box::into_raw` (or `CString::into_raw`) hands out a pointer; provide an explicit destroy function that reconstructs with `Box::from_raw`/`CString::from_raw` to free. C to Rust: wrap pointers in a type with a `Drop` that calls the C library's free function, or document that the caller owns them. Every pointer's ownership and lifetime must be documented at the boundary.
</details>

<details><summary>What does `unsafe impl Send`/`Sync` assert, and how can it go wrong?</summary>
It asserts that moving the type across threads (`Send`) or sharing `&self` across threads (`Sync`) is sound for all uses. It can go wrong when internal pointers/interior mutability are not actually synchronized, or when generic bounds are missing (e.g., `unsafe impl<T> Send for MyPtr<T>` without `T: Send` lets you send `Rc`). These impls are proof obligations and should be minimized and documented.
</details>

<details><summary>What is `UnsafeCell<T>`, and why is it the only legal way to opt out of shared immutability?</summary>
`UnsafeCell<T>` provides `get()` returning `*mut T` and tells the compiler that the interior may change through `&UnsafeCell<T>`, suppressing noalias/`readonly` assumptions. All interior mutability types (`Cell`, `RefCell`, `Mutex`, atomics) are built on it. Using a plain `static` or creating mutation through `&T` otherwise is UB.
</details>

<details><summary>What is unwind safety, and what happens to data structures if a panic occurs mid-mutation?</summary>
Unwind safety means a type/invariant remains valid if unwinding passes through it. If a panic occurs halfway through a mutation (e.g., after `len` is incremented but before a slot is written), the type's invariants may be broken; `catch_unwind`'s `UnwindSafe` bound discourages observing such state. Unsafe containers must write fields in an order that preserves invariants under unwinding or use panic-safe drop guards; `Mutex` poisoning is one standard response.
</details>

<details><summary>Why is memory leakage (forgetting a value) safe in Rust, and what does that imply for unsafe abstractions?</summary>
`std::mem::forget` is safe and leaking is memory-safe; therefore a sound abstraction must remain memory-safe even if destructors never run (e.g., `Rc::into_raw` transfers ownership, guards may be forgotten only via explicit calls like `mem::forget`). You cannot rely on `Drop` to maintain safety invariants unless you design for the leak case (e.g., `ManuallyDrop`, leaking logically).
</details>

<details><summary>What does `std::ptr::drop_in_place` do, and why is its argument typed as `*mut T`?</summary>
It runs the destructor (`Drop::drop`, then drops fields) in place at the given pointer without deallocating the storage. It is unsafe because the pointer must point to a valid, aligned, initialized `T` and must be the only owner; calling it twice causes double free/UB. Typing it as `*mut T` allows calling on raw storage in containers and unions.
</details>

<details><summary>What is `ManuallyDrop<T>`, and when do you need it?</summary>
A wrapper that suppresses automatic `Drop` for its contained value, giving manual control over when destruction happens. Useful for FFI structs, unions, implementing `Drop` where you need to move fields out, and `Rc::into_raw`-style ownership transfer. You must remember to manually drop or leak the value to maintain soundness.
</details>

<details><summary>What should you test with Miri, and what are Miri's limitations?</summary>
Miri interprets Rust code and detects UB: out-of-bounds, use-after-free, uninitialized reads, misaligned accesses, invalid values, Stacked/Tree Borrows violations, and some data races. Run `cargo +nightly miri test`. Limitations: slow (not for performance validation), limited support for inline assembly, SIMD, FFI calls (need shims), threads (data race detection experimental), and platform-specific code paths; passing Miri is strong evidence but not a complete proof.
</details>

<details><summary>What are common sources of unsoundness in unsafe Rust code?</summary>
Aliasing violations (creating overlapping `&mut`), lifetime transmutation (`mem::transmute` extending lifetimes), invalid enum/bool values, uninitialized reads, missing `Send`/`Sync` bounds, non-unwind-safe mutation, double drop/leaks in `Drop`, insufficient bounds checks in `get_unchecked`, incorrect `repr` assumptions, provenance errors, and FFI ABI/ownership mismatches.
</details>

<details><summary>Why is `std::mem::transmute` dangerous, and what are safer alternatives?</summary>
`transmute` reinterprets bits with no checks, requiring same size and compatible validity; it easily extends lifetimes, turns invalid bit patterns into invalid types (e.g., `u8` -> `bool`), or breaks layout assumptions. Prefer `as` casts for numeric conversions, `from_le_bytes`/`to_le_bytes`, `bytemuck`/`zerocopy` traits for safe bit casts of POD types, `From`/`TryFrom` for conversions, and pointer casts (`as *const T`) for reinterpreting references.
</details>

<details><summary>What is a `union`, and why is reading a union field unsafe?</summary>
A union overlays multiple fields in the same storage (C-compatible), but only one field is valid at a time. Rust cannot track which variant was written, so reading any field requires `unsafe` and correctness depends on external tag/manual tracking. Fields that are `Copy` or `ManuallyDrop` can be used without `Drop`; use enums for safe tagged unions.
</details>

<details><summary>What are inline assembly (`asm!`) and `global_asm!` used for, and what safety obligations do they carry?</summary>
`asm!` embeds target-specific assembly expressions in Rust with `in/out/inout/lateout` operands, clobbers, `options(...)`, and `global_asm!` writes whole symbols/functions. They are used for syscalls, CPU feature instructions, context switches, and performance-critical routines. Obligations: correct constraints/clobbers/register classes, ABI and calling convention, memory/ordering effects (`nomem`, `readonly`, `preserves_flags`), stack alignment, and not violating Rust's aliasing/provenance model.
</details>

<details><summary>What is `catch_unwind` and what are its pitfalls across FFI and threads?</summary>
`catch_unwind` catches unwinding panics from a closure and returns `Result<T, Box<dyn Any + Send>>`; it does not catch aborts (`panic = "abort"` or `panic_abort`) and requires `UnwindSafe` (or `AssertUnwindSafe` with care). Across FFI, it should be the outermost layer to convert panics to error codes; on threads, a panic already terminates the thread and is surfaced by `JoinHandle::join()` as `Err`.
</details>

<details><summary>What is the difference between `ptr::read`, `ptr::write`, and `ptr::copy`/`copy_nonoverlapping`?</summary>
`ptr::read` moves a `T` out of the pointed location (bitwise copy, source considered uninitialized; must not double-drop). `ptr::write` writes a `T` into memory without dropping the old contents (use `drop_in_place` first if initialized). `ptr::copy` handles overlapping regions like `memmove`; `copy_nonoverlapping` is `memcpy` and requires non-overlapping regions. All require validity/alignment and correct element counts.
</details>

<details><summary>What does `slice::from_raw_parts` require?</summary>
The pointer must be non-null, aligned, valid for reads of `len` elements, and the total size must not exceed `isize::MAX`; the memory must be initialized and must not be mutated for the lifetime of the shared slice (`from_raw_parts_mut` requires exclusive access similarly). Rust enforces these conditions even if `len == 0` (the pointer must be aligned and non-null).
</details>

<details><summary>Why should `unsafe fn` bodies use explicit `unsafe` blocks (edition 2021+ lint)?</summary>
With `unsafe_op_in_unsafe_fn`, operations requiring `unsafe` inside an `unsafe fn` still need explicit `unsafe {}` blocks, so each dangerous operation is localized and documented rather than relying on the function's blanket context. This improves auditability and catches assumptions when refactoring; mark `#![deny(unsafe_op_in_unsafe_fn)]` in crates with unsafe code.
</details>

<details><summary>What does `std::mem::zeroed()` / `uninitialized()` mean, and when are they UB?</summary>
Both produce values with unspecified/zeroed bit patterns using unsafe transmutation. `zeroed()` is UB for types where all-zero bits are invalid (references, `NonZero`, enums without a zero discriminant, smart pointers). `uninitialized()` is UB for almost all types because uninitialized memory cannot be read as a typed value and may contain invalid bits; use `MaybeUninit` and initialize before assume_init instead.
</details>
