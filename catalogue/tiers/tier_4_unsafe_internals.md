# Tier 4 — Advanced Systems, `unsafe` & Runtime Internals

Cross the boundary where the borrow checker cannot prove soundness automatically—exposing safe APIs wrapped around audited invariants, atomics, OS interfaces, and memory models.

> **Grader quick commands:** `./catalogue/project_grader/pgrade list --tier tier4` · `./catalogue/project_grader/pgrade init --tier tier4` · `./catalogue/project_grader/pgrade grade --tier tier4`

Back to [Master Catalogue Hub](../README.md) · [Hints](../HINTS.md) · [Exercises](../EXERCISES.md) · [References](../REFERENCES.md) · [Progress Tracker](../PROGRESS_TRACKER.md)

## Index

| Code | Project | Core Concepts | Stack | Files |
|---|---|---|---|---|
| `61` | [Mini Async Runtime](#p061-mini-async-runtime) | Hand-implementing Future, Pin<T>, raw Waker vtables, and driving kqueue / epoll readiness events. | mio or rustix | [template](../templates/tier4/p061_mini_async_runtime.rs) · [tests](../tests/tier4/p061_mini_async_runtime.rs) · [solution](../solutions/tier4/p061_mini_async_runtime.rs) |
| `62` | [Lock-Free Ring Buffer & Custom Allocator](#p062-lock-free-ring-buffer-custom) | Disciplined unsafe invariants, MaybeUninit, UnsafeCell, atomic memory orderings, and false-sharing padding. | atomic, Miri, Loom, Kani | [template](../templates/tier4/p062_lock_free_ring_buffer_custom.rs) · [tests](../tests/tier4/p062_lock_free_ring_buffer_custom.rs) · [solution](../solutions/tier4/p062_lock_free_ring_buffer_custom.rs) |
| `63` | [Raft Replicated State Machine](#p063-raft-replicated-state-machine) | Sans-I/O architecture (step(event) -> Vec<Action>), deterministic seeded simulation, and network fault injection. | Pure std core + tokio shell | [template](../templates/tier4/p063_raft_replicated_state_machine.rs) · [tests](../tests/tier4/p063_raft_replicated_state_machine.rs) · [solution](../solutions/tier4/p063_raft_replicated_state_machine.rs) |
| `64` | [Linux Container Runtime (Mini-Docker)](#p064-linux-container-runtime-mini) | Raw OS syscalls, clone / unshare, cgroups v2, pivot_root, and seccomp BPF syscall filtering. | rustix / nix | [template](../templates/tier4/p064_linux_container_runtime_mini.rs) · [tests](../tests/tier4/p064_linux_container_runtime_mini.rs) · [solution](../solutions/tier4/p064_linux_container_runtime_mini.rs) |
| `65` | [Userspace TCP/IP Stack (RFC 793)](#p065-userspace-tcp-ip-stack-rfc-793) | Zero-copy packet framing, checksum math, timer-driven retransmission state machines, and socket buffer queues. | tun-tap, bytes | [template](../templates/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs) · [tests](../tests/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs) · [solution](../solutions/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs) |
| `66` | [eBPF XDP Packet Filter & Kernel Profiler](#p066-ebpf-xdp-packet-filter-kernel) | Kernel-verifier-compliant #![no_std] eBPF bytecode, BPF maps, and ring-buffer streaming to userspace. | aya | [template](../templates/tier4/p066_ebpf_xdp_packet_filter_kernel.rs) · [tests](../tests/tier4/p066_ebpf_xdp_packet_filter_kernel.rs) · [solution](../solutions/tier4/p066_ebpf_xdp_packet_filter_kernel.rs) |
| `67` | [Optimizing Compiler & Native JIT Engine](#p067-optimizing-compiler-native-jit) | Bidirectional type inference, arena control-flow graphs, optimization passes, and W^X mmap / mprotect buffers. | cranelift or custom emitter | [template](../templates/tier4/p067_optimizing_compiler_native_jit.rs) · [tests](../tests/tier4/p067_optimizing_compiler_native_jit.rs) · [solution](../solutions/tier4/p067_optimizing_compiler_native_jit.rs) |
| `68` | [FUSE Userspace Filesystem](#p068-fuse-userspace-filesystem) | Inode-to-path mapping, POSIX permission semantics, block caching, and concurrent VFS callback safety. | fuser | [template](../templates/tier4/p068_fuse_userspace_filesystem.rs) · [tests](../tests/tier4/p068_fuse_userspace_filesystem.rs) · [solution](../solutions/tier4/p068_fuse_userspace_filesystem.rs) |
| `69` | [QUIC Transport Protocol Implementation](#p069-quic-transport-protocol) | Sans-I/O protocol state machine, integrated TLS 1.3 handshake framing, pacing timers, and variable-length ints. | tokio, ring | [template](../templates/tier4/p069_quic_transport_protocol.rs) · [tests](../tests/tier4/p069_quic_transport_protocol.rs) · [solution](../solutions/tier4/p069_quic_transport_protocol.rs) |
| `70` | [Lock-Free Concurrent Hash Map](#p070-lock-free-concurrent-hash-map) | Epoch-based memory reclamation (or hazard pointers), atomic CAS loops, pointer tagging, and ABA prevention. | std::sync::atomic, Miri, Loom | [template](../templates/tier4/p070_lock_free_concurrent_hash_map.rs) · [tests](../tests/tier4/p070_lock_free_concurrent_hash_map.rs) · [solution](../solutions/tier4/p070_lock_free_concurrent_hash_map.rs) |
| `71` | [io_uring Asynchronous Storage & Network Server](#p071-io-uring-asynchronous-storage) | Ownership of kernel-borrowed buffers (completion-based async vs. readiness-based), registered fixed buffers, and Pin safety. | io-uring | [template](../templates/tier4/p071_io_uring_asynchronous_storage.rs) · [tests](../tests/tier4/p071_io_uring_asynchronous_storage.rs) · [solution](../solutions/tier4/p071_io_uring_asynchronous_storage.rs) |
| `72` | [Source-Level Interactive Debugger](#p072-source-level-interactive-debugger) | ptrace process control, ELF symbol loading, DWARF debug info parsing, and single- stepping instruction restoration. | nix, gimli, object | [template](../templates/tier4/p072_source_level_interactive_debugger.rs) · [tests](../tests/tier4/p072_source_level_interactive_debugger.rs) · [solution](../solutions/tier4/p072_source_level_interactive_debugger.rs) |
| `73` | [Native ELF / Mach-O Linker](#p073-native-elf-mach-o-linker) | Parallel symbol-table resolution, memory-mapped output layout, relocation math, and binary ABI invariants. | object, memmap2, rayon | [template](../templates/tier4/p073_native_elf_mach_o_linker.rs) · [tests](../tests/tier4/p073_native_elf_mach_o_linker.rs) · [solution](../solutions/tier4/p073_native_elf_mach_o_linker.rs) |
| `74` | [Coverage-Guided Fuzzer (Mini-AFL)](#p074-coverage-guided-fuzzer-mini-afl) | POSIX shared memory, forkserver process orchestration, havoc/splice mutators, and corpus scheduling. | nix, std | [template](../templates/tier4/p074_coverage_guided_fuzzer_mini_afl.rs) · [tests](../tests/tier4/p074_coverage_guided_fuzzer_mini_afl.rs) · [solution](../solutions/tier4/p074_coverage_guided_fuzzer_mini_afl.rs) |
| `75` | [Dynamic Binary Translator & CPU Emulator](#p075-dynamic-binary-translator-cpu) | Instruction decoder tables, code-cache management, executable memory protection, and register state mapping. | std + custom emitter | [template](../templates/tier4/p075_dynamic_binary_translator_cpu.rs) · [tests](../tests/tier4/p075_dynamic_binary_translator_cpu.rs) · [solution](../solutions/tier4/p075_dynamic_binary_translator_cpu.rs) |
| `76` | [Continuous eBPF Production Profiler](#p076-continuous-ebpf-production) | Kernel-to-user perf ring buffers, frame-pointer and.eh_frame unwinding, and low- overhead symbol caching. | aya, gimli, object | [template](../templates/tier4/p076_continuous_ebpf_production.rs) · [tests](../tests/tier4/p076_continuous_ebpf_production.rs) · [solution](../solutions/tier4/p076_continuous_ebpf_production.rs) |
| `77` | [Software-Defined Radio (SDR) DSP Receiver](#p077-software-defined-radio-sdr-dsp) | Lock-free SPSC sample rings, complex SIMD FIR/IIR filtering, zero-allocation DSP loops, and USB device FFI. | wide, rtrb, cpal | [template](../templates/tier4/p077_software_defined_radio_sdr_dsp.rs) · [tests](../tests/tier4/p077_software_defined_radio_sdr_dsp.rs) · [solution](../solutions/tier4/p077_software_defined_radio_sdr_dsp.rs) |
| `78` | [High-Frequency Multicast Feed Handler](#p078-high-frequency-multicast-feed) | Socket buffer tuning, core pinning, cache-aligned ring buffers, and zero-copy binary packet decoding. | socket2, rustix | [template](../templates/tier4/p078_high_frequency_multicast_feed.rs) · [tests](../tests/tier4/p078_high_frequency_multicast_feed.rs) · [solution](../solutions/tier4/p078_high_frequency_multicast_feed.rs) |
| `79` | [Static Taint & Symbolic Execution Engine](#p079-static-taint-symbolic-execution) | Persistent/copy-on-write symbolic state forks, CFG traversal, constraint simplification, and solver FFI. | z3 (or custom) | [template](../templates/tier4/p079_static_taint_symbolic_execution.rs) · [tests](../tests/tier4/p079_static_taint_symbolic_execution.rs) · [solution](../solutions/tier4/p079_static_taint_symbolic_execution.rs) |
| `80` | [Distributed File System (Mini-GFS / Ceph)](#p080-distributed-file-system-mini-gfs) | Heartbeat failure detection, chunk checksum verification, streaming RPC pipelines, and split-brain prevention. | tokio, bytes, crc32fast | [template](../templates/tier4/p080_distributed_file_system_mini_gfs.rs) · [tests](../tests/tier4/p080_distributed_file_system_mini_gfs.rs) · [solution](../solutions/tier4/p080_distributed_file_system_mini_gfs.rs) |

<a id="p061-mini-async-runtime"></a>

## 61 — Mini Async Runtime

**ID:** `p061_mini_async_runtime` | **Primary Stack:** `mio or rustix` | **Time Budget:** `1500 ms`

Implement an async executor, timer wheel, and non-blocking OS I/O reactor from scratch. Async runtimes like Tokio multiplex thousands of concurrent tasks onto a few OS threads by polling state machines only when the OS signals readiness.

- **Core Concepts:** Hand-implementing Future, Pin<T>, raw Waker vtables, and driving kqueue / epoll readiness events.
- **Stretch:** build a multi-threaded work-stealing scheduler with local task deques.
- **Architecture:** Separates a single-threaded cooperative `Executor` (owning `Box<dyn Future>` tasks, a ready `VecDeque<TaskId>`, and a logical `BTreeMap<u64, Vec<Waker>>` timer wheel) from raw `Waker` plumbing built directly on `RawWakerVTable`. `block_on` pairs a pinned future with an `AtomicBool`-backed waker, while `Executor::run_until_idle` drains ready tasks and re-registers pending futures only when woken by a waker or expired timer deadline.
- **Starter / Tests / Reference:** [`templates/tier4/p061_mini_async_runtime.rs`](../templates/tier4/p061_mini_async_runtime.rs) · [`tests/tier4/p061_mini_async_runtime.rs`](../tests/tier4/p061_mini_async_runtime.rs) · [`solutions/tier4/p061_mini_async_runtime.rs`](../solutions/tier4/p061_mini_async_runtime.rs)

### Exercises

1. Add a `spawn_join` handle returning a `Future<Output = T>` backed by an `Rc<RefCell<Option<T>>>` result slot.
2. Replace the `BTreeMap` timer queue with a hierarchical hashed timing wheel for O(1) timer insertion.
3. Implement a `select_first(a, b)` combinator that polls two pinned futures and returns the first ready output.
4. Add a multi-threaded work-stealing scheduler prototype using `Arc` wakers and per-worker deques.

### Progressive Hints

<details><summary>Hint 1</summary>

Keep every `RawWakerVTable` function balanced on reference counts: `clone` increments, `wake` and `drop` take ownership and drop, and `wake_by_ref` borrows without decrementing.

</details>
<details><summary>Hint 2</summary>

Store timers in a `BTreeMap<u64, Vec<Waker>>` keyed by deadline tick so `advance_to(tick)` can drain `..=tick` cleanly and drop the `RefCell` borrow before calling `w.wake()`.

</details>
<details><summary>Hint 3</summary>

In `Sleep::poll`, check `now >= deadline` before checking `self.registered`, and push the waker only once so repeated polls do not duplicate entries.

</details>

### References

- Rust std::task::RawWakerVTable documentation
- Asynchronous Programming in Rust — Building an Executor (rust-lang.github.io/async-book)
- Tokio Runtime Architecture (docs.rs/tokio)

**Try it:** `./catalogue/project_grader/pgrade init --project 61 && ./catalogue/project_grader/pgrade grade --project 61`

---

<a id="p062-lock-free-ring-buffer-custom"></a>

## 62 — Lock-Free Ring Buffer & Custom Allocator

**ID:** `p062_lock_free_ring_buffer_custom` | **Primary Stack:** `atomic, Miri, Loom, Kani` | **Time Budget:** `1500 ms`

Build an SPSC lock-free queue and a bump, pool, or slab memory allocator exposing a completely safe public API. Lock-free queues pass data between threads using CPU atomic instructions instead of mutexes, eliminating blocking and priority inversion.

- **Core Concepts:** Disciplined unsafe invariants, MaybeUninit, UnsafeCell, atomic memory orderings, and false-sharing padding.
- **Stretch:** pass exhaustive Loom interleaving and zero-warning Miri tests.
- **Architecture:** Encapsulates an SPSC ring buffer behind split `Producer<T>` and `Consumer<T>` handles (`Send` but `!Sync`) sharing a cache-line-padded `RingInner<T>` with power-of-two `UnsafeCell<MaybeUninit<T>>` slots and monotonically wrapping `AtomicUsize` head/tail cursors. Alongside it, `BumpAllocator` exposes a safe linear arena returning aligned byte offsets with O(1) reset.
- **Starter / Tests / Reference:** [`templates/tier4/p062_lock_free_ring_buffer_custom.rs`](../templates/tier4/p062_lock_free_ring_buffer_custom.rs) · [`tests/tier4/p062_lock_free_ring_buffer_custom.rs`](../tests/tier4/p062_lock_free_ring_buffer_custom.rs) · [`solutions/tier4/p062_lock_free_ring_buffer_custom.rs`](../solutions/tier4/p062_lock_free_ring_buffer_custom.rs)

### Exercises

1. Add `try_push_batch` and `try_pop_batch` to amortize atomic loads across multiple elements.
2. Verify the ring buffer under `cargo miri test` to confirm zero aliasing or uninitialized-read UB.
3. Implement a fixed-size `SlabAllocator<T>` reusing freed slots via an intrusive free-list index.
4. Cache the peer cursor locally on `Producer` and `Consumer` to eliminate unnecessary cross-core atomic loads.

### Progressive Hints

<details><summary>Hint 1</summary>

Pad `head` and `tail` with `#[repr(align(64))]` so the producer and consumer cores do not bounce the same cache line on every push/pop.

</details>
<details><summary>Hint 2</summary>

Use `Relaxed` for reading your own cursor, `Acquire` when loading the peer's cursor before touching a slot, and `Release` after writing or reading out the `MaybeUninit<T>` slot.

</details>
<details><summary>Hint 3</summary>

In `Drop for RingInner<T>`, iterate from `head` to `tail` and call `assume_init_drop()` so buffered elements never leak when the channel drops.

</details>

### References

- The Rustonomicon — Atomics and Memory Ordering
- Mara Bos, Rust Atomics and Locks (Chapter 1–3, O'Reilly)
- rtrb crate design notes (docs.rs/rtrb)

**Try it:** `./catalogue/project_grader/pgrade init --project 62 && ./catalogue/project_grader/pgrade grade --project 62`

---

<a id="p063-raft-replicated-state-machine"></a>

## 63 — Raft Replicated State Machine

**ID:** `p063_raft_replicated_state_machine` | **Primary Stack:** `Pure std core + tokio shell` | **Time Budget:** `1500 ms`

Implement leader election, log replication, and snapshotting on top of your storage engine using a pure, I/O-free state machine. Raft guarantees that a cluster of servers agrees on the exact same sequence of commands even when nodes crash or networks split.

- **Core Concepts:** Sans-I/O architecture (step(event) -> Vec<Action>), deterministic seeded simulation, and network fault injection.
- **Stretch:** verify linearizability under randomized partitions and node crashes.
- **Architecture:** Implements a pure Sans-I/O `RaftNode` whose single entry point `step(event) -> Vec<Action>` handles leader election, log up-to-date voting checks, heartbeat/AppendEntries replication, quorum `commit_index` advancement, and stepping down on higher terms without touching clocks or sockets.
- **Starter / Tests / Reference:** [`templates/tier4/p063_raft_replicated_state_machine.rs`](../templates/tier4/p063_raft_replicated_state_machine.rs) · [`tests/tier4/p063_raft_replicated_state_machine.rs`](../tests/tier4/p063_raft_replicated_state_machine.rs) · [`solutions/tier4/p063_raft_replicated_state_machine.rs`](../solutions/tier4/p063_raft_replicated_state_machine.rs)

### Exercises

1. Add log conflict truncation optimization where followers report their conflicting term and first index to skip multiple indices per RTT.
2. Build a deterministic seeded network simulator that drops, delays, duplicates, and reorders `Action::Send` messages.
3. Implement `InstallSnapshot` RPC handling and log compaction once the log exceeds a threshold length.
4. Write a linearizability checker asserting all nodes commit identical commands at every log index.

### Progressive Hints

<details><summary>Hint 1</summary>

Use 1-based log indices in RPC messages (`0` means empty) and write a small `term_at(index)` helper that returns `0` for index `0`.

</details>
<details><summary>Hint 2</summary>

Before granting a vote, confirm both `voted_for.is_none() || voted_for == Some(candidate_id)` and that the candidate's `(last_log_term, last_log_index)` is at least as up to date as yours.

</details>
<details><summary>Hint 3</summary>

Leaders must only advance `commit_index` to entries written in `self.current_term` once replicated on at least `(peers.len() + 1) / 2 + 1` nodes.

</details>

### References

- Diego Ongaro & John Ousterhout, In Search of an Understandable Consensus Algorithm (Raft Paper, 2014)
- Raft Visualization & Reference (raft.github.io)
- TigerBeetle / Tokio Sans-I/O protocol design notes

**Try it:** `./catalogue/project_grader/pgrade init --project 63 && ./catalogue/project_grader/pgrade grade --project 63`

---

<a id="p064-linux-container-runtime-mini"></a>

## 64 — Linux Container Runtime (Mini-Docker)

**ID:** `p064_linux_container_runtime_mini` | **Primary Stack:** `rustix / nix` | **Time Budget:** `1500 ms`

Isolate Linux processes with private PID, mount, network, and user namespaces, resource limits, and overlay filesystems. Containers are not virtual machines—they are ordinary Linux processes boxed in by kernel isolation primitives.

- **Core Concepts:** Raw OS syscalls, clone / unshare, cgroups v2, pivot_root, and seccomp BPF syscall filtering.
- **Stretch:** pull and unpack real OCI container image layers from a registry.
- **Architecture:** Models Linux container isolation configuration purely in `std`: a strict cgroups v2 `memory.max` parser/formatter (`"max"` or unsigned bytes), a `memory.events` key-count parser, a `Namespace` enum mapping isolation types to Linux `CLONE_NEW*` bitflags, and a `ContainerConfig::validate` safety check.
- **Starter / Tests / Reference:** [`templates/tier4/p064_linux_container_runtime_mini.rs`](../templates/tier4/p064_linux_container_runtime_mini.rs) · [`tests/tier4/p064_linux_container_runtime_mini.rs`](../tests/tier4/p064_linux_container_runtime_mini.rs) · [`solutions/tier4/p064_linux_container_runtime_mini.rs`](../solutions/tier4/p064_linux_container_runtime_mini.rs)

### Exercises

1. Extend `parse_memory_max` to accept optional `K`, `M`, and `G` IEC suffixes when parsing human-readable container specs.
2. Add a `SeccompPolicy` allowlist evaluator mapping syscall numbers to `Allow`/`Trap`/`Kill` actions.
3. Add a Linux `OverlaySpec` validator checking `lowerdir`, `upperdir`, `workdir`, and `merged` paths.
4. Wire the validated config into `unshare(2)` / `clone(2)` via `rustix` inside a Linux VM.

### Progressive Hints

<details><summary>Hint 1</summary>

Trim trailing newlines from cgroups sysfs files before matching `"max"` or checking ASCII digits.

</details>
<details><summary>Hint 2</summary>

Keep `parse_memory_events` strict about exact two-token lines while skipping blank lines.

</details>
<details><summary>Hint 3</summary>

Reject relative paths, `..` traversal, zero-byte memory limits, and invalid hostname characters in `validate()`.

</details>

### References

- Linux Kernel Documentation — Control Group v2 (memory.max, memory.events)
- Linux man-pages: clone(2), namespaces(7), pivot_root(2)
- OCI Runtime Specification (github.com/opencontainers/runtime-spec)

**Try it:** `./catalogue/project_grader/pgrade init --project 64 && ./catalogue/project_grader/pgrade grade --project 64`

---

<a id="p065-userspace-tcp-ip-stack-rfc-793"></a>

## 65 — Userspace TCP/IP Stack (RFC 793)

**ID:** `p065_userspace_tcp_ip_stack_rfc_793` | **Primary Stack:** `tun-tap, bytes` | **Time Budget:** `1500 ms`

Implement IPv4 and TCP—three-way handshake, sliding window, retransmissions, and congestion control—over a raw Linux TUN device. Instead of relying on the OS kernel's networking stack, you turn raw IP packets into reliable byte streams yourself.

- **Core Concepts:** Zero-copy packet framing, checksum math, timer-driven retransmission state machines, and socket buffer queues.
- **Stretch:** serve a real HTTP response over your own TCP stack directly to curl.
- **Architecture:** Combines RFC 1071 one's-complement checksum arithmetic (including IPv4 TCP pseudo-header framing), a big-endian 20-byte `TcpHeader` codec with length and data-offset validation, and a minimal passive-open RFC 793 `TcpConn` state machine covering `Listen -> SynReceived -> Established -> LastAck -> Closed` and `RST` handling.
- **Starter / Tests / Reference:** [`templates/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs`](../templates/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs) · [`tests/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs`](../tests/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs) · [`solutions/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs`](../solutions/tier4/p065_userspace_tcp_ip_stack_rfc_793.rs)

### Exercises

1. Add an IPv4 header encoder/decoder and verify end-to-end checksums across IPv4 + TCP.
2. Implement active-open transitions (`SynSent`, `FinWait1`, `FinWait2`, `TimeWait`) for client connections.
3. Add an out-of-order receive buffer and sliding-window flow control tracking `rcv_wnd`.
4. Implement a retransmission timer queue with exponential backoff and duplicate-ACK fast retransmit.

### Progressive Hints

<details><summary>Hint 1</summary>

Sum 16-bit big-endian words into a `u32`, pad a trailing odd byte as `(last as u32) << 8`, fold carries with `while (sum >> 16) != 0`, and return `!(sum as u16)`.

</details>
<details><summary>Hint 2</summary>

Build the 12-byte IPv4 pseudo-header as `[src_ip, dst_ip, 0, 6, tcp_len_be]` before running `internet_checksum`.

</details>
<details><summary>Hint 3</summary>

Remember that `SYN` and `FIN` each consume 1 sequence number, so advance `rcv_nxt` and `snd_nxt` with `wrapping_add(1)`.

</details>

### References

- RFC 1071 — Computing the Internet Checksum
- RFC 793 / RFC 9293 — Transmission Control Protocol
- Jon Gjengset, Implementing TCP in Rust (YouTube / rust-tcp)

**Try it:** `./catalogue/project_grader/pgrade init --project 65 && ./catalogue/project_grader/pgrade grade --project 65`

---

<a id="p066-ebpf-xdp-packet-filter-kernel"></a>

## 66 — eBPF XDP Packet Filter & Kernel Profiler

**ID:** `p066_ebpf_xdp_packet_filter_kernel` | **Primary Stack:** `aya` | **Time Budget:** `1500 ms`

Write kernel-space eBPF programs in pure Rust to drop malformed packets at line rate or trace syscall latency in real time. eBPF lets you safely run sandboxed bytecode inside the Linux kernel without writing crash-prone kernel modules.

- **Core Concepts:** Kernel-verifier-compliant #![no_std] eBPF bytecode, BPF maps, and ring-buffer streaming to userspace.
- **Stretch:** build a live TUI dashboard plotting per-process syscall latency histograms.
- **Architecture:** Models a minimal register-based eBPF/XDP bytecode (`R0` return action, `R1..R9` scratch, `R10` read-only frame pointer) with a static single-pass abstract verifier checking register initialization, forward-only DAG jumps, division-by-zero, and packet-length bounds before execution inside `run_xdp`.
- **Starter / Tests / Reference:** [`templates/tier4/p066_ebpf_xdp_packet_filter_kernel.rs`](../templates/tier4/p066_ebpf_xdp_packet_filter_kernel.rs) · [`tests/tier4/p066_ebpf_xdp_packet_filter_kernel.rs`](../tests/tier4/p066_ebpf_xdp_packet_filter_kernel.rs) · [`solutions/tier4/p066_ebpf_xdp_packet_filter_kernel.rs`](../solutions/tier4/p066_ebpf_xdp_packet_filter_kernel.rs)

### Exercises

1. Add 16-bit and 32-bit packet loads (`LoadPktU16`, `LoadPktU32`) requiring `offset + width <= proven_len`.
2. Support register-to-register ALU instructions (`MovReg`, `AddReg`) and track exact non-zero divisor invariants.
3. Add a simulated BPF hash map (`MapLookup`, `MapUpdate`) to count dropped packets per source IP.
4. Verify full CFG paths with a worklist fixed-point solver instead of single-pass forward scanning.

### Progressive Hints

<details><summary>Hint 1</summary>

Track both an initialization bitmask (`init_mask: u16`) and a proven minimum packet length (`proven_len: usize`) along the program.

</details>
<details><summary>Hint 2</summary>

When verifying a forward jump target, conservatively join state at the target using bitwise AND for `init_mask` and `min` for `proven_len`.

</details>
<details><summary>Hint 3</summary>

On fallthrough after `JmpIfPktTooShort { min_len, target }`, raise `proven_len = proven_len.max(min_len)` because shorter packets took the jump.

</details>

### References

- Linux Kernel Documentation — eBPF Verifier
- Aya Rust eBPF Book (aya-rs.dev/book)
- RFC 9669 — BPF Instruction Set Architecture

**Try it:** `./catalogue/project_grader/pgrade init --project 66 && ./catalogue/project_grader/pgrade grade --project 66`

---

<a id="p067-optimizing-compiler-native-jit"></a>

## 67 — Optimizing Compiler & Native JIT Engine

**ID:** `p067_optimizing_compiler_native_jit` | **Primary Stack:** `cranelift or custom emitter` | **Time Budget:** `1500 ms`

Lower a statically typed language through type checking and SSA IR into native x86_64 / ARM64 machine code executed in memory. Static Single Assignment (SSA) form makes dead-code elimination and register allocation straightforward before emitting executable bytes.

- **Core Concepts:** Bidirectional type inference, arena control-flow graphs, optimization passes, and W^X mmap / mprotect buffers.
- **Stretch:** support closures and benchmark your JIT against rustc -O.
- **Architecture:** Defines a linear SSA IR (`Const`, `Copy`, `BinOp`, `Ret`) paired with two composable passes: forward `constant_fold` (constant folding, copy propagation, and algebraic identities while preserving division-by-zero traps) and backward `dead_code_elim` (liveness sweep keeping `Ret` dependencies and trapping `Div` ops).
- **Starter / Tests / Reference:** [`templates/tier4/p067_optimizing_compiler_native_jit.rs`](../templates/tier4/p067_optimizing_compiler_native_jit.rs) · [`tests/tier4/p067_optimizing_compiler_native_jit.rs`](../tests/tier4/p067_optimizing_compiler_native_jit.rs) · [`solutions/tier4/p067_optimizing_compiler_native_jit.rs`](../solutions/tier4/p067_optimizing_compiler_native_jit.rs)

### Exercises

1. Add bitwise ops (`And`, `Or`, `Xor`, `Shl`) and corresponding algebraic identities (`x ^ x -> 0`, `x & 0 -> 0`).
2. Implement global value numbering (GVN) to eliminate redundant duplicate expressions.
3. Add basic blocks with `Phi` nodes and conditional branches, then run sparse conditional constant propagation (SCCP).
4. Lower optimized SSA instructions to x86_64 or AArch64 machine bytes into a `Vec<u8>` buffer.

### Progressive Hints

<details><summary>Hint 1</summary>

Follow `copies` transitively via a `resolve` helper before checking `consts` or emitting operand references.

</details>
<details><summary>Hint 2</summary>

Only fold `BinOp::Div` when the divisor is a known non-zero constant; leave `x / 0` intact so semantics match the unoptimized program.

</details>
<details><summary>Hint 3</summary>

Run `dead_code_elim` in reverse order, maintaining a `live` set of `ValueId`s needed by `Ret` (or side-effecting `Div`).

</details>

### References

- Cooper & Torczon, Engineering a Compiler (SSA and Optimization Chapters)
- Cranelift IR Design Documentation (docs.rs/cranelift-codegen)
- Braun et al., Simple and Efficient Construction of SSA Form (2013)

**Try it:** `./catalogue/project_grader/pgrade init --project 67 && ./catalogue/project_grader/pgrade grade --project 67`

---

<a id="p068-fuse-userspace-filesystem"></a>

## 68 — FUSE Userspace Filesystem

**ID:** `p068_fuse_userspace_filesystem` | **Primary Stack:** `fuser` | **Time Budget:** `1500 ms`

Mount a custom filesystem in userspace—such as an encrypted vault, copy-on-write snapshot store, or S3-backed virtual drive. FUSE forwards standard OS file calls (open, read, readdir) to your Rust process so any app can browse your virtual data as normal files.

- **Core Concepts:** Inode-to-path mapping, POSIX permission semantics, block caching, and concurrent VFS callback safety.
- **Stretch:** pass the pjdfstest POSIX filesystem compliance test suite.
- **Architecture:** Implements an in-memory POSIX-like `InodeFs` mapping `InodeId` numbers (root fixed at `1`) to file byte buffers or sorted `BTreeMap<String, InodeId>` directory tables, enforcing `nlink`, name validation, and classic POSIX error codes (`NotFound`, `AlreadyExists`, `NotDir`, `IsDir`, `NotEmpty`).
- **Starter / Tests / Reference:** [`templates/tier4/p068_fuse_userspace_filesystem.rs`](../templates/tier4/p068_fuse_userspace_filesystem.rs) · [`tests/tier4/p068_fuse_userspace_filesystem.rs`](../tests/tier4/p068_fuse_userspace_filesystem.rs) · [`solutions/tier4/p068_fuse_userspace_filesystem.rs`](../solutions/tier4/p068_fuse_userspace_filesystem.rs)

### Exercises

1. Implement `link(parent, name, existing_ino)` for hard links and verify inode deletion only occurs when `nlink == 0`.
2. Add `rename(old_parent, old_name, new_parent, new_name)` handling same-dir and cross-dir atomic moves.
3. Implement symbolic links (`NodeKind::Symlink`) with cycle detection in `resolve_path`.
4. Add a block-level LRU cache layer tracking dirty blocks and flush statistics.

### Progressive Hints

<details><summary>Hint 1</summary>

Separate file and directory payloads in an enum so type mismatches cleanly map to `FsError::IsDir` or `FsError::NotDir`.

</details>
<details><summary>Hint 2</summary>

In `write(ino, offset, data)`, resize the buffer with zeros when `offset + data.len() > bytes.len()` to preserve sparse POSIX write semantics.

</details>
<details><summary>Hint 3</summary>

In `rmdir`, check both that the target is a directory and that its entry map is empty before detaching it from the parent.

</details>

### References

- fuser crate documentation (docs.rs/fuser)
- Linux man-pages: inode(7), open(2), unlink(2), rmdir(2)
- Arpaci-Dusseau, Operating Systems: Three Easy Pieces — File System Implementation

**Try it:** `./catalogue/project_grader/pgrade init --project 68 && ./catalogue/project_grader/pgrade grade --project 68`

---

<a id="p069-quic-transport-protocol"></a>

## 69 — QUIC Transport Protocol Implementation

**ID:** `p069_quic_transport_protocol` | **Primary Stack:** `tokio, ring` | **Time Budget:** `1500 ms`

Implement QUIC over UDP with connection IDs, encrypted packet headers, multiplexed streams, and loss recovery. QUIC powers HTTP/3 by eliminating TCP's head-of-line blocking and merging the transport and TLS 1.3 handshakes into a single round-trip.

- **Core Concepts:** Sans-I/O protocol state machine, integrated TLS 1.3 handshake framing, pacing timers, and variable-length ints.
- **Stretch:** achieve interoperability with a standard QUIC client like quiche or quinn.
- **Architecture:** Implements the RFC 9000 Section 16 variable-length integer codec (1, 2, 4, or 8 bytes with 2-bit length prefix up to `2^62 - 1`), a `StreamFrame` wire encoder/decoder built on top of varints, and a `StreamAssembler` that buffers out-of-order/overlapping byte ranges and emits contiguous output.
- **Starter / Tests / Reference:** [`templates/tier4/p069_quic_transport_protocol.rs`](../templates/tier4/p069_quic_transport_protocol.rs) · [`tests/tier4/p069_quic_transport_protocol.rs`](../tests/tier4/p069_quic_transport_protocol.rs) · [`solutions/tier4/p069_quic_transport_protocol.rs`](../solutions/tier4/p069_quic_transport_protocol.rs)

### Exercises

1. Store contiguous segments in a `BTreeMap<u64, Vec<u8>>` interval map instead of per-byte entries to handle megabyte streams efficiently.
2. Add `MAX_STREAM_DATA` flow-control enforcement rejecting chunks past the peer's advertised credit limit.
3. Implement QUIC packet number reconstruction (RFC 9000 Appendix A.3) from truncated 1–4 byte headers.
4. Add `ACK` range encoding and loss-detection timer tracking for unacknowledged packets.

### Progressive Hints

<details><summary>Hint 1</summary>

The first byte's top two bits (`first >> 6`) encode log2 of the total byte length: `len = 1 << (first >> 6)`.

</details>
<details><summary>Hint 2</summary>

Mask the first byte with `0x3F` when decoding so the length prefix does not corrupt the integer value.

</details>
<details><summary>Hint 3</summary>

In `StreamAssembler::push`, ignore bytes at positions `< self.next_offset` and use `entry(pos).or_insert(byte)` so duplicate retransmissions do not disturb buffered data.

</details>

### References

- RFC 9000 — QUIC: A UDP-Based Multiplexed and Secure Transport (Section 16 & Appendix A.1)
- RFC 9002 — QUIC Loss Detection and Congestion Control
- Cloudflare quiche design docs (github.com/cloudflare/quiche)

**Try it:** `./catalogue/project_grader/pgrade init --project 69 && ./catalogue/project_grader/pgrade grade --project 69`

---

<a id="p070-lock-free-concurrent-hash-map"></a>

## 70 — Lock-Free Concurrent Hash Map

**ID:** `p070_lock_free_concurrent_hash_map` | **Primary Stack:** `std::sync::atomic, Miri, Loom` | **Time Budget:** `1500 ms`

Build a high-throughput concurrent hash map supporting lock-free reads and fine-grained atomic resizing without global locks. Because readers never acquire locks, you must defer freeing old memory until all concurrent threads finish reading it.

- **Core Concepts:** Epoch-based memory reclamation (or hazard pointers), atomic CAS loops, pointer tagging, and ABA prevention.
- **Stretch:** benchmark scaling across 16+ threads against dashmap.
- **Architecture:** Provides a completely safe, lock-free fixed-capacity open-addressing `CasTable` using per-slot `AtomicU64` key/value fields and an `AtomicU8` state (`EMPTY`, `LIVE`, `DELETED`). Immutable key ownership per claimed slot prevents duplicate keys under concurrent writers while `Acquire`/`Release` ordering ensures linearizable visibility.
- **Starter / Tests / Reference:** [`templates/tier4/p070_lock_free_concurrent_hash_map.rs`](../templates/tier4/p070_lock_free_concurrent_hash_map.rs) · [`tests/tier4/p070_lock_free_concurrent_hash_map.rs`](../tests/tier4/p070_lock_free_concurrent_hash_map.rs) · [`solutions/tier4/p070_lock_free_concurrent_hash_map.rs`](../solutions/tier4/p070_lock_free_concurrent_hash_map.rs)

### Exercises

1. Add a dynamic resize wrapper that allocates a double-sized table and cooperatively migrates entries.
2. Implement `compare_exchange_entry(key, current, new)` for atomic lock-free read-modify-write updates.
3. Compare throughput against `std::sync::RwLock<HashMap<u64, u64>>` across 1, 2, 4, and 8 threads.
4. Build an epoch-based reclamation prototype to safely free retired table buffers without global locks.

### Progressive Hints

<details><summary>Hint 1</summary>

Reserve `0` as the empty sentinel key and only allow claiming a slot with `key.compare_exchange(0, new_key, AcqRel, Acquire)`.

</details>
<details><summary>Hint 2</summary>

If the CAS fails with `Err(actual)` where `actual == new_key`, another thread claimed the slot for the same key—update its value and mark it `LIVE`.

</details>
<details><summary>Hint 3</summary>

Use a strong mixer like splitmix64 to spread sequential keys evenly across the power-of-two table.

</details>

### References

- Cliff Click, A Lock-Free Hash Table (2007)
- Crossbeam Epoch documentation (docs.rs/crossbeam-epoch)
- std::sync::atomic::AtomicU64 memory ordering reference

**Try it:** `./catalogue/project_grader/pgrade init --project 70 && ./catalogue/project_grader/pgrade grade --project 70`

---

<a id="p071-io-uring-asynchronous-storage"></a>

## 71 — io_uring Asynchronous Storage & Network Server

**ID:** `p071_io_uring_asynchronous_storage` | **Primary Stack:** `io-uring` | **Time Budget:** `1500 ms`

Bypass traditional syscall overhead by driving high-IOPS disk and socket workloads through Linux io_uring submission/completion rings. Unlike epoll, the kernel reads and writes directly into your memory buffers asynchronously, requiring strict buffer ownership rules.

- **Core Concepts:** Ownership of kernel-borrowed buffers (completion-based async vs. readiness-based), registered fixed buffers, and Pin safety.
- **Stretch:** prove buffer safety on cancellation so dropped futures never cause kernel use-after-free.
- **Architecture:** Models Linux `io_uring` completion-based semantics with explicit buffer ownership tracking: submitting an SQE transitions its registered buffer from `UserOwned` to `InFlight(user_data)`, blocking reuse until the corresponding CQE is actually reaped from the completion queue (even after kernel completion or cancellation).
- **Starter / Tests / Reference:** [`templates/tier4/p071_io_uring_asynchronous_storage.rs`](../templates/tier4/p071_io_uring_asynchronous_storage.rs) · [`tests/tier4/p071_io_uring_asynchronous_storage.rs`](../tests/tier4/p071_io_uring_asynchronous_storage.rs) · [`solutions/tier4/p071_io_uring_asynchronous_storage.rs`](../solutions/tier4/p071_io_uring_asynchronous_storage.rs)

### Exercises

1. Add out-of-order completion (`complete_id(user_data, result)`) simulating varying NVMe latency.
2. Support linked SQEs (`IOSQE_IO_LINK`) where failure of a parent op cancels its chained successor.
3. Wrap `IoRing` in a safe `Future` returning the owned buffer upon completion and handling early drop.
4. Track submission/completion ring wraparound counters (head/tail) modeling kernel-shared memory pages.

### Progressive Hints

<details><summary>Hint 1</summary>

Do not mark a buffer `UserOwned` inside `complete_next` or `cancel`; only transfer ownership back inside `reap_cqe`.

</details>
<details><summary>Hint 2</summary>

Keep a side map `cqe_bufs: HashMap<u64, usize>` linking completed `user_data` tokens back to their borrowed buffer ID.

</details>
<details><summary>Hint 3</summary>

Reject submissions with `RingError::SqFull` when `sq.len() >= sq_capacity` and `BufferInFlight` if the buffer is not `UserOwned`.

</details>

### References

- Jens Axboe, Efficient IO with io_uring (kernel.dk/io_uring.pdf)
- Tokio io-uring buffer ownership model (github.com/tokio-rs/tokio-uring)
- Linux man-pages: io_uring(7)

**Try it:** `./catalogue/project_grader/pgrade init --project 71 && ./catalogue/project_grader/pgrade grade --project 71`

---

<a id="p072-source-level-interactive-debugger"></a>

## 72 — Source-Level Interactive Debugger

**ID:** `p072_source_level_interactive_debugger` | **Primary Stack:** `nix, gimli, object` | **Time Budget:** `1500 ms`

Build a mini-GDB that attaches to a Linux binary, inserts INT3 breakpoints, inspects registers, and unwinds stack frames with source lines. Debuggers temporarily overwrite target instructions with a trap byte and use DWARF metadata to map raw addresses back to code.

- **Core Concepts:** ptrace process control, ELF symbol loading, DWARF debug info parsing, and single- stepping instruction restoration.
- **Stretch:** support conditional breakpoints and printing local Rust struct values.
- **Architecture:** Implements three core debugger primitives in pure `std`: DWARF `ULEB128` and `SLEB128` variable-length integer codecs with overflow/truncation guards, binary-search lookup over sorted `LineEntry` address ranges, and a `BreakpointTable` patching/restoring `INT3` (`0xCC`) bytes in simulated instruction memory.
- **Starter / Tests / Reference:** [`templates/tier4/p072_source_level_interactive_debugger.rs`](../templates/tier4/p072_source_level_interactive_debugger.rs) · [`tests/tier4/p072_source_level_interactive_debugger.rs`](../tests/tier4/p072_source_level_interactive_debugger.rs) · [`solutions/tier4/p072_source_level_interactive_debugger.rs`](../solutions/tier4/p072_source_level_interactive_debugger.rs)

### Exercises

1. Parse a minimal DWARF v4 line-number program state machine (`DW_LNS_advance_pc`, `DW_LNS_advance_line`, `DW_LNS_copy`).
2. Add conditional breakpoints by associating an expression predicate with each saved address.
3. Implement a mock `single_step` helper that restores the original byte, advances PC, and re-arms INT3.
4. Support decoding a stack backtrace by walking simulated frame-pointer (`rbp`) chains.

### Progressive Hints

<details><summary>Hint 1</summary>

In `decode_uleb128`, reject `shift >= 64` and `shift == 63 && (byte & 0x7F) > 1` so 10th-byte overflow cannot silently wrap.

</details>
<details><summary>Hint 2</summary>

In `decode_sleb128`, sign-extend when `shift < 64 && (byte & 0x40) != 0` using `result |= !0i64 << shift`.

</details>
<details><summary>Hint 3</summary>

Use `slice::partition_point(|e| e.addr <= target)` for clean O(log n) line-table lookup.

</details>

### References

- DWARF Debugging Information Format Version 5 (Section 7.6 Variable Length Data & Appendix C)
- gimli crate documentation (docs.rs/gimli)
- Sy Brand, Writing a Linux Debugger (blog.tartanllama.xyz)

**Try it:** `./catalogue/project_grader/pgrade init --project 72 && ./catalogue/project_grader/pgrade grade --project 72`

---

<a id="p073-native-elf-mach-o-linker"></a>

## 73 — Native ELF / Mach-O Linker

**ID:** `p073_native_elf_mach_o_linker` | **Primary Stack:** `object, memmap2, rayon` | **Time Budget:** `1500 ms`

Read compiled.o object files, resolve global symbols across translation units, apply relocations, strip dead sections, and emit a runnable binary. A linker stitches separate compiled modules together by patching placeholder jump and data addresses.

- **Core Concepts:** Parallel symbol-table resolution, memory-mapped output layout, relocation math, and binary ABI invariants.
- **Stretch:** link a real C or Rust "Hello, World" program and execute it.
- **Architecture:** Implements a two-pass static object linker: pass one lays out object code sections contiguously from `base_addr` while collecting global and per-object local symbols (rejecting duplicate globals); pass two patches little-endian 32-bit `Abs32` (`S + A`) and `PcRel32` (`S + A - P`) relocations with local-first resolution and overflow checks.
- **Starter / Tests / Reference:** [`templates/tier4/p073_native_elf_mach_o_linker.rs`](../templates/tier4/p073_native_elf_mach_o_linker.rs) · [`tests/tier4/p073_native_elf_mach_o_linker.rs`](../tests/tier4/p073_native_elf_mach_o_linker.rs) · [`solutions/tier4/p073_native_elf_mach_o_linker.rs`](../solutions/tier4/p073_native_elf_mach_o_linker.rs)

### Exercises

1. Add section alignment padding (e.g., 16-byte aligned text sections filled with `0x90` NOP bytes).
2. Implement weak global symbols where a strong definition overrides a weak one without duplicate errors.
3. Add garbage-collection of unreachable sections starting from an entry symbol (`_start` / `main`).
4. Emit a minimal valid 64-bit ELF header and `PT_LOAD` program header around the linked bytes.

### Progressive Hints

<details><summary>Hint 1</summary>

Resolve a relocation symbol against the owning object's local map before falling back to the global symbol table.

</details>
<details><summary>Hint 2</summary>

Check `reloc.offset.checked_add(4)` against `bytes.len()` before indexing so malformed object files return `OutOfBoundsReloc`.

</details>
<details><summary>Hint 3</summary>

Use `u32::try_from` for `Abs32` and `i32::try_from` for `PcRel32` so truncated displacements fail with `RelocOverflow`.

</details>

### References

- Ian Lance Taylor, Linkers (airs.com/blog/archives/38)
- Rui Ueyama, mold Design Notes (github.com/rui314/mold)
- System V ABI AMD64 Processor Supplement (Relocation Types)

**Try it:** `./catalogue/project_grader/pgrade init --project 73 && ./catalogue/project_grader/pgrade grade --project 73`

---

<a id="p074-coverage-guided-fuzzer-mini-afl"></a>

## 74 — Coverage-Guided Fuzzer (Mini-AFL)

**ID:** `p074_coverage_guided_fuzzer_mini_afl` | **Primary Stack:** `nix, std` | **Time Budget:** `1500 ms`

Instrument or trace target branches into a shared-memory edge-coverage bitmap, mutate byte corpora, and minimize crashing inputs automatically. Coverage-guided fuzzers evolve inputs like a genetic algorithm, keeping mutations that unlock new code paths.

- **Core Concepts:** POSIX shared memory, forkserver process orchestration, havoc/splice mutators, and corpus scheduling.
- **Stretch:** discover real memory-corruption bugs in an intentionally vulnerable C parser.
- **Architecture:** Reproduces AFL's core feedback loop: logarithmic hit-count bucket classification (`classify_hit_count`), directional edge hashing (`((prev >> 1) ^ cur) % map_size`), a `virgin_bits` bitmap novelty tracker distinguishing unseen edges from new hit-count buckets, and a deterministic byte XOR mutator.
- **Starter / Tests / Reference:** [`templates/tier4/p074_coverage_guided_fuzzer_mini_afl.rs`](../templates/tier4/p074_coverage_guided_fuzzer_mini_afl.rs) · [`tests/tier4/p074_coverage_guided_fuzzer_mini_afl.rs`](../tests/tier4/p074_coverage_guided_fuzzer_mini_afl.rs) · [`solutions/tier4/p074_coverage_guided_fuzzer_mini_afl.rs`](../solutions/tier4/p074_coverage_guided_fuzzer_mini_afl.rs)

### Exercises

1. Add arithmetic (+/- 1..35), interesting-value, insert/delete, and splice mutators to build a havoc stage.
2. Implement a corpus scheduler favoring smaller, faster inputs that cover rare edges.
3. Add greedy crash input minimization (delta debugging) preserving the triggering branch signature.
4. Test the tracker by fuzzing a tiny intentionally buggy parser function inside a unit test.

### Progressive Hints

<details><summary>Hint 1</summary>

Initialize every byte of `virgin_bits` to `0xFF`, where a `1` bit means that `(edge, bucket)` has not yet been seen.

</details>
<details><summary>Hint 2</summary>

An index with `(*slot & bucket) != 0` reports `NewEdge` if `*slot == 0xFF` prior to clearing, otherwise `NewBucket`.

</details>
<details><summary>Hint 3</summary>

Do not downgrade `novelty` from `NewEdge` back to `NewBucket` when later edges in the same trace hit new buckets.

</details>

### References

- AFL Technical Whitepaper (lcamtuf.coredump.cx/afl/technical_details.txt)
- LibAFL Architecture Paper (Fioraldi et al., 2022)
- The Fuzzing Book — Mutation-Based Fuzzing

**Try it:** `./catalogue/project_grader/pgrade init --project 74 && ./catalogue/project_grader/pgrade grade --project 74`

---

<a id="p075-dynamic-binary-translator-cpu"></a>

## 75 — Dynamic Binary Translator & CPU Emulator

**ID:** `p075_dynamic_binary_translator_cpu` | **Primary Stack:** `std + custom emitter` | **Time Budget:** `1500 ms`

Decode x86_64 or RISC-V machine code, translate hot basic blocks into host instructions on the fly, and intercept guest syscalls. This is the core technology behind Rosetta 2 and QEMU, running foreign binaries at near-native speed.

- **Core Concepts:** Instruction decoder tables, code-cache management, executable memory protection, and register state mapping.
- **Stretch:** run static Linux RISC-V binaries on an x86_64 or ARM64 host.
- **Architecture:** Decodes a 32-bit RV32I-subset instruction format (`ADD`, `SUB`, `ADDI`, `LW`, `SW`, `BEQ`, `JAL`, `ECALL`) with exact bitfield extraction and two's-complement sign extension, driving a minimal `Cpu` step interpreter with little-endian byte memory and hardwired `x0 == 0`.
- **Starter / Tests / Reference:** [`templates/tier4/p075_dynamic_binary_translator_cpu.rs`](../templates/tier4/p075_dynamic_binary_translator_cpu.rs) · [`tests/tier4/p075_dynamic_binary_translator_cpu.rs`](../tests/tier4/p075_dynamic_binary_translator_cpu.rs) · [`solutions/tier4/p075_dynamic_binary_translator_cpu.rs`](../solutions/tier4/p075_dynamic_binary_translator_cpu.rs)

### Exercises

1. Add `LUI`, `AUIPC`, `JALR`, `BLT`, and `BNE` instructions plus an RV32I assembler helper for tests.
2. Group sequential decoded instructions into cached basic blocks (`BTreeMap<u32, Vec<Insn>>`) to simulate a translation cache.
3. Add a basic register liveness / constant-folding pass over decoded basic blocks.
4. Intercept `ECALL` numbers (`a7`) to emulate simple `write` and `exit` guest syscalls.

### Progressive Hints

<details><summary>Hint 1</summary>

Implement `sign_extend(val, bits)` using `((val << (32 - bits)) as i32) >> (32 - bits)` so I/S/B/J immediates sign-extend cleanly.

</details>
<details><summary>Hint 2</summary>

Double-check the scrambled B-type (`12|10:5|4:1|11`) and J-type (`20|10:1|11|19:12`) bit positions against the RV32I specification.

</details>
<details><summary>Hint 3</summary>

Force `self.regs[0] = 0` at the end of every `step` so writes targeting `rd = 0` are silently discarded.

</details>

### References

- The RISC-V Instruction Set Manual, Volume I: Unprivileged ISA (Chapter 2, RV32I)
- QEMU Tiny Code Generator (TCG) Documentation
- Stephen Marz, RISC-V Emulator in Rust notes

**Try it:** `./catalogue/project_grader/pgrade init --project 75 && ./catalogue/project_grader/pgrade grade --project 75`

---

<a id="p076-continuous-ebpf-production"></a>

## 76 — Continuous eBPF Production Profiler

**ID:** `p076_continuous_ebpf_production` | **Primary Stack:** `aya, gimli, object` | **Time Budget:** `1500 ms`

Sample user and kernel call stacks at 99 Hz across an entire Linux host, symbolize addresses via DWARF/ELF tables, and aggregate flamegraphs. Sampling profilers pinpoint CPU bottlenecks in production with under 1% overhead.

- **Core Concepts:** Kernel-to-user perf ring buffers, frame-pointer and.eh_frame unwinding, and low- overhead symbol caching.
- **Stretch:** track off-CPU blocking time alongside on-CPU hotspots.
- **Architecture:** Provides a deterministic `FlamegraphFolder` that canonicalizes root-to-leaf call stacks into Brendan Gregg's folded-stack format (`a;b;c count`), merges profiles across hosts/windows, parses folded text back into structured counts, and ranks leaf self-time and deduplicated inclusive-time hotspots.
- **Starter / Tests / Reference:** [`templates/tier4/p076_continuous_ebpf_production.rs`](../templates/tier4/p076_continuous_ebpf_production.rs) · [`tests/tier4/p076_continuous_ebpf_production.rs`](../tests/tier4/p076_continuous_ebpf_production.rs) · [`solutions/tier4/p076_continuous_ebpf_production.rs`](../solutions/tier4/p076_continuous_ebpf_production.rs)

### Exercises

1. Add a `diff(baseline, current)` method emitting signed deltas to spot latency regressions.
2. Implement prefix/substring filtering so callers can zoom into a subtree (e.g., only stacks containing `tokio`).
3. Generate an inline SVG flamegraph rectangle layout directly from folded stacks.
4. Compress identical frame strings using a string interner table to cut heap memory on large profiles.

### Progressive Hints

<details><summary>Hint 1</summary>

Use a `BTreeMap<String, u64>` so `to_folded()` emits deterministically sorted lines without extra sorting.

</details>
<details><summary>Hint 2</summary>

When parsing folded text, use `rsplit_once(' ')` so frame names containing spaces (e.g., demangled generics) parse cleanly.

</details>
<details><summary>Hint 3</summary>

In `top_inclusive`, deduplicate frames per stack using a `BTreeSet<&str>` so recursive functions are not double-counted.

</details>

### References

- Brendan Gregg, Flame Graphs (brendangregg.com/flamegraphs.html)
- Parca / Pyroscope Continuous Profiling Architecture
- inferno Rust flamegraph crate (docs.rs/inferno)

**Try it:** `./catalogue/project_grader/pgrade init --project 76 && ./catalogue/project_grader/pgrade grade --project 76`

---

<a id="p077-software-defined-radio-sdr-dsp"></a>

## 77 — Software-Defined Radio (SDR) DSP Receiver

**ID:** `p077_software_defined_radio_sdr_dsp` | **Primary Stack:** `wide, rtrb, cpal` | **Time Budget:** `1500 ms`

Ingest live complex IQ radio samples, run FFT waterfalls, and demodulate FM broadcast or ADS-B aircraft transponders in real time. SDR replaces analog radio hardware with high-speed digital signal processing math over raw antenna samples.

- **Core Concepts:** Lock-free SPSC sample rings, complex SIMD FIR/IIR filtering, zero-allocation DSP loops, and USB device FFI.
- **Stretch:** decode live ADS-B flight positions onto a local map.
- **Architecture:** Implements foundational SDR math in pure `std` over complex `Iq { i, q }` samples: Euclidean magnitude and dBFS power, polar-discriminator FM demodulation (`arg(curr * conj(prev))`), causal moving-average FIR smoothing, and an exact DFT spectrum estimator for narrowband tone detection.
- **Starter / Tests / Reference:** [`templates/tier4/p077_software_defined_radio_sdr_dsp.rs`](../templates/tier4/p077_software_defined_radio_sdr_dsp.rs) · [`tests/tier4/p077_software_defined_radio_sdr_dsp.rs`](../tests/tier4/p077_software_defined_radio_sdr_dsp.rs) · [`solutions/tier4/p077_software_defined_radio_sdr_dsp.rs`](../solutions/tier4/p077_software_defined_radio_sdr_dsp.rs)

### Exercises

1. Replace the O(n^2) DFT with an in-place radix-2 Cooley-Tukey FFT and apply a Hann window.
2. Implement a windowed-sinc low-pass FIR filter and 4x decimation stage for broadcast FM audio.
3. Add an ADS-B Manchester preamble detector scanning magnitude envelopes for the `1010000101` pulse pattern.
4. Measure throughput over 1M synthetic IQ samples using chunked iterators to encourage auto-vectorization.

### Progressive Hints

<details><summary>Hint 1</summary>

Use `f32::hypot` for magnitude and `imag.atan2(real)` for phase difference so `±π` wraparound never produces spikes.

</details>
<details><summary>Hint 2</summary>

Compute `curr * conj(prev)` as `real = curr.i * prev.i + curr.q * prev.q` and `imag = curr.q * prev.i - curr.i * prev.q`.

</details>
<details><summary>Hint 3</summary>

Maintain a running sum in `moving_average` so smoothing runs in O(n) regardless of window width.

</details>

### References

- Richard G. Lyons, Understanding Digital Signal Processing (Polar Discriminator & FIR Filters)
- PySDR — A Guide to SDR and DSP using Python (pysdr.org)
- FutureSDR Rust SDR Runtime (docs.rs/futuresdr)

**Try it:** `./catalogue/project_grader/pgrade init --project 77 && ./catalogue/project_grader/pgrade grade --project 77`

---

<a id="p078-high-frequency-multicast-feed"></a>

## 78 — High-Frequency Multicast Feed Handler

**ID:** `p078_high_frequency_multicast_feed` | **Primary Stack:** `socket2, rustix` | **Time Budget:** `1500 ms`

Consume high-rate UDP multicast market-data streams with batched recvmmsg syscalls, sequence- gap detection, and snapshot recovery. Financial exchanges broadcast millions of price updates per second where a single missed packet must be detected and recovered immediately.

- **Core Concepts:** Socket buffer tuning, core pinning, cache-aligned ring buffers, and zero-copy binary packet decoding.
- **Stretch:** feed decoded updates directly into your Limit Order Book (Project 56).
- **Architecture:** Provides a zero-I/O `SeqTracker` modeling UDP multicast market-data sequence integrity: tracks `next_expected` and an ordered `BTreeSet<u64>` of missing packets to classify `InOrder`, `Gap`, `OutOfOrderRecovered`, and `Duplicate` events while coalescing holes into compact inclusive `GapRange` intervals.
- **Starter / Tests / Reference:** [`templates/tier4/p078_high_frequency_multicast_feed.rs`](../templates/tier4/p078_high_frequency_multicast_feed.rs) · [`tests/tier4/p078_high_frequency_multicast_feed.rs`](../tests/tier4/p078_high_frequency_multicast_feed.rs) · [`solutions/tier4/p078_high_frequency_multicast_feed.rs`](../solutions/tier4/p078_high_frequency_multicast_feed.rs)

### Exercises

1. Add A/B multicast line arbitration tracking two redundant feeds sharing the same sequence space.
2. Cap maximum tracked gap size to prevent unbounded memory growth if a sequence jump occurs.
3. Implement a fixed-size resequencing ring buffer that holds out-of-order payloads until gaps fill.
4. Emit snapshot-recovery request triggers whenever a gap remains open beyond a configurable message threshold.

### Progressive Hints

<details><summary>Hint 1</summary>

Insert `expected..seq` into `missing` when `seq > expected`, and advance `next_expected = Some(seq + 1)` immediately.

</details>
<details><summary>Hint 2</summary>

For `seq < expected`, call `self.missing.remove(&seq)`: `true` means `OutOfOrderRecovered`, `false` means `Duplicate`.

</details>
<details><summary>Hint 3</summary>

Build `missing_ranges` in a single linear pass over the sorted `BTreeSet`, extending `last.end` whenever `seq == last.end + 1`.

</details>

### References

- CME Group MDP 3.0 Market Data Protocol Specification
- Nasdaq MoldUDP64 Protocol Specification
- LMAX Disruptor / Low-Latency Feed Handler Design Notes

**Try it:** `./catalogue/project_grader/pgrade init --project 78 && ./catalogue/project_grader/pgrade grade --project 78`

---

<a id="p079-static-taint-symbolic-execution"></a>

## 79 — Static Taint & Symbolic Execution Engine

**ID:** `p079_static_taint_symbolic_execution` | **Primary Stack:** `z3 (or custom)` | **Time Budget:** `1500 ms`

Symbolically execute bytecode or IR paths, collect path constraints, and query an SMT solver to automatically generate inputs reaching target branches. Instead of testing one concrete input, symbolic execution treats inputs as algebraic variables to prove whether a bug is reachable.

- **Core Concepts:** Persistent/copy-on-write symbolic state forks, CFG traversal, constraint simplification, and solver FFI.
- **Stretch:** automatically solve crackme binaries or prove assertion reachability.
- **Architecture:** Defines a recursive algebraic `SymExpr` AST (`Const`, `Var`, `Neg`, `Add`, `Sub`, `Mul`, `Div`) supporting bottom-up constant folding and identity simplification (`x+0`, `x*1`, `x*0`, `x-x`, `--x`), concrete environment evaluation with error reporting, free-variable collection, and taint dependency checking post-simplification.
- **Starter / Tests / Reference:** [`templates/tier4/p079_static_taint_symbolic_execution.rs`](../templates/tier4/p079_static_taint_symbolic_execution.rs) · [`tests/tier4/p079_static_taint_symbolic_execution.rs`](../tests/tier4/p079_static_taint_symbolic_execution.rs) · [`solutions/tier4/p079_static_taint_symbolic_execution.rs`](../solutions/tier4/p079_static_taint_symbolic_execution.rs)

### Exercises

1. Add boolean comparison nodes (`Eq`, `Lt`, `And`, `Not`) to represent branch path conditions.
2. Implement a bounded brute-force / interval solver finding concrete inputs that satisfy a path constraint.
3. Build a tiny stack-bytecode interpreter that forks symbolic states on conditional jumps.
4. Export simplified `SymExpr` path predicates in SMT-LIB2 s-expression format for Z3.

### Progressive Hints

<details><summary>Hint 1</summary>

Simplify children before pattern-matching identities so nested expressions like `(a - a) * secret` collapse cleanly to `0`.

</details>
<details><summary>Hint 2</summary>

Avoid folding `Div(_, Const(0))` so concrete evaluation still surfaces `SymError::DivisionByZero`.

</details>
<details><summary>Hint 3</summary>

Evaluate `is_tainted` on `simplify(expr)` so algebraically canceled secrets (such as `secret * 0`) are not falsely flagged.

</details>

### References

- Cadar et al., KLEE: Unassisted and Automatic Generation of High-Coverage Tests (OSDI 2008)
- Baldoni et al., A Survey of Symbolic Execution Techniques (ACM Computing Surveys, 2018)
- z3 Rust bindings documentation (docs.rs/z3)

**Try it:** `./catalogue/project_grader/pgrade init --project 79 && ./catalogue/project_grader/pgrade grade --project 79`

---

<a id="p080-distributed-file-system-mini-gfs"></a>

## 80 — Distributed File System (Mini-GFS / Ceph)

**ID:** `p080_distributed_file_system_mini_gfs` | **Primary Stack:** `tokio, bytes, crc32fast` | **Time Budget:** `1500 ms`

Build a cluster filesystem with a metadata coordinator, replicated chunk servers, pipelined lease- based appends, and automatic re-replication. Large files are split into fixed-size chunks replicated across machines so hardware failures never lose data.

- **Core Concepts:** Heartbeat failure detection, chunk checksum verification, streaming RPC pipelines, and split-brain prevention.
- **Stretch:** mount your distributed cluster locally via FUSE (Project 68).
- **Architecture:** Implements the core metadata-coordinator placement algorithm for a replicated chunk store: filters to healthy servers with sufficient free space, compares utilization ratios exactly with `u128` cross-multiplication (avoiding floating-point rounding), selects one replica per distinct rack before falling back to same-rack servers, and pairs chunks with pure-`std` FNV-1a integrity verification.
- **Starter / Tests / Reference:** [`templates/tier4/p080_distributed_file_system_mini_gfs.rs`](../templates/tier4/p080_distributed_file_system_mini_gfs.rs) · [`tests/tier4/p080_distributed_file_system_mini_gfs.rs`](../tests/tier4/p080_distributed_file_system_mini_gfs.rs) · [`solutions/tier4/p080_distributed_file_system_mini_gfs.rs`](../solutions/tier4/p080_distributed_file_system_mini_gfs.rs)

### Exercises

1. Add heartbeat timeout tracking that marks chunk servers unhealthy and computes re-replication plans for under-replicated chunks.
2. Implement lease expiration and version numbers on chunk primaries to prevent split-brain concurrent appends.
3. Support placement constraints (e.g., excluding a draining rack or requiring a minimum free-space headroom percentage).
4. Replace FNV-1a with IEEE CRC32 (table-driven in pure `std`) and verify per-64KB block checksums.

### Progressive Hints

<details><summary>Hint 1</summary>

Compare `used_a / cap_a` against `used_b / cap_b` via `(used_a as u128) * (cap_b as u128)` to avoid precision loss and division by zero.

</details>
<details><summary>Hint 2</summary>

Guard capacity checks with `used_bytes.checked_add(chunk_size)` and skip servers with `capacity_bytes == 0` or `!healthy`.

</details>
<details><summary>Hint 3</summary>

Do two passes over the utilization-sorted eligible list: first collect unique racks, then fill remaining replicas from `leftovers`.

</details>

### References

- Ghemawat, Gobioff & Leung, The Google File System (SOSP 2003)
- Weil et al., Ceph: A Scalable, High-Performance Distributed File System (OSDI 2006)
- MIT 6.824 / 6.5840 Distributed Systems Lab Notes

**Try it:** `./catalogue/project_grader/pgrade init --project 80 && ./catalogue/project_grader/pgrade grade --project 80`

---
