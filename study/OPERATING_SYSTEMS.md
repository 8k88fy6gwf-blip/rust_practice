# Operating Systems Internals — Active Recall Q&A Bank

Processes, syscalls, virtual memory, scheduling, synchronization, filesystems, I/O, containers, and Rust OS work. Use with primer 24.

<details><summary>What are the core responsibilities of an operating system kernel, and how does user/kernel mode enforce them?</summary>
The kernel multiplexes CPU, memory, and devices across processes, abstracts hardware behind uniform interfaces (files, sockets, processes), and enforces protection. User code runs in an unprivileged mode (ring 3 on x86, EL0 on ARM) with only its mapped memory accessible; the kernel runs privileged and is the only code that can reconfigure the MMU, handle interrupts, or issue privileged instructions. Control transfers to the kernel through traps (synchronous syscalls/exceptions/page faults) and asynchronous hardware interrupts.
</details>

<details><summary>What is the difference between a process and a thread?</summary>
A process owns an address space, open file descriptors, credentials, signal handlers, and at least one thread; it is the unit of resource ownership and isolation. A thread is a schedulable execution context within a process with its own registers, stack, and TLS, sharing the address space and file table with sibling threads. Linux implements both with `clone`, choosing which resources to share; each thread also has a small kernel stack.
</details>

<details><summary>How do fork, execve, and clone differ, and what does copy-on-write do during fork?</summary>
`fork` creates a child process duplicating the parent's page tables with copy-on-write, so pages are shared read-only until either side writes and triggers a private copy. `execve` replaces the process's current program image with a new executable (loading segments, resetting signal handlers, preserving descriptors without `O_CLOEXEC`). Linux `clone` takes flags selecting shared resources: `CLONE_VM` gives threads, `CLONE_FILES` shares descriptors, and container runtimes combine namespaces with clone.
</details>

<details><summary>What happens during a context switch, and why is it more expensive than the register save/restore?</summary>
On a context switch the kernel saves the current thread's registers on its kernel stack, records scheduler state, switches page-table root (e.g. CR3), optionally switches kernel stacks, and restores another thread's registers before returning to user mode. The direct register/memory cost is small (microseconds), but running on a different thread cools CPU caches, pollutes TLB entries, and disturbs branch predictors, which is why excessive wakeups hurt throughput.
</details>

<details><summary>Describe the system-call ABI on x86-64 Linux and the trap/sysret path.</summary>
The syscall number goes in `rax` and up to six arguments in `rdi, rsi, rdx, r10, r8, r9`; the kernel returns a result in `rax` with errors encoded as negative errno values. The `syscall` instruction saves the return address, switches to the kernel stack via MSRs, and jumps to the entry point, which saves user registers, bounds-checks arguments, and indexes the syscall table. On return it restores registers and uses `sysret`. Wrapper libraries (libc) expose POSIX functions and translate errors; `strace` shows the raw boundary.
</details>

<details><summary>What are vDSO, io_uring, and seccomp used for?</summary>
vDSO maps read-only kernel code into user space so calls like `clock_gettime` execute without a syscall trap. io_uring submits and completes batches of I/O through shared ring buffers with the kernel, amortizing syscall overhead for files, sockets, and timeouts. seccomp-bpf installs a filter on which syscalls a process may use (with argument filtering), forming a core sandboxing layer in containers and browsers; `seccomp` user notification and Landlock extend filtering to decisions and filesystem access.
</details>

<details><summary>Explain virtual memory: page tables, the TLB, and what a page-table entry contains.</summary>
Each process has a radix-tree page table mapping virtual pages to physical frames with permission bits (present, writable, user, executable, accessed, dirty, no-execute). The MMU walks the table on a TLB miss and caches the translation in the TLB. Switching address spaces swaps the table root, and the kernel's mappings are shared. TLB shootdowns after unmap/protect changes must IPI other cores, which makes changes to page tables expensive.
</details>

