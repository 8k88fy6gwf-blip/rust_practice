//! Clean, readable parallel bubble-sort vs merge-sort benchmark (ARM64).
//!
//! Same job and CLI as sort_parallel.c / sort_parallel.rs, but simplified:
//!   - scoped std threads instead of a persistent work pool
//!   - plain Vec scratch buffers instead of mmap/tuning
//!   - a small, self-contained NEON bubble kernel (P=8 streams, 2 fused cycles)
//!   - a straightforward branchless bottom-up merge sort
//!
//! Build: rustc --edition 2021 -C opt-level=3 -C target-cpu=native \
//!        -C codegen-units=1 -C panic=abort -o sort_parallel_simple_rs sort_parallel_simple.rs
//! Usage: ./sort_parallel_simple_rs [numbers.bin] [threads]

use std::arch::aarch64::*;
use std::time::Instant;

// =====================================================================
// 1. Bubble sort: odd-even transposition over P=8 NEON streams
// =====================================================================

const P: usize = 8; // interleaved streams
const FUSED_CYCLES: usize = 2;

#[inline(always)]
unsafe fn bubble_step(
    ev: &mut [[int32x4_t; 8]; 2],
    hp: &mut [int32x4_t; 3],
    base: *mut i32,
    load_block: usize,
    store_block: usize,
    do_store: bool,
    vmin: int32x4_t,
) {
    // A block holds 4 SIMD groups x 8 streams = 32 elements, laid out as
    // [stream0 lanes0..3][stream1 lanes0..3]...[stream7 lanes0..3].
    let mut inp = [vmin; 8];
    for p in 0..P {
        inp[p] = vld1q_s32(base.add((load_block * P + p) * 4));
    }

    // Even phase: compare-exchange stream pairs (0,1),(2,3),(4,5),(6,7).
    let mut new0 = [vmin; 8];
    for q in 0..4 {
        new0[2 * q] = vminq_s32(inp[2 * q], inp[2 * q + 1]);
        new0[2 * q + 1] = vmaxq_s32(inp[2 * q], inp[2 * q + 1]);
    }
    let mut b = ev[0];
    ev[0] = new0;
    let mut ne = new0[0];

    // Two fused odd-even cycles (software-pipelined across blocks).
    for c in 1..=FUSED_CYCLES {
        let mut cc = [vmin; 8];
        for q in [1usize, 3, 5] {
            cc[q] = vminq_s32(b[q], b[q + 1]);
            cc[q + 1] = vmaxq_s32(b[q], b[q + 1]);
        }
        let shl = vextq_s32::<1>(b[0], ne); // carry across groups
        cc[7] = vminq_s32(b[7], shl);
        let h0 = vmaxq_s32(b[7], shl);

        if c < FUSED_CYCLES {
            let ec = vextq_s32::<3>(hp[c], h0); // carry across blocks
            hp[c] = h0;
            let mut nb = [vmin; 8];
            nb[0] = vminq_s32(ec, cc[1]);
            nb[1] = vmaxq_s32(ec, cc[1]);
            for q in [2usize, 4, 6] {
                nb[q] = vminq_s32(cc[q], cc[q + 1]);
                nb[q + 1] = vmaxq_s32(cc[q], cc[q + 1]);
            }
            let prev = ev[c];
            ev[c] = nb;
            b = prev;
            ne = nb[0];
        } else {
            let out0 = vextq_s32::<3>(hp[2], h0);
            hp[2] = h0;
            if do_store {
                for p in 1..8 {
                    vst1q_s32(base.add((store_block * P + p) * 4), cc[p]);
                }
                vst1q_s32(base.add(store_block * P * 4), out0);
            }
        }
    }
}

#[inline(never)]
unsafe fn bubble_kernel(base: *mut i32, blocks: usize, passes: i64) {
    let vmin = vdupq_n_s32(i32::MIN);
    for _ in 0..passes {
        let mut ev = [[vmin; 8]; 2];
        let mut hp = [vmin; 3];
        for n in 0..2 {
            bubble_step(&mut ev, &mut hp, base, n, 0, false, vmin);
        }
        for i in 0..blocks {
            bubble_step(&mut ev, &mut hp, base, i + 2, i, true, vmin);
        }
    }
}

