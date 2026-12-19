#!/usr/bin/env bash
# Build and run the clean/simple Rust parallel bubble-vs-merge benchmark.
# Usage: ./run_parallel_simple_rs.sh [N] [threads]
set -euo pipefail
cd "$(dirname "$0")"

N="${1:-1000000}"
THREADS="${2:-$(nproc)}"

rustc --edition 2021 -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
      -o sort_parallel_simple_rs sort_parallel_simple.rs
if [ ! -f numbers.bin ] || [ "$(stat -c %s numbers.bin)" -ne $((N * 4)) ]; then
    python3 generate.py -n "$N" -o numbers.bin
fi
./sort_parallel_simple_rs numbers.bin "$THREADS"
