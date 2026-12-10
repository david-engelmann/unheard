# Sample Run Walkthrough

This directory contains a complete synthetic rules file and four synthetic flight tapes (`tape_a.json`, `tape_b.json`, `tape_c_clean.json`, and `tape_d_corrupt.json`) that exercise every state `unheard` produces:

- All six checkable rule shapes (`prohibit-tool`, `prohibit-path`, `ordering`, `required-tool`, `cap`, `first`)
- `followed`, `ignored`, and `misreading` observations citing canonical Form 1 SHA-256 tape digests and sequence numbers
- `unexercised` checkable rules (`Never use Teleport`) kept strictly separate from `unmeasured` rules (`Keep the standup notes brief`)
- A corrupt tape (`tape_d_corrupt.json`) excluded cleanly with its format defect named (`events[0].call_id 'unpaired_call' answers no earlier tool_call`)

## Inspect the rules first

```sh
unheard inspect examples/rules.md --format table
```

## Score against the sample tapes

```sh
unheard score examples/rules.md examples/tapes --format table
```

To print the canonical `observations_version` `1.0` JSON document (matching [observations.json](observations.json)), run without `--format`:

```sh
unheard score examples/rules.md examples/tapes
```

To gate CI when any rule is violated (exits `3` on violations):

```sh
unheard score examples/rules.md examples/tapes --fail-on-violations
```
