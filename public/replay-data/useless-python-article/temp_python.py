"""Tiny demo module for text processing and reporting."""

from dataclasses import dataclass, field
from typing import Iterable


@dataclass
class LineStats:
    text: str
    words: int = 0
    chars: int = 0

    def recompute(self) -> None:
        self.words = len(self.text.split())
        self.chars = len(self.text)


def normalize(lines: Iterable[str]) -> list[str]:
    return [line.strip().lower() for line in lines if line.strip()]


def count_vowels(text: str) -> int:
    return sum(1 for ch in text.lower() if ch in "aeiou")


def summarize(lines: Iterable[str]) -> dict[str, int]:
    items = normalize(lines)
    stats = [LineStats(text=line) for line in items]
    for item in stats:
        item.recompute()
    total_words = sum(item.words for item in stats)
    total_chars = sum(item.chars for item in stats)
    total_vowels = sum(count_vowels(item.text) for item in stats)
    return {
        "lines": len(stats),
        "words": total_words,
        "chars": total_chars,
        "vowels": total_vowels,
    }


def render_report(data: dict[str, int]) -> str:
    rows = [f"{key}: {value}" for key, value in sorted(data.items())]
    return "\n".join(rows)


def main() -> None:
    sample = [
        "  One small line  ",
        "Two tiny lines",
        "",
        "   Three neat lines   ",
    ]
    report = summarize(sample)
    print(render_report(report))


if __name__ == "__main__":
    main()
