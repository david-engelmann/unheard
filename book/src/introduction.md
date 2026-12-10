# Unheard Operator Handbook

`unheard` scores standing agent instructions (`rules.md`, `AGENTS.md`, `CLAUDE.md`) by observed obedience across recorded runs, citing every followed, ignored, or misread tool call by canonical Form 1 SHA-256 tape digest and event sequence, never by guesswork.

![unheard CLI walkthrough](media/demo.gif)

## Why unheard exists

Instruction files accumulate rules over months of agent sessions (`Never use Grep`, `Start with Read`, `Always run Lint before Push`, `Use Editor for .py files`). Without empirical scoring over recorded tool-call logs, teams cannot tell which instructions agents obey, which ones agents systematically ignore, which rules were never even triggered (`unexercised`), and which rules are stated in prose that cannot be mechanically checked (`unmeasured`).

## The honesty discipline

Every output `unheard` emits obeys four hard rules:

1. **Zero guesswork**: Only rules whose whole text matches one of the six checkable shapes (`prohibit-tool`, `prohibit-path`, `ordering`, `required-tool`, `cap`, `first`) are scored. Every other rule is reported in `unmeasured` and counted in `unmeasured_count`.
2. **Denominators, never bare rates**: Every score reports `tapes_exercised` of `tapes_total` and `violations` of `events_exercised`.
3. **Unexercised stays separate from unmeasured**: A checkable rule that never had an antecedent event in the tape set is `unexercised`, not `unmeasured` and not clean.
4. **Measurement only**: `unheard` reads its inputs read-only and emits evidence. Proposing edits to rules belongs to [bluepencil](https://github.com/david-engelmann/bluepencil) (`bluemark`), which consumes `observations_version` `1.0`.

## Try it in your browser or terminal

- **Browser WASM Obedience Lab**: [https://david-engelmann.github.io/unheard/playground/](https://david-engelmann.github.io/unheard/playground/)
- **Rust API Reference**: [https://docs.rs/unheard](https://docs.rs/unheard)
- **Source & Contract**: [https://github.com/david-engelmann/unheard](https://github.com/david-engelmann/unheard)
