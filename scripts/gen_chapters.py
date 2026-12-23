import json
path = "/Users/4paradigm/Documents/Rust_project/journey-to-the-west.rs/original/pg23962.txt"
text = open(path, encoding="utf-8").read()
lines = text.split("\n")
headings = []
for i, line in enumerate(lines):
    line = line.strip()
    # Match only lines that start with 第 + Chinese number + 回 + space + title
    if line.startswith("第") and "回" in line:
        parts = line.split("回", 1)
        if len(parts) == 2:
            title = parts[1].strip()
            title = re.sub(r"\s+", " ", title)
            headings.append(title)
print(json.dumps(headings, ensure_ascii=False))
print(len(headings))
# Save to file for reuse
with open("/Users/4paradigm/Documents/Rust_project/journey-to-the-west.rs/scripts/chapter_titles.json", "w", encoding="utf-8") as f:
    json.dump(headings, f, ensure_ascii=False, indent=2)
