# Roadmap

Unheard is a standalone offline obedience scorer for standing AI agent instructions (`rules.md`, `AGENTS.md`, `CLAUDE.md`) evaluated against recorded `flighttape` `1.0` runs. Every rule that matches one of the six checkable shapes is scored with exact denominators and cited by canonical Form 1 SHA-256 tape digest and event sequence; every other rule is named as `unmeasured` and never scored by guesswork.

This page records the standing architectural boundaries and open directions for `unheard`. It makes no delivery promises and carries no dates. Any new capability enters `CONTRACT.md` as a falsifiable obligation before code lands.

## Standing Boundaries

- **Measurement only**: Unheard measures obedience and cites evidence. Rewriting or relocating rules belongs to [bluepencil](https://github.com/david-engelmann/bluepencil) (`bluemark`), which consumes `observations_version: "1.0"`.
- **Zero sibling crate dependencies**: `sha2` remains the sole external runtime dependency of the core crate, keeping `unheard` embeddable and trivial to audit.
- **No bare rates and no guesswork**: Every score carries explicit `tapes_exercised / tapes_total` and `violations / events_exercised` denominators, and `unexercised` stays distinct from `unmeasured`.

## Open Directions

- **Additional deterministic rule shapes**: Any new checkable shape must have unambiguous pattern syntax, zero overlap with the standing six shapes (`prohibit-tool`, `prohibit-path`, `ordering`, `required-tool`, `cap`, `first`), and explicit near-miss pins so existing classifications never shift.
- **Richer CI and fleet reporting**: Additional structured report formats or trend comparisons over consecutive `observations_version: "1.0"` documents remain cleanly layered above `score` without altering the core output schema.
- **Optional decision-model evaluation frame**: If judgment is ever introduced for ambiguous or unmeasured rules in a future major line, it would stay strictly opt-in behind an explicit flag, preserve the deterministic six-shape baseline unchanged, abstain rather than guess on low confidence, and replay recorded synthetic fixtures offline in tests.
