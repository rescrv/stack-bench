#!/usr/bin/env python3
"""Generate confusion matrices for postfix vs prefix outcomes."""

import json
import sys
from pathlib import Path


def load_jsonl(filepath: Path) -> list[dict]:
    """Load all records from a JSONL file."""
    records = []
    with open(filepath) as f:
        for line in f:
            if line.strip():
                records.append(json.loads(line))
    return records


def compute_confusion_matrix(records: list[dict]) -> dict:
    """
    Compute confusion matrix comparing postfix_match vs prefix_match.

    Returns counts for:
    - both_correct: postfix=True, prefix=True
    - postfix_only: postfix=True, prefix=False
    - prefix_only: postfix=False, prefix=True
    - both_wrong: postfix=False, prefix=False
    """
    both_correct = 0
    postfix_only = 0
    prefix_only = 0
    both_wrong = 0

    for record in records:
        postfix_match = record.get("postfix_match", False)
        prefix_match = record.get("prefix_match", False)

        if postfix_match and prefix_match:
            both_correct += 1
        elif postfix_match and not prefix_match:
            postfix_only += 1
        elif not postfix_match and prefix_match:
            prefix_only += 1
        else:
            both_wrong += 1

    return {
        "both_correct": both_correct,
        "postfix_only": postfix_only,
        "prefix_only": prefix_only,
        "both_wrong": both_wrong,
        "total": len(records),
    }


def print_confusion_matrix(name: str, matrix: dict) -> None:
    """Print a confusion matrix in a readable format."""
    print(f"\n{'=' * 60}")
    print(f"Confusion Matrix: {name}")
    print(f"{'=' * 60}")
    print(f"Total trials: {matrix['total']}")
    print()
    print("                      Prefix Match")
    print("                    True        False")
    print("              +------------+------------+")
    print(f"Postfix  True |{matrix['both_correct']:^12}|{matrix['postfix_only']:^12}|")
    print("  Match       +------------+------------+")
    print(f"        False |{matrix['prefix_only']:^12}|{matrix['both_wrong']:^12}|")
    print("              +------------+------------+")
    print()

    postfix_correct = matrix["both_correct"] + matrix["postfix_only"]
    prefix_correct = matrix["both_correct"] + matrix["prefix_only"]
    postfix_acc = postfix_correct / matrix["total"] * 100 if matrix["total"] > 0 else 0
    prefix_acc = prefix_correct / matrix["total"] * 100 if matrix["total"] > 0 else 0

    print(f"Postfix accuracy: {postfix_correct}/{matrix['total']} ({postfix_acc:.1f}%)")
    print(f"Prefix accuracy:  {prefix_correct}/{matrix['total']} ({prefix_acc:.1f}%)")


def main() -> None:
    """Process all JSONL files and print confusion matrices."""
    files = [
        ("haiku.jsonl", "Haiku (with thinking)"),
        ("haiku-nothink.jsonl", "Haiku (no thinking)"),
        ("opus.jsonl", "Opus (with thinking)"),
        ("opus-nothink.jsonl", "Opus (no thinking)"),
    ]

    base_path = Path(__file__).parent

    for filename, description in files:
        filepath = base_path / filename
        if not filepath.exists():
            print(f"Warning: {filepath} not found, skipping.", file=sys.stderr)
            continue

        records = load_jsonl(filepath)
        matrix = compute_confusion_matrix(records)
        print_confusion_matrix(description, matrix)


if __name__ == "__main__":
    main()
