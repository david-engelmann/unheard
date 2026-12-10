# Pipeline Composition

`unheard` is 100% standalone (zero Cargo or runtime dependency on any sibling repository), while composing cleanly with its two immediate neighbors:

![How unheard fits into the recording and editing pipeline](media/how-it-works-dark.svg)

1. **[flighttape](https://github.com/david-engelmann/flighttape)** normalizes raw agent harness logs into canonical `flighttape` `1.0` JSON tapes with paired `call_id` links and Form 1 SHA-256 digests.
2. **unheard** scores a standing rules file (`rules.md`, `AGENTS.md`, `CLAUDE.md`) against a directory of `flighttape` `1.0` runs and writes the deterministic `observations_version: "1.0"` document (`observations.json`).
3. **[bluepencil](https://github.com/david-engelmann/bluepencil)** (`bluemark` on Crates.io) consumes `observations.json` and `rules.md` to propose targeted rewordings, relocations, or deletions, keeping measurement (`unheard`) strictly decoupled from editing (`bluepencil`).
