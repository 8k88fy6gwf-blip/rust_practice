#!/usr/bin/env python3
"""Generate N random 32-bit integers and write them to a binary file."""

import argparse
import array
import random
import sys


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate random int32 numbers for the C sorter.")
    parser.add_argument("-n", "--count", type=int, default=1_000_000, help="how many numbers (default: 1,000,000)")
    parser.add_argument("-o", "--output", default="numbers.bin", help="output file (default: numbers.bin)")
    parser.add_argument("--seed", type=int, default=None, help="random seed for reproducible data")
    parser.add_argument("--max", type=int, default=2_147_483_647, help="exclusive upper bound of values")
    args = parser.parse_args()

    if args.count < 0:
        sys.exit("count must be >= 0")
    if args.max <= 0 or args.max > 2_147_483_647:
        sys.exit("max must be between 1 and 2147483647")

    rng = random.Random(args.seed)
    numbers = array.array("i", (rng.randrange(args.max) for _ in range(args.count)))

    if sys.byteorder != "little":
        numbers.byteswap()

    with open(args.output, "wb") as f:
        numbers.tofile(f)

    print(f"Wrote {args.count:,} random integers ({args.count * 4:,} bytes) to {args.output}")


if __name__ == "__main__":
    main()
