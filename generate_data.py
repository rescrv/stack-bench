#!/usr/bin/env python3
import argparse
import json
import random
import signal
import sys
from typing import List


def parity_op(a: int, b: int) -> str:
    return "[E]" if (a + b) % 2 == 0 else "[O]"


def postfix_tokens(numbers: List[int]) -> List[str]:
    if len(numbers) < 2:
        raise ValueError("need at least two numbers")

    out = [str(numbers[0])]
    running = numbers[0]
    for n in numbers[1:]:
        out.append(str(n))
        out.append(parity_op(running, n))
        running += n
    return out


def prefix_tokens(numbers: List[int]) -> List[str]:
    if len(numbers) < 2:
        raise ValueError("need at least two numbers")

    running = numbers[0]
    ops: List[str] = []
    for n in numbers[1:]:
        ops.append(parity_op(running, n))
        running += n
    return list(reversed(ops)) + [str(n) for n in numbers]


def generate_numbers(rng: random.Random, min_len: int, max_len: int, min_value: int, max_value: int) -> List[int]:
    size = rng.randint(min_len, max_len)
    return [rng.randint(min_value, max_value) for _ in range(size)]


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Generate JSONL records with numbers, postfix tokens, and prefix tokens until stdout closes."
    )
    parser.add_argument("--min-len", type=int, default=2, help="minimum list length (>= 2)")
    parser.add_argument("--max-len", type=int, default=12, help="maximum list length")
    parser.add_argument("--min-value", type=int, default=0, help="minimum number value")
    parser.add_argument("--max-value", type=int, default=99, help="maximum number value")
    parser.add_argument("--seed", type=int, default=None, help="random seed")
    args = parser.parse_args()

    if args.min_len < 2:
        parser.error("--min-len must be >= 2")
    if args.max_len < args.min_len:
        parser.error("--max-len must be >= --min-len")
    if args.max_value < args.min_value:
        parser.error("--max-value must be >= --min-value")

    rng = random.Random(args.seed)
    if hasattr(signal, "SIGPIPE"):
        signal.signal(signal.SIGPIPE, signal.SIG_DFL)

    try:
        while True:
            numbers = generate_numbers(
                rng,
                min_len=args.min_len,
                max_len=args.max_len,
                min_value=args.min_value,
                max_value=args.max_value,
            )
            record = {
                "numbers": numbers,
                "postfix": postfix_tokens(numbers),
                "prefix": prefix_tokens(numbers),
            }
            sys.stdout.write(json.dumps(record, separators=(",", ":")) + "\n")
            sys.stdout.flush()
    except BrokenPipeError:
        return 0


if __name__ == "__main__":
    raise SystemExit(main())
