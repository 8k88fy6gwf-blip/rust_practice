# Primer 24: Operating Systems Internals — Processes, Virtual Memory, Filesystems & Isolation

> What the kernel actually does: virtualization and protection, processes and threads, syscalls and traps, page tables and TLBs, schedulers, futexes and IPC, VFS and filesystems, interrupts and DMA, containers, eBPF, and writing an OS in Rust.

---

## 0. Roadmap and how to use this primer

An operating system is a resource manager and a protection boundary. Everything else — processes, virtual memory, files, sockets, containers — is an abstraction built on two mechanisms: **privilege separation** and **indirection through page tables**.

| Stage | Concept | You can explain… |
| :---: | :--- | :--- |
| 1 | What the kernel does | user/kernel modes, traps, virtualization, multiplexing |
| 2 | Processes & threads | PCB/TCB, `fork`/`exec`, context switches, stacks, TLS |
| 3 | Syscalls & ABI | calling convention, syscall tables, `vDSO`, `io_uring`, `seccomp` |
| 4 | Virtual memory | page tables, TLB, faults, COW, `mmap`, ASLR |
| 5 | Scheduling | CFS/EEVDF, MLFQ, priorities, affinity, cache effects |
| 6 | Synchronization & IPC | futexes, atomics, pipes, sockets, shared memory, signals |
| 7 | Filesystems & VFS | inodes, dentries, page cache, journaling, ext4/ZFS/FUSE |
| 8 | I/O & devices | interrupts, DMA, driver model, block layer, `epoll` |
| 9 | Isolation | namespaces, cgroups, capabilities, VMs, eBPF |
| 10 | Rust in the kernel | `no_std`, allocators, Rust-for-Linux, Redox, async I/O |

Companion reading in this repo: [Primer 16 — Low-Level Rust Systems](16_low_level_rust_systems.md), [Primer 23 — Compilers, Interpreters & VMs](23_compilers_interpreters_vms.md), and [Primer 06 — Systems, Memory & Concurrency](06_systems_memory_and_concurrency.md).

---

## 1. What an operating system does

The kernel provides four things:

1. **Multiplexing:** many processes share one CPU, one physical memory, and a handful of devices. Scheduling, memory management, and I/O queues make that sharing safe and fair.
2. **Abstraction:** files, sockets, pipes, processes, and signals hide hardware diversity behind uniform interfaces.
3. **Protection:** user code runs in an unprivileged mode and can touch only memory the kernel has mapped for it. Hardware (MMU, privilege rings, interrupts) enforces the boundary; the kernel is the only code allowed to reconfigure it.
4. **Policy + mechanism:** mechanisms live in the kernel (`mmap`, `futex`, `epoll`), policy should be as configurable as possible (schedulers, cgroups, container runtime).

Two modes (on x86-64: ring 0 kernel, ring 3 user; ARM64: EL0/EL1) and a privilege instruction for entering the kernel (x86 `syscall`, ARM64 `svc`) are the core of it. A **trap** is a synchronous exception caused by the current instruction (syscall, page fault, divide by zero, invalid opcode); an **interrupt** is an asynchronous event from a device or timer. Both vector into kernel code with a saved register state.

---

## 2. Processes and threads

A **process** is an address space plus kernel state: a page table, open file descriptors, credentials, signal handlers, and one or more threads. A **thread** is a schedulable execution context: a program counter, stack pointer, registers, and kernel stack.

- **`fork()`** creates a new process by copying the parent's page table (pages are marked copy-on-write, so physical memory is shared until a write). **`execve()`** replaces the process image with a new program. **`posix_spawn`/`clone`** combine these efficiently; Linux `clone()` selects which resources (address space, file table, signal handlers) are shared, which is how threads, containers, and `fork` all use one syscall.
- **PCB / TCB:** kernel structures holding pid, page table pointer (`mm`), file table (`files`), signal state, credentials, scheduling info, registers, kernel stack, and state (`Running`, `Runnable`, `Blocked`, `Zombie`).
- **Context switch:** save current registers on its kernel stack, switch page table (`CR3` on x86), restore another thread's registers, return to user mode. A direct context switch is microseconds, but the real cost is cache/TLB pollution and scheduler bookkeeping.
- **Thread stacks and TLS:** each thread has a user stack and thread-local storage; the kernel stack is small (e.g. 16 KiB on Linux, often 8 KiB on embedded) and cannot be swapped, so deep kernel recursion overflows it.
- **Process creation in code:**

