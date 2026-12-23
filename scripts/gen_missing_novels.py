#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Generate missing novel/chapter_*.md from the authentic original text.

Reads assigned line ranges from original/pg23962.txt and writes
novel/chapter_NNN.md with the traditional heading format used by existing
files (## 第 N 回 · TITLE). No AI rewriting — the body is the original text
verbatim.
"""

import os
import re

ROOT = "/Users/4paradigm/Documents/Rust_project/journey-to-the-west.rs"
ORIGINAL = os.path.join(ROOT, "original/pg23962.txt")
OUT_DIR = os.path.join(ROOT, "novel")

# chapter number -> (start_line, end_line) in the original file (1-indexed).
RANGES = {
    2: (312, 579),
    3: (580, 830),
    9: (2026, 2271),
    10: (2272, 2600),
    21: (5368, 5633),
    22: (5634, 5899),
    23: (5900, 6175),
    24: (6176, 6439),
    25: (6440, 6710),
    26: (6711, 6984),
    27: (6985, 7244),
    28: (7245, 7499),
    29: (7500, 7728),
    30: (7729, 8025),
    31: (8026, 8326),
    32: (8327, 8611),
    33: (8612, 8889),
    34: (8890, 9173),
    35: (9174, 9431),
    36: (9432, 9711),
    37: (9712, 9988),
    38: (9989, 10254),
    39: (10255, 10532),
    40: (10533, 10808),
    41: (10809, 11121),
    42: (11122, 11418),
    43: (11419, 11724),
    44: (11725, 12006),
    45: (12007, 12265),
    46: (12266, 12566),
    47: (12567, 12854),
    48: (12855, 13095),
    49: (13096, 13395),
    50: (13396, 13635),
}

HEADING_RE = re.compile(r"^第([一二三四五六七八九十〇]+)回\s+【?(.*)】?\s*$")
TEXT_START_RE = re.compile(r"^(話表|話說|卻說|却说|却说|那|這|且|時有|正是|詩曰|詞曰|看官|原來|只見|忽然|一日|卻早|卻見|却说|那猴|这|只|便|且听|毕竟|原来)\b")


def extract_original_line_range(start, end, lines):
    """Extract original text lines [start, end] (1-indexed), joining wrapped lines."""
    return "\n".join(lines[start - 1: end])


def build_novel_body(chap, title, body):
    """Prepend the standard chapter heading to the body text."""
    return f"## 第 {chap} 回 · {title}\n\n{body}\n"


def main():
    with open(ORIGINAL, encoding="utf-8") as f:
        raw = f.read()
    lines = raw.split("\n")

    generated = []
    for chap, (start, end) in sorted(RANGES.items()):
        out_path = os.path.join(OUT_DIR, f"chapter_{chap:03d}.md")
        if os.path.exists(out_path):
            print(f"SKIPPED {out_path} (already exists)")
            continue
        # Find the actual chapter heading line near the start of the range.
        heading_line = None
        for probe in range(start - 2, start + 3):
            potential = lines[probe].strip()
            if HEADING_RE.match(potential):
                heading_line = potential
                break
        title_match = HEADING_RE.match(heading_line) if heading_line else None
        title = title_match.group(2).strip() if title_match else ""
        body = extract_original_line_range(start, end, lines)
        content = build_novel_body(str(chap), title, body)
        with open(out_path, "w", encoding="utf-8") as f:
            f.write(content)
        generated.append(chap)
        print(f"GENERATED {out_path} ({len(body)} chars)")

    print(f"\nGenerated {len(generated)} files: {generated}")


if __name__ == "__main__":
    main()
