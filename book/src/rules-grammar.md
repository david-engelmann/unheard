# Rules File Grammar

`unheard` parses `rules.md`, `AGENTS.md`, or `CLAUDE.md` with the exact same inventory rules that `bluepencil` uses so rule IDs and texts align across the pipeline.

## Structure rules

1. **Headings**: ATX (`# Heading` through `###### Heading`) and Setext headings establish the section path for subsequent list items.
2. **List items**: Every bullet item (`-`, `*`, `+`) or numbered item (`1.`, `1)`) under a heading is inventoried as one rule with a stable positional ID (`rule-1`, `rule-2`, ...).
3. **Top-of-file list items refused**: A list item appearing before any heading fails with an error naming the line (`error, rule outside a heading, line N`).
4. **Empty markers refused**: A list marker with no text after it fails with an error naming its line.
5. **Prose ignored**: Standalone prose paragraphs under headings are never inventoried as rules. A file of prose alone yields zero rules.
6. **Fenced code blocks and HTML comments**: List markers inside fenced code blocks or HTML comments are ignored. An unclosed fenced code block emits a warning in the output document (`warnings`).
7. **Duplicate rules**: If the exact same rule text appears multiple times, it is scored once in first-occurrence order and repeated texts are listed under `duplicates` so no event is ever double-counted.
8. **Encoding**: `rules.md` is decoded with `utf-8-sig` (one leading UTF-8 BOM is stripped if present; invalid UTF-8 fails).
