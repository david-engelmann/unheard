#!/usr/bin/env python3
"""Count U+2014 and U+2013 in every prose, source, and workflow
file in the repo. Zero of each is required. Exit 1 when any
are found."""
import pathlib, sys
SKIP_DIRS = {".git", ".cargo-home", "target", "pkg", ".venv", ".venv-binding"}

root = pathlib.Path(__file__).resolve().parent.parent
counts = {"U+2014": 0, "U+2013": 0}
for p in sorted(root.rglob("*")):
    rel_parts = p.relative_to(root).parts
    if any(part in SKIP_DIRS for part in rel_parts):
        continue
    if len(rel_parts) >= 2 and rel_parts[0] == "book" and rel_parts[1] == "book":
        continue
    if not p.is_file():
        continue
    if p.suffix not in {".md", ".txt", ".py", ".rs", ".toml", ".lock", ".yml"}:
        continue
    text = p.read_text(encoding="utf-8", errors="replace")
    counts["U+2014"] += text.count("\u2014")
    counts["U+2013"] += text.count("\u2013")
print(f"codepoint scan U+2014={counts['U+2014']} U+2013={counts['U+2013']}")
sys.exit(1 if any(counts.values()) else 0)
