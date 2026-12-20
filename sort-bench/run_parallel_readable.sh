#!/usr/bin/env bash
# Build and run the human-readable C parallel bubble vs merge sort benchmark.
# Usage: ./run_parallel_readable.sh [N] [threads]
set -euo pipefail
cd "$(dirname "$0")"

N="${1:-1000000}"
THREADS="${2:-$(nproc)}"

gcc -O3 -march=native -funroll-loops -pthread -Wall -Wextra -o sort_parallel_readable sort_parallel_readable.c
if [ ! -f numbers.bin ] || [ "$(stat -c %s numbers.bin)" -ne $((N * 4)) ]; then
    python3 generate.py -n "$N" -o numbers.bin
fi
./sort_parallel_readable numbers.bin "$THREADS"
