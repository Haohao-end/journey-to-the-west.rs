import re
path = "/Users/4paradigm/Documents/Rust_project/journey-to-the-west.rs/original/pg23962.txt"
text = open(path, encoding="utf-8").read()
lines = text.split("\n")

# Find 第九十九回
start = None
for i, l in enumerate(lines):
    if "第九九回" in l or "九九數完" in l:
        start = i
        break
print("chapter99 start:", start, lines[start] if start else None)

# Search for 难簿 / 八十一难 mention
for i, l in enumerate(lines):
    if "难簿" in l or "八十一" in l or "出难簿" in l or "历过" in l:
        print(i+1, l[:120])