```rust
use std::process::Command;

let output = Command::new("rustc")
    .arg("--version")
    .output()?;
assert!(output.status.success());
println!("{}", String::from_utf8_lossy(&output.stdout));
```

Threads in Rust use the same OS threads (`std::thread::spawn`) unless you choose an async runtime or green threads. Understanding `pthread_create`, `clone(CLONE_VM | CLONE_THREAD | ...)`, and `futex` is what makes async runtimes legible.

---

## 3. System calls and the kernel boundary

A system call is a controlled function call into the kernel. The details are architecture- and OS-specific:

- **ABI:** the syscall number and up to six arguments are passed in registers (x86-64: `rax` number, args in `rdi/rsi/rdx/r10/r8/r9`; return in `rax`, errors encoded as negative `-errno`). Linux exposes a stable user ABI; on x86-64 the syscall table order can never change.
- **Wrapper libraries:** libc provides POSIX wrappers (`open`, `read`, `write`, `mmap`), handles errno, and hides architecture details. Rust's `std` calls libc (or direct syscalls on some targets; rustix/nix expose both). You can see the raw boundary with `strace -f ./program`.
- **Trap flow:** save user registers → dispatch via syscall table → copy arguments from user memory with validation (`copy_from_user`) → perform work → return value/error → `sysret`/`eret` back to user mode. Spectre/Meltdown mitigations added extra barriers to this path.
- **Fast paths:** `vDSO` (Linux) maps read-only kernel code for `clock_gettime`/`gettimeofday` into user space to avoid traps. `rseq` gives lock-free per-thread data. `io_uring` submits batches of I/O through shared ring buffers with fewer syscalls.
- **Sandboxing syscalls:** `seccomp-bpf` filters which syscalls a process may make (Docker/Chrome use it); `seccomp` user notification and Landlock restrict filesystem/network access. `ptrace` lets a tracer intercept syscalls for debuggers.

Key cost model: each syscall is ~100 ns–1 µs of overhead plus any copies; a context switch is a few µs; a page fault can be microseconds and may trigger I/O. Systems performance is largely about batching, avoiding copies, and avoiding faults.

---

## 4. Virtual memory

Virtual memory gives every process a private, contiguous-looking address space backed by arbitrary physical frames.

- **Page tables:** a radix tree (4–5 levels on x86-64, 3–4 on ARM64) mapping virtual page numbers to physical frame numbers plus permission bits (present, writable, user, executable, accessed, dirty, no-execute). Each process has its own top-level table; the kernel's mappings are shared.
- **TLB:** a small hardware cache of page-table translations. A miss walks the page table (or is filled by the OS page-table walk on ARM); TLB shootdowns after `munmap`/`mprotect` require IPIs to other cores and are expensive.
- **Page faults:** accessing an unmapped or permission-violating page traps to the kernel. The fault handler distinguishes:
  - *demand paging*: map a new zero page or read a page from a file/swap;
  - *copy-on-write*: a write to a shared `fork`/`mmap(MAP_PRIVATE)` page allocates a private copy;
  - *stack growth*: expand the stack VMA when the guard page is touched (if within limits);
  - *invalid access*: deliver SIGSEGV (or SIGBUS for file-backed I/O errors).