/// Sort one chunk with odd-even transposition, using the 8-stream layout.
fn bubble_chunk(chunk: &mut [i32]) {
    let len = chunk.len();
    if len < 2 {
        return;
    }
    let groups = ((len + P - 1) / P).max(4);
    let blocks = (groups + 3) / 4;
    let need = (blocks + FUSED_CYCLES + 4) * P * 4 + 16;
    // INT32_MAX padding acts as inert sentinels at the tail.
    let mut scratch = vec![i32::MAX; need];
    let raw = scratch.as_mut_ptr();
    let offset = (64 - (raw as usize & 63)) / 4 % 16;
    let base = unsafe { raw.add(offset) };

    // Pack rows (positions in a chunk) into stream-major vectors.
    let mut pos = 0;
    let mut v = 0;
    while v < blocks && pos < len {
        let blk = v * 32;
        for l in 0..4 {
            let bp = blk + l * P;
            if bp >= len {
                break;
            }
            for p in 0..P {
                let q = bp + p;
                if q < len {
                    unsafe {
                        *base.add(blk + p * 4 + l) = chunk[q];
                    }
                }
            }
            pos = bp + P;
        }
        v += 1;
    }

    // n elements sort in at most n phases = ceil(n/2) even+odd cycles.
    let cycles = (len + 1) / 2;
    let passes = ((cycles + FUSED_CYCLES - 1) / FUSED_CYCLES).max(1) as i64;
    unsafe {
        bubble_kernel(base, blocks, passes);
    }

    // Unpack back to natural order.
    for v in 0..blocks {
        let vbase = v * 32;
        if vbase >= len {
            break;
        }
        for l in 0..4 {
            let bp = vbase + l * P;
            if bp >= len {
                break;
            }
            for p in 0..P {
                let q = bp + p;
                if q < len {
                    chunk[q] = unsafe { *base.add(vbase + p * 4 + l) };
                }
            }
        }
    }
}

// =====================================================================
// 2. Merge sort: simple branchless bottom-up merge + chunk parallelism
// =====================================================================

fn insertion_sort(a: &mut [i32]) {
    for i in 1..a.len() {
        let v = a[i];
        let mut j = i;
        while j > 0 && a[j - 1] > v {
            a[j] = a[j - 1];
            j -= 1;
        }
        a[j] = v;
    }
}

/// Branchless merge of two sorted slices into `out`.
fn merge_into(left: &[i32], right: &[i32], out: &mut [i32]) {
    let (lp, rp, op) = (left.as_ptr(), right.as_ptr(), out.as_mut_ptr());
    let (mut i, mut j, mut k) = (0usize, 0usize, 0usize);
    while i < left.len() && j < right.len() {
        let take_left = unsafe { (*lp.add(i) <= *rp.add(j)) as usize };
        unsafe {
            *op.add(k) = if take_left != 0 { *lp.add(i) } else { *rp.add(j) };
        }
        i += take_left;
        j += 1 - take_left;
        k += 1;
    }
    while i < left.len() {
        unsafe { *op.add(k) = *lp.add(i); }
        i += 1;
        k += 1;
    }
    while j < right.len() {
        unsafe { *op.add(k) = *rp.add(j); }
        j += 1;
        k += 1;
    }
}

/// One bottom-up merge level of fixed width.
fn merge_level(src: &[i32], dst: &mut [i32], width: usize) {
    let n = src.len();
    let mut left = 0;
    while left < n {
        let mid = (left + width).min(n);
        let right = (left + 2 * width).min(n);
        if mid >= right {
            dst[left..right].copy_from_slice(&src[left..right]);
        } else {
            merge_into(&src[left..mid], &src[mid..right], &mut dst[left..right]);
        }
        left += 2 * width;
    }
}

/// Sequential bottom-up merge sort (ping-pong, branchless merges).
fn merge_sort_slice(a: &mut [i32]) {
    let n = a.len();
    if n < 2 {
        return;
    }
    const RUN: usize = 32;
    for r in a.chunks_mut(RUN) {
        insertion_sort(r);
    }
    let mut buf = vec![0i32; n];
    let mut in_a = true;
    let mut width = RUN;
    while width < n {
        if in_a {
            merge_level(&*a, &mut buf, width);
        } else {
            merge_level(&buf, &mut *a, width);
        }
        in_a = !in_a;
        width *= 2;
    }
    if !in_a {
        a.copy_from_slice(&buf);
    }
}

/// Merge neighboring sorted runs pairwise until one run remains.
fn merge_all_runs(a: &mut [i32], mut bounds: Vec<usize>) {
    let n = a.len();
    let mut tmp = vec![0i32; n];
    let mut in_a = true;
    while bounds.len() > 2 {
        let k = bounds.len() - 1;
        let pairs = k / 2;
        let mut next_bounds = Vec::with_capacity(pairs + 2);
        next_bounds.push(bounds[0]);
        for j in 0..pairs {
            next_bounds.push(bounds[2 * j + 2]);
        }
        if k % 2 == 1 {
            next_bounds.push(bounds[k]);
        }
        if in_a {
            merge_run_pairs(&*a, &mut tmp, &bounds);
        } else {
            merge_run_pairs(&tmp, &mut *a, &bounds);
        }
        in_a = !in_a;
        bounds = next_bounds;
    }
    if !in_a {
        a.copy_from_slice(&tmp);
    }
}

