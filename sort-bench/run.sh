#!/usr/bin/env bash
# Generate 1,000,000 random numbers and benchmark bubble vs merge sort.
set -euo pipefail
cd "$(dirname "$0")"

N="${1:-1000000}"

gcc -O2 -Wall -Wextra -o sort sort.c
python3 generate.py -n "$N" -o numbers.bin
./sort numbers.bin