- **APIs:** `mmap` (anonymous or file-backed, shared or private), `munmap`, `mprotect`, `madvise` (huge pages, sequential, don't-need, page-out), `brk`. Rust's allocator uses `mmap` chunks. Shared libraries, file I/O through the page cache, and JIT code pages all ride on `mmap`.
- **Huge pages & THP:** 2 MiB/1 GiB pages cut TLB misses; transparent huge pages trade memory amplification and compaction stalls for fewer faults & TLB entries.
- **ASLR & KASLR** randomize base addresses; stack canaries, W^X (no simultaneous writable+executable pages), and guard pages complicate exploitation.
- **Memory overcommit:** the kernel can promise more virtual memory than physical+swap (`vm.overcommit_memory`); the OOM killer resolves exhaustion. `cgroup` memory limits make container OOM behavior local.

Kernel memory is not paged or swapped: it uses large contiguous allocations (`kmalloc`, vmalloc, buddy allocator, slab/SLUB caches) and must not fault in ways that re-enter the scheduler arbitrarily.

---

## 5. CPU scheduling

The scheduler picks which runnable thread gets a core next.

- **Goals:** fairness, low latency for interactive work, throughput, real-time deadlines, and power efficiency — which conflict. Linux's CFS (now EEVDF) tracks virtual runtime (`vruntime`) and always runs the leftmost task in a red-black tree, weighted by nice value. Real-time classes (`SCHED_FIFO`, `SCHED_RR`, deadline) preempt normal tasks.
- **Tick vs tickless:** periodic timer ticks drive accounting/preemption; tickless idle (nohz) stops ticks on idle CPUs to save power. Full dynticks can remove ticks from busy CPUs too.
- **Context switch triggers:** blocking syscalls (sleep/wait/futex), voluntary yield, preemption on timer expiration or wakeup of a higher-priority task.
- **Symmetric multiprocessing:** load balancing across cores, CPU affinity (`sched_setaffinity`, `taskset`), and NUMA awareness (local memory first). Moving a thread across cores loses cache locality.
- **MLFQ intuition:** multi-level feedback queues approximate shortest-job-first by demoting CPU-bound tasks and promoting interactive ones; you can implement it in a simulator (see OSTEP).
- **Real-time and priority inversion:** priority inheritance (futex PI, RT mutex) avoids a medium-priority task starving a high-priority one that waits on a lock held by a low-priority task. `sched_setscheduler` policies matter for robotics/audio latency.
- **Measurement:** `perf sched`, `ftrace`, `schedstat`, and `/proc/sched_debug` expose run-queue delays; `taskset` and `nice` verify behavior.

---

## 6. Synchronization and IPC

User threads need kernel help only when they cannot make progress on their own — **futexes** (fast userspace mutexes) encode that idea.

- **Futex:** a 32-bit user-space atomic word plus `futex_wait`/`futex_wake` syscalls. The uncontended path is a single atomic CAS in user space; contention sleeps in the kernel on a hash bucket keyed by address. Rust's `std::sync::Mutex` on Linux uses futex-based primitives, and `parking_lot` optimizes them further.
- **Spinlocks vs sleeping locks:** spinlocks burn CPU and are only appropriate for very short critical sections (especially in the kernel, with interrupts disabled); mutexes/rwlock/condvar block instead. Priority inheritance avoids inversion.
- **IPC mechanisms:**
  - *Pipes and FIFOs:* byte streams with bounded buffers; `write` blocks when full, `read` blocks when empty; `SIGPIPE` when all readers close.
  - *Unix domain sockets:* bidirectional streams, `SCM_RIGHTS` can pass file descriptors; used by systemd, D-Bus, X11, and many local services.
  - *Sockets:* TCP/UDP/QUIC over the network stack; `socketpair` is a common anonymous local channel.
  - *Shared memory:* `mmap(MAP_SHARED)` over a file or `memfd_create`; needs its own synchronization (futex/atomics/semaphores).
  - *Signals:* asynchronous notifications (`SIGINT`, `SIGTERM`, `SIGCHLD`); only async-signal-safe functions may run in handlers. `signalfd`/`pidfd` give pollable alternatives.
  - *Message queues, eventfd, timerfd, epoll:* event-loop building blocks for async runtimes.
- **Event loops:** `epoll` (Linux), `kqueue` (BSD/macOS), IOCP (Windows), and io_uring batch readiness/completion events for sockets and files. Tokio/mio are built on these; a readiness event still requires non-blocking `read`/`write` loops.

---

## 7. Filesystems and the VFS

Linux exposes everything as a file through the **virtual filesystem switch (VFS)** — regular files, directories, devices, pipes, sockets, and `/proc`/`/sys` pseudo-files all implement the same operations (`open`, `read`, `write`, `lseek`, `mmap`, `ioctl`).

- **Inodes and dentries:** an inode stores metadata + block pointers (or extent descriptors); a dentry maps a name in a directory to an inode. The **dentry cache** and **inode cache** make path lookup fast (`openat` walks components, honoring symlinks and mount points).
- **File descriptors:** per-process table of `struct file` references; `fork` duplicates the table but shares the open file description (including offset), while `dup` shares the description; `O_CLOEXEC` avoids leaking descriptors into children.
- **Page cache:** file contents are cached in physical memory as pages; reads hit the cache, writes dirty pages and the kernel flushes them via writeback (`fsync` forces a durable flush of data + metadata). Memory-mapped files share the same cache pages.
- **Filesystem families:**
  - *ext4:* extents, delayed allocation, journaling (`jbd2`), HTree directories. Reliable general-purpose default.
  - *XFS:* B-tree based, allocation groups, good for large files and parallel workloads; online shrink is unavailable.
  - *Btrfs / ZFS:* copy-on-write, checksums, snapshots, subvolumes, RAID; ZFS's ARC and transaction groups vs Btrfs's extent trees.
  - *FAT/exFAT:* simple cluster tables for removable media (no journaling, weak permissions).
  - *F2FS:* flash-friendly log-structured design for mobile.
  - *FUSE:* filesystem in userspace (sshfs, rclone, many object-storage mounts) — convenient but extra copies and context switches.
- **Crash consistency:** journaling (metadata or full data) and copy-on-write transactions avoid fsck after power loss; `fsync`/`fdatasync`, `O_DIRECT`, and `sync_file_range` let applications control durability vs performance.
- **Forensics / debugging:** `debugfs`, `stat`, `lsof`, `fuser`, `strace -e openat,read,write`, `/proc/<pid>/fd`. `mount --bind`, overlayfs (containers!), and `chroot` compose filesystem views.

---

## 8. I/O, interrupts, and device drivers

- **Programmed I/O vs interrupts vs DMA:** polling wastes CPU; interrupts notify asynchronously; DMA engines move data between device and memory while the CPU works. Modern high-throughput devices use queues of DMA descriptors (NVMe submission/completion queues, virtio).
- **Interrupt handling:** top half (hard IRQ) runs with interrupts masked and does minimal work; bottom half (softirq/tasklet/workqueue/threaded IRQ) defers processing. `request_irq`, IRQ affinity, and `irqbalance` distribute interrupts across cores.
- **Driver model:** Linux buses (`platform`, `pci`, `usb`, `i2c`, `spi`) match devices to drivers via IDs and device tree/ACPI; `probe`/`remove`; sysfs exposes device attributes; `/dev` nodes are created by devtmpfs/udev. `ioctl` carries device-specific commands.
- **Block layer:** requests are merged/scheduled (mq-deadline, BFQ, none for NVMe); I/O schedulers trade latency vs throughput; `O_DIRECT` bypasses the page cache for databases that manage their own cache.
- **Async I/O:** `epoll` for readiness, `io_uring` for completion-based submission of reads/writes/accept/connect with shared rings; it removes a syscall per operation and supports fixed buffers/files. `aio`/POSIX AIO is older and mostly for files.
- **Rust driver work:** `embedded-hal` traits model I2C/SPI/GPIO cleanly; in kernel space Rust-for-Linux supports platform drivers, file operations, and abstractions over locks/refcounts. User-space drivers (VFIO, SPDK, DPDK, io_uring) move device access out of the kernel for performance.

---

## 9. Isolation: containers, VMs, capabilities, and eBPF

- **Namespaces** virtualize global resources per process: PID, mount, network, IPC, UTS, user, cgroup, time. Unshare a namespace, mount a root filesystem, and you have the essence of a container; `pivot_root`/`chroot` complete the view.
- **cgroups v2** limit and account resources (CPU weight/quota, memory max, I/O weights, pids). Containers are cgroups + namespaces + capabilities + seccomp + a rootfs (plus image tooling).
- **Capabilities** split root's power into ~40 fine-grained bits (`CAP_NET_BIND_SERVICE`, `CAP_SYS_PTRACE`); setuid-root binaries should drop capabilities via `prctl`/file capabilities. `no_new_privs` and seccomp complete the sandbox.
- **VMs and hypervisors:** type 1 (KVM, Xen, Hyper-V) run guests directly on hardware virtualization extensions (VT-x/AMD-V); type 2 run on a host OS. Containers share a kernel so they are not a security boundary equivalent to a hypervisor; gVisor and Kata Containers try to bridge the gap. Firecracker microVMs are used for serverless isolation.
- **eBPF:** sandboxed bytecode in the kernel attached to kprobes, tracepoints, XDP, cgroups, or sockets; verifier checks memory safety and bounded loops; maps exchange data with user space. Used for tracing (bpftrace), networking (Cilium), and security (Falco). It is programmable kernel observability without writing kernel modules.
- **Linux security modules:** SELinux/AppArmor mandatory access control, Landlock unprivileged sandboxing, audit subsystem.

---

## 10. Writing an OS in Rust and the frontier

Building a small OS teaches more than reading about one. The canonical path is Philipp Oppermann's *Writing an OS in Rust*: `no_std` + `no_main`, a custom panic handler, bootloader, VGA/text or framebuffer output, GDT/IDT, exception and interrupt handlers, paging, a heap allocator, cooperative async tasks, and a simple filesystem.

Rust-specific considerations:

- **`#![no_std]`** removes `std`; you implement `panic_handler`, `global_allocator`, and `eh_personality` (or abort on panic). `alloc` still gives you `Vec`, `Box`, `String` via `extern crate alloc`.
- **Unsafe at the boundary:** privileged instructions (`hlt`, `in`/`out`, `lgdt`, `lidt`), MMIO registers (use `read_volatile`/`write_volatile` or `vcell`/`volatile` crate), and page-table manipulation all require `unsafe`. Encode invariants in types and keep unsafe blocks tiny and documented.
- **Interrupt safety:** data shared between interrupt handlers and normal code needs interrupt-disabled critical sections (`interrupt::free`) or proper locks; a plain `Mutex` alone is not enough on single-core embedded unless interrupts are masked.
- **Existing projects:** Redox (microkernel Unix-like OS in Rust), Theseus (intralingual OS), `rust-osdev` crates (`bootloader`, `x86_64`, `uefi`), Linux's Rust abstractions, and teaching kernels like `blog_os`, `os-tutorial`, `xv6-riscv`, and `MIT 6.1810` labs.

Frontier topics: io_uring networking, user-space networking, memory safety in kernels, formal verification of OS components (seL4), unikernels, Rust async in embedded/firmware, and confidential computing (SEV/TDX enclaves).

---

## 11. Labs and project ladder

1. **Shell utilities:** implement `cat`, `wc`, `cp`, `ls` on top of raw syscalls (`nix`/`rustix`), handling partial reads/writes and errors.
2. **Mini shell:** `fork`, `execvp`, pipes, redirection, job control, `waitpid`, signal handling.
3. **Thread pool + channels:** build a work-stealing or `Condvar`-based pool; measure context switches with `perf stat`.
4. **Memory explorer:** parse `/proc/self/maps`, `mmap` a file, measure page faults with `getrusage`, force COW copy-on-write.
5. **FUSE filesystem:** a read-only passthrough or in-memory filesystem (`fuser` crate); implement `getattr`, `readdir`, `read`.
6. **`blog_os`-style kernel:** boot in QEMU with serial output, IDT exceptions, timer interrupts, paging, heap allocator.
7. **Tiny scheduler simulator:** MLFQ/CFS-like scheduler on synthetic workloads; measure average turnaround and response time.
8. **Container from scratch:** namespaces + pivot_root + cgroups with `nix`, ~150 lines of Rust.
9. **eBPF tracer:** count syscalls per process with `aya`/`libbpf-rs`.

---

## 12. Common pitfalls and glossary

- **Blocking in async context:** calling a synchronous syscall from an event loop stalls every task; use `spawn_blocking` or async I/O.
- **Signal-handler safety:** only async-signal-safe functions; set a flag/eventfd instead of allocating/logging.
- **Ignoring `EINTR` and partial reads/writes:** always loop until the requested bytes are transferred or EOF/error.
- **Descriptor leaks:** `O_CLOEXEC` everywhere; close explicitly in long-running processes.
- **TLB/cache myths:** measure before optimizing; `perf` reveals where time actually goes.
- **Memory barriers in userspace:** use atomics with explicit `Ordering`; mixing atomics with plain reads is a data race in Rust.

Glossary: **CFS/EEVDF** (Linux fair scheduler), **COW** (copy-on-write), **DMA** (direct memory access), **futex** (fast userspace mutex), **IRQ** (interrupt request), **MMU** (memory management unit), **NUMA** (non-uniform memory access), **TLB** (translation lookaside buffer), **VFS** (virtual filesystem switch), **VMA** (virtual memory area), **XDP** (eXpress Data Path), **PID/TCB/PCB** (process/thread control structures).

Further reading: *Operating Systems: Three Easy Pieces* (free), *OSTEP* projects, *xv6: a simple, Unix-like teaching operating system*, *The Linux Programming Interface* (Kerrisk), *Linux Kernel Development* (Love), *What Every Programmer Should Know About Memory* (Drepper), `man 2` pages, LWN articles, and the *Writing an OS in Rust* series. Direct links are in the curated [Reference Library](../../RUST_REFERENCES.md).