fn merge_run_pairs(src: &[i32], dst: &mut [i32], bounds: &[usize]) {
    let k = bounds.len() - 1;
    for j in 0..k / 2 {
        let lo = bounds[2 * j];
        let mid = bounds[2 * j + 1];
        let hi = bounds[2 * j + 2];
        merge_into(&src[lo..mid], &src[mid..hi], &mut dst[lo..hi]);
    }
    if k % 2 == 1 {
        let lo = bounds[k - 1];
        let hi = bounds[k];
        dst[lo..hi].copy_from_slice(&src[lo..hi]);
    }
}

/// Split `a` into `t` balanced chunks and run `f` on each in its own thread.
fn run_on_chunks<F: Fn(&mut [i32]) + Sync>(a: &mut [i32], t: usize, f: F) -> Vec<usize> {
    let n = a.len();
    let t = t.max(1).min(n);
    let mut chunks = Vec::with_capacity(t);
    let mut bounds = Vec::with_capacity(t + 1);
    bounds.push(0);
    let mut rest = a;
    for i in 0..t {
        let parts_left = t - i;
        let take = (rest.len() + parts_left - 1) / parts_left;
        let (head, tail) = rest.split_at_mut(take);
        bounds.push(bounds[bounds.len() - 1] + take);
        chunks.push(head);
        rest = tail;
    }
    let _ = n;
    std::thread::scope(|scope| {
        for c in chunks {
            let f = &f;
            scope.spawn(move || f(c));
        }
    });
    bounds
}

fn merge_sort_parallel(a: &mut [i32], threads: usize) {
    if a.len() < 2 {
        return;
    }
    let bounds = run_on_chunks(a, threads, merge_sort_slice);
    merge_all_runs(a, bounds);
}

// =====================================================================
// 3. Parallel bubble sort
// =====================================================================

fn bubble_sort_parallel(a: &mut [i32], threads: usize) {
    if a.len() < 2 {
        return;
    }
    let bounds = run_on_chunks(a, threads, bubble_chunk);
    merge_all_runs(a, bounds);
}

// =====================================================================
// 4. File I/O, timing and report
// =====================================================================

fn read_file(path: &str) -> Vec<i32> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot open {}: {}", path, e);
            std::process::exit(1);
        }
    };
    if bytes.len() % 4 != 0 {
        eprintln!("{} is not a file of int32 values (size {})", path, bytes.len());
        std::process::exit(1);
    }
    bytes
        .chunks_exact(4)
        .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect()
}

fn is_sorted(a: &[i32]) -> bool {
    a.windows(2).all(|w| w[0] <= w[1])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map(String::as_str).unwrap_or("numbers.bin");
    let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let threads = args
        .get(2)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(cpus)
        .clamp(1, 64);

    let original = read_file(path);
    let n = original.len();
    println!("Loaded {} numbers from {}, using {} threads ({} CPUs visible)", n, path, threads, cpus);

    let mut merge_copy = original.clone();
    let mut bubble_copy = original.clone();

    let t0 = Instant::now();
    merge_sort_parallel(&mut merge_copy, threads);
    let t_merge = t0.elapsed().as_secs_f64();
    let ok_merge = is_sorted(&merge_copy);
    println!(
        "Parallel merge sort  ({} threads): {:10.3} s ({:.3} ms)  [{}]",
        threads, t_merge, t_merge * 1e3,
        if ok_merge { "sorted OK" } else { "NOT SORTED" }
    );

    let t0 = Instant::now();
    bubble_sort_parallel(&mut bubble_copy, threads);
    let t_bubble = t0.elapsed().as_secs_f64();
    let ok_bubble = is_sorted(&bubble_copy);
    println!(
        "Parallel bubble sort ({} threads): {:10.3} s ({:.3} ms)  [{}]",
        threads, t_bubble, t_bubble * 1e3,
        if ok_bubble { "sorted OK" } else { "NOT SORTED" }
    );

    let same = n == 0 || merge_copy == bubble_copy;
    println!();
    println!("Summary for {} numbers (threads: {})", n, threads);
    println!("  Bubble sort: {:10.3} s ({:.3} ms)  [{}]", t_bubble, t_bubble * 1e3,
             if ok_bubble { "sorted OK" } else { "NOT SORTED" });
    println!("  Merge sort:  {:10.3} s ({:.3} ms)  [{}]", t_merge, t_merge * 1e3,
             if ok_merge { "sorted OK" } else { "NOT SORTED" });
    println!("  Outputs match: {}", if same { "yes" } else { "NO" });
    if t_merge > 0.0 && t_bubble > 0.0 {
        println!("  Merge sort is {:.0}x faster", t_bubble / t_merge);
    }
    std::process::exit(if ok_bubble && ok_merge && same { 0 } else { 1 });
}
