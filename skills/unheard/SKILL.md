---
name: unheard
description: Inspect standing agent rules (AGENTS.md, CLAUDE.md, rules.md) for checkable shapes, score rule obedience against recorded flighttape 1.0 runs with canonical SHA-256 tape citations, and validate tapes read-only. Use when auditing instruction adherence, gating rule violations in CI, or checking which rules are checkable vs unmeasured.
---

# unheard

`unheard` scores standing agent instructions by observed obedience across recorded `flighttape` `1.0` runs. For every rule matching one of six checkable shapes (`prohibit-tool`, `prohibit-path`, `ordering`, `required-tool`, `cap`, `first`), it reports explicit denominator counts (`tapes_exercised / tapes_total` and `violations / events_exercised`) and cites every `followed`, `ignored`, or `misreading` observation by canonical Form 1 SHA-256 tape digest and event `seq`. Every other rule is reported honestly as `unmeasured` without guesswork. `unheard` never edits rules.

## Requirements

Check that `unheard` is on `PATH`:

```sh
unheard --version
```

If missing, install from Crates.io (`cargo install unheard --locked`) or via `install.sh`.

## Inspect rules before collecting tapes

```sh
unheard inspect rules.md --format table
```

Prints which rules match one of the six checkable shapes and which remain `unmeasured`.

## Score rules against flight tapes

```sh
unheard score rules.md tapes --format table
unheard score rules.md tapes -o observations.json
unheard score rules.md tapes --fail-on-violations
```

- `score` with no `--format` emits the `observations_version: "1.0"` JSON document consumed by `bluepencil` (`bluemark`).
- `--fail-on-violations` exits `3` when any scored rule has `violations > 0`.

## MCP tools

When running through `unheard mcp`, four strictly read-only tools are exposed over stdio JSON-RPC 2.0:

- `inspect_rules`: parses Markdown text or a file path and classifies every rule into its shape or `unmeasured`.
- `score_rules`: scores rules against a directory of tapes or inline tape objects and returns `observations_version: "1.0"`.
- `validate_tape`: checks a `flighttape` `1.0` JSON object or file for structural defects and computes its canonical Form 1 SHA-256 digest.
- `list_shapes`: returns the six checkable shapes, accepted phrasings, and examples.