<details><summary>What kinds of page faults exist, and how do demand paging and copy-on-write work?</summary>
A page fault traps to the kernel when a virtual page is unmapped or its permissions are violated. Demand paging maps a page on first touch, either zero-filled (anonymous) or loaded from a file/swap. Copy-on-write faults occur when write protection breaks sharing after `fork` or a private file mapping; the kernel allocates a private copy and makes the page writable. Stack growth maps pages past a guard page within limits; illegal accesses deliver SIGSEGV/SIGBUS. Minor faults need no I/O, major faults fetch from disk.
</details>

<details><summary>What is mmap, and when are MAP_SHARED and MAP_PRIVATE used?</summary>
`mmap` maps a file or anonymous memory region into the process address space, returning a pointer to a virtual memory area (VMA). `MAP_PRIVATE` creates copy-on-write private pages (a process's own view; modifications not written back), while `MAP_SHARED` updates the underlying file/page cache so changes are visible to other mappings and persist on flush. `mprotect` changes permissions, `madvise` hints the kernel, and `munmap` removes mappings. Allocators, shared libraries, JIT code pages, and file I/O via the page cache all use mmap.
</details>

<details><summary>Why do huge pages help, and what is transparent huge pages (THP)?</summary>
Large pages (2 MiB or 1 GiB on x86-64) cover more memory per TLB entry, dramatically reducing TLB misses for large working sets and speeding page-table walks; they also cut fault counts. Transparent huge pages let the kernel promote regular anonymous pages to huge pages automatically, trading memory amplification and compaction/khugepaged overhead for fewer faults; databases sometimes disable or control THP to avoid latency spikes.
</details>

<details><summary>Compare Linux's fair scheduler (CFS/EEVDF), multi-level feedback queues, and real-time scheduling.</summary>
CFS/EEVDF tracks each task's virtual runtime weighted by nice value in a red-black tree and always runs the leftmost task, approximating fair CPU share while favoring latency-sensitive tasks that sleep. MLFQ approximates shortest-job-first by demoting CPU-bound tasks across priority queues and periodically boosting interactive tasks. Real-time classes (`SCHED_FIFO`, `SCHED_RR`, deadline) preempt normal tasks to meet latency guarantees. Priority inversion (a low-priority lock holder blocking a high-priority waiter) is fixed with priority inheritance (e.g. PI futexes).
</details>

<details><summary>What is a futex and how does it make uncontended locks cheap?</summary>
A futex is a 32-bit user-space atomic word paired with `futex_wait`/`futex_wake` syscalls. A lock's fast path is a single atomic compare-exchange in user space with no syscall; only on contention does a thread set the futex state and sleep in the kernel on a hash bucket keyed by address. Unlock wakes waiters only if the state indicates contention, avoiding syscalls on the uncontended path. Rust's std mutex/condvar and `parking_lot` build on futexes.
</details>

<details><summary>List the main inter-process communication mechanisms and a characteristic of each.</summary>
Pipes/FIFOs are bounded byte streams where writes block when full and reads block when empty. Unix domain sockets are bidirectional, support credential passing (`SCM_RIGHTS` file descriptors), and are used by system services. TCP/UDP/QUIC sockets communicate across hosts. Shared memory via `mmap(MAP_SHARED)` or `memfd_create` is fastest but needs separate synchronization plus careful lifetime management. Signals are asynchronous notifications restricted to async-signal-safe handlers; `eventfd`, `timerfd`, and message queues integrate with event loops.
</details>

<details><summary>How do epoll, kqueue, and io_uring differ in how async I/O is driven?</summary>
`epoll` (Linux) and `kqueue` (BSD/macOS) are readiness-based: the application asks which fds are readable/writable and then performs non-blocking syscalls itself. io_uring is completion-based: the application submits operations (read/write/accept/connect/timeout) into shared SQ/CQ rings and receives completions, batching many operations per syscall and supporting registered buffers/files. IOCP on Windows is also completion-based. Tokio/mio wrap readiness APIs; a readiness notification still requires a non-blocking read/write loop.
</details>

<details><summary>What does the VFS provide, and what are inodes, dentries, and the page cache?</summary>
The virtual filesystem switch presents one interface (`open`, `read`, `write`, `mmap`, `ioctl`, …) over many filesystem implementations and object types (files, directories, devices, sockets, `/proc`, `/sys`). Inodes store file metadata and block/extent mappings; dentries map directory names to inodes and are cached with negative entries for missing names. The page cache stores file data in physical pages shared by read/write and mmap; writeback flushes dirty pages, and `fsync` enforces durability of data and metadata.
</details>

<details><summary>How do journaling and copy-on-write filesystems keep data consistent across crashes?</summary>
Journaling filesystems (ext4 with jbd2, XFS, NTFS) write metadata (or data) changes to an append-only journal before committing them in place; after a crash the filesystem replays committed transactions or discards incomplete ones, avoiding full fsck. Copy-on-write filesystems (Btrfs, ZFS) never overwrite live data: they write new blocks and atomically switch the tree root, with checksums and transaction groups providing consistency and snapshots. Both rely on ordered writes and flushes (cache barriers) to respect dependencies.
</details>

<details><summary>How does the kernel handle interrupts and DMA? What is top-half/bottom-half splitting?</summary>
Devices signal events with hardware interrupts that vector into the kernel; the hard-IRQ handler (top half) runs with interrupts masked and does minimal work such as acknowledging the device and scheduling deferred processing. Bottom halves (softirqs, tasklets, threaded IRQs, workqueues) do the rest without blocking other interrupts. DMA engines transfer data directly between device and memory (e.g. NVMe queues, virtio) while the CPU continues working, then interrupt or post a completion queue entry. io_uring and high-performance drivers build on this model.
</details>

<details><summary>How do containers isolate processes, and how do namespaces, cgroups, and capabilities differ?</summary>
Namespaces virtualize views of global resources per process: PID, mount, network, IPC, UTS, user, cgroup, and time. cgroups v2 limit and account resource usage (CPU weight/quota, memory max, I/O, pids). Capabilities split root privileges into granular bits; seccomp filters syscalls, and `no_new_privs` blocks setuid escalation. A container is a process with namespaces + cgroups + capabilities/seccomp + a root filesystem; it shares the host kernel, so its security boundary is weaker than a hypervisor's microVM (gVisor/Kata/Firecracker bridge this).
</details>

<details><summary>What is eBPF, and what guarantees make it safe to run inside the kernel?</summary>
eBPF is a restricted bytecode executed inside the kernel, attached to hooks such as kprobes, tracepoints, XDP, socket filters, and cgroup programs. Before loading, the verifier checks the program is memory-safe, terminates (bounded loops), and accesses only allowed fields/helpers; maps provide shared data and ring buffers pass events to user space. It enables programmable tracing, networking, and security without writing kernel modules. Tooling includes `bpftrace`, libbpf, `aya` (Rust), Cilium, and Falco.
</details>

<details><summary>What does writing an OS in Rust require (#![no_std]) and how are unsafe MMIO/interrupts handled?</summary>
`#![no_std]` removes std, so the kernel provides a panic handler, a global allocator (to use `alloc` types), and no libc startup; a bootloader loads the kernel and sets up a stack. Privileged instructions (lgdt/lidt/hlt/in/out), page-table edits, and MMIO register accesses require `unsafe` and volatile reads/writes. Interrupt handlers and normal code sharing state need interrupt-disabled critical sections (`interrupt::free`) or spinlocks with IRQ masking, and every unsafe block should document its invariants. Rust is used in teaching kernels (`blog_os`), Redox, Theseus, and Linux's Rust abstractions.
</details>
