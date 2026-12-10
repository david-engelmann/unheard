# CLI Reference and Exit Codes

## Commands

```text
usage: unheard [-h] [-V] {score,inspect,completions,mcp,mcp-config} ...
```

### `unheard score`

```text
unheard score [-h] [-o OUTPUT] [--format {json,table,markdown,github}] [--fail-on-violations] rules tapes
```

- `--format json` (default): writes the canonical `observations_version: "1.0"` JSON document.
- `--format table`: prints an aligned scorecard with explicit denominators, violation citations, and excluded tapes.
- `--format markdown`: prints a PR-ready Markdown table with collapsible `<details>` citations.
- `--format github`: prints `::error`, `::warning`, and `::notice` GitHub Actions workflow annotations.
- `--fail-on-violations`: returns exit code `3` when any scored rule records `violations > 0`.
- `-o OUTPUT`: writes atomically via a sibling temp file carrying 16 bytes of OS CSPRNG entropy.

### `unheard inspect`

```text
unheard inspect [-h] [-o OUTPUT] [--format {json,table}] rules
```

Parses `rules` without requiring tapes, classifies each rule into its shape or `unmeasured`, and reports duplicate rules and parser warnings (`inspect_version: "1.0"`).

### `unheard completions`

```text
unheard completions {bash,zsh,fish,powershell}
```

### `unheard mcp` and `unheard mcp-config`

```text
unheard mcp
unheard mcp-config {claude-code,codex,cursor}
```

## Exit codes

| Exit Code | Meaning |
| --- | --- |
| `0` | Success (no violations when `--fail-on-violations` is set). |
| `1` | Input, operational, I/O, or write-refusal error (for example `error, unheard never writes to its inputs`). |
| `2` | CLI argument parse or invalid choice error. |
| `3` | Violations found with `score --fail-on-violations`. |
