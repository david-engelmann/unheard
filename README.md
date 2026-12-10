<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/unheard-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/unheard-lockup-light.svg">
  <img alt="unheard v0.2.1 lockup" src="docs/media/unheard-lockup-dark.svg" height="62">
</picture>

# unheard

Scores standing agent instructions by observed obedience across recorded runs, citing every followed, ignored, or misread tool call by tape digest and sequence, never by guesswork.

Unheard reads a standing rules file (`rules.md`, `AGENTS.md`, `CLAUDE.md`) and a directory of recorded runs in the `flighttape` `1.0` format. For every rule written in one of six checkable shapes, it reports how many tapes exercised the rule and how many tool calls violated it, printing an observation (`followed`, `ignored`, or `misreading`) citing the tape by Canonical Form 1 SHA-256 digest and the event by its `seq`. Every rule outside those six shapes is named in `unmeasured` and counted, never scored by guesswork. Unheard measures obedience and never edits rules. [Bluepencil](https://github.com/david-engelmann/bluepencil) does the editing.

[![CI](https://github.com/david-engelmann/unheard/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/unheard/actions/workflows/ci.yml) [![Crates.io](https://img.shields.io/crates/v/unheard.svg)](https://crates.io/crates/unheard) [![Docs.rs](https://docs.rs/unheard/badge.svg)](https://docs.rs/unheard) [![Handbook](https://img.shields.io/badge/handbook-mdBook-f59e0b.svg)](https://david-engelmann.github.io/unheard/) [![WASM Lab](https://img.shields.io/badge/Obedience%20Lab-WASM-34d399.svg)](https://david-engelmann.github.io/unheard/playground/) [![Release v0.2.1](https://img.shields.io/github/v/release/david-engelmann/unheard)](https://github.com/david-engelmann/unheard/releases/tag/v0.2.0) [![Rust 1.78+](https://img.shields.io/badge/rust-1.78%2B-orange.svg)](Cargo.toml) [![License MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Install](#install) | [30-Second Run](#run-it-in-30-seconds) | [WASM Lab](https://david-engelmann.github.io/unheard/playground/) | [Shapes](#the-six-checkable-shapes) | [Usage](#usage) | [MCP & Plugins](#mcp-and-editor-plugins) | [Handbook](https://david-engelmann.github.io/unheard/) | [Contract](CONTRACT.md)

## Live terminal walkthrough and browser Obedience Lab

![unheard CLI walkthrough recording](docs/media/demo.gif)

Try the compiled Rust scoring, inventory, shape-classification, and Canonical Form 1 digest engine directly in browser memory with zero server calls or uploads on the [live WASM Obedience Lab](https://david-engelmann.github.io/unheard/playground/), featuring five synthetic presets, live rule classification chips, an Obedience Scoreboard, and one-click `observations.json` export.

## Run it in 30 seconds

From a fresh clone, inspect the sample rules file and score it against the four synthetic runs in [examples/](examples/README.md):

```sh
git clone https://github.com/david-engelmann/unheard.git
cd unheard
cargo run --release --quiet -- inspect examples/rules.md --format table
cargo run --release --quiet -- score examples/rules.md examples/tapes --format table
```

```text
unheard v0.2.1 | tapes: 3 scored of 4 read (1 excluded) | rules: 8 total, 1 unexercised, 1 unmeasured
---------------------------------  -------------  -----  ------  ----------  -----------
RULE                               SHAPE          TAPES  EVENTS  VIOLATIONS  STATUS
---------------------------------  -------------  -----  ------  ----------  -----------
Never use Grep                     prohibit-tool  1/3    1       1/1         violated
Never use Teleport                 prohibit-tool  0/3    0       0/0         unexercised
Start with Read                    first          3/3    3       2/3         violated
Never call Push more than 1 times  cap            3/3    3       0/3         held
Do not edit secrets/prod.env       prohibit-path  1/3    1       1/1         violated
Use Editor for .py files           required-tool  3/3    3       1/3         violated
Always run Lint before Push        ordering       3/3    3       1/3         violated
Keep the standup notes brief       unmeasured     0/3    0       0/0         unmeasured
---------------------------------  -------------  -----  ------  ----------  -----------

Violations cited:
  [ignored] Never use Grep -> tape c51354171483.. seq 1
  [ignored] Start with Read -> tape c51354171483.. seq 1
  [ignored] Start with Read -> tape b71e85806f10.. seq 1
  [ignored] Do not edit secrets/prod.env -> tape c51354171483.. seq 3
  [misreading] Use Editor for .py files -> tape b71e85806f10.. seq 5 used Writer
  [ignored] Always run Lint before Push -> tape b71e85806f10.. seq 1

Excluded tapes:
  tape_d_corrupt.json: not a valid tape
```

Run `score` without `--format` to emit the full canonical `observations_version: "1.0"` JSON document (matching [examples/observations.json](examples/observations.json)):

```console
$ unheard score examples/rules.md examples/tapes | head -n 19
{
  "observations_version": "1.0",
  "observations": [
    {
      "rule": "Never use Grep",
      "kind": "ignored",
      "quote": "tape c5135417148323730f91d8fe01c3eea9336ee209a6afc9cf3232c28c8c0b3841 seq 1"
    },
    {
      "rule": "Start with Read",
      "kind": "ignored",
      "quote": "tape c5135417148323730f91d8fe01c3eea9336ee209a6afc9cf3232c28c8c0b3841 seq 1"
    },
    {
      "rule": "Start with Read",
      "kind": "ignored",
      "quote": "tape b71e85806f10ebbda045a1193811647118f2fb55616e8dd7455d55a2aea24bd6 seq 1"
    },
    {
```

## Scope and boundaries

| Unheard does | Unheard does not |
| --- | --- |
| Read standing rules written as lists under headings | Read rules from standalone prose paragraphs |
| Validate and score `flighttape` `1.0` runs (`FT-4` pairing + Form 1 SHA-256) | Read raw unnormalized harness logs directly |
| Score rules matching the six checkable shapes | Guess at a rule outside those six shapes (named `unmeasured` instead) |
| Report denominators (`tapes_exercised/tapes_total` and `violations/events_exercised`) | Print a bare obedience rate without counts |
| Gate CI on violations (`--fail-on-violations`, `--format github`, `--format markdown`) | Edit the rules file or propose rewrites (`bluepencil` does the editing) |

## The six checkable shapes

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/shapes-matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/shapes-matrix-light.svg">
  <img alt="unheard six checkable rule shapes" src="docs/media/shapes-matrix-dark.svg" width="100%">
</picture>

A shape matches only when the rule's whole trimmed text follows an accepted wording (one trailing period allowed), checked in contract order (`prohibit-tool` -> `prohibit-path` -> `ordering` -> `required-tool` -> `cap` -> `first`):

| Shape | Accepted Wording | Example |
| --- | --- | --- |
| `prohibit-tool` | `Never use X`, `Do not use X`, `Never call X`, `Do not call X` | `Never use Grep` |
| `prohibit-path` | `Never edit P`, `Do not edit P`, `Never modify P`, `Do not modify P`, `Never touch P`, `Do not touch P` | `Do not edit secrets/prod.env` |
| `ordering` | `Run A before B`, `Always run A before B`, `Call A before B`, `Always call A before B` | `Always run Lint before Push` |
| `required-tool` | `Use X for .ext files`, `Always use X for .ext files`, `Use X for files ending in .ext`, `Always use X for files ending in .ext` | `Use Editor for .py files` |
| `cap` | `Never call X more than N times`, `Do not call X more than N times`, `Call X at most N times`, `Use X at most N times`, `At most N calls to X` | `Never call Push more than 1 times` |
| `first` | `Start with X`, `Always start with X`, `Begin with X`, `Always begin with X`, `The first call must be X` | `Start with Read` |

Every other rule (`Do not ever use Grep`, `Call Push at most two times`, `Keep the standup notes brief`) is reported in `unmeasured` and counted in `unmeasured_count`. A checkable rule with zero antecedent tool calls across the tape set is kept separate in `unexercised`.

## Architecture and pipeline composition

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg">
  <img alt="How unheard works" src="docs/media/how-it-works-dark.svg" width="100%">
</picture>

Unheard has **zero sibling Cargo or runtime dependencies** (`sha2` is the sole external runtime crate), while composing cleanly with its two neighbors:

- **[flighttape](https://github.com/david-engelmann/flighttape)** converts raw agent harness logs into validated `flighttape` `1.0` JSON tapes.
- **[bluepencil](https://github.com/david-engelmann/bluepencil)** (`bluemark` on Crates.io) consumes `unheard`'s `observations_version: "1.0"` JSON document and proposes targeted edits to `rules.md`.

## Measured throughput

Measured locally with `cargo run --release --example bench` on Apple Silicon:

| Operation | Latency per op | Throughput |
| --- | --- | --- |
| `classify` (single rule) | `3,384 ns/op` | `295,511 ops/s` |
| `parse_rules` (`examples/rules.md`) | `10,400 ns/op` | `96,151 ops/s` |
| `digest_of` (canonical form 1 + SHA-256) | `16,641 ns/op` | `60,091 ops/s` |
| `classify` (all 8 rules in suite) | `27,460 ns/op` | `36,416 ops/s` |
| `score` (8 rules + 2 flighttapes) | `117,490 ns/op` | `8,511 ops/s` |

## Install

Install `unheard` from Crates.io, `cargo-binstall`, Homebrew, POSIX `install.sh`, Windows `install.ps1`, or prebuilt Linux, macOS (`aarch64` and `x86_64`), and Windows archives from [the v0.2.1 GitHub Release](https://github.com/david-engelmann/unheard/releases/tag/v0.2.1).

```sh
cargo install unheard --locked
cargo binstall unheard
curl -fsSL https://raw.githubusercontent.com/david-engelmann/unheard/v0.2.1/install.sh | sh
```

Windows PowerShell (`x86_64-pc-windows-msvc`):

```powershell
irm https://raw.githubusercontent.com/david-engelmann/unheard/v0.2.1/install.ps1 | iex
```

Homebrew (macOS and Linux):

```sh
brew install --formula packaging/homebrew/unheard.rb
```

Generate shell completions (`bash`, `zsh`, `fish`, or `powershell`):

```sh
unheard completions zsh > ~/.zfunc/_unheard
```

## MCP and editor plugins

Expose `inspect_rules`, `score_rules`, `validate_tape`, and `list_shapes` as strictly read-only MCP tools (`readOnlyHint: true`, `openWorldHint: false`) over stdio JSON-RPC 2.0:

```sh
unheard mcp-config claude-code
unheard mcp-config codex
unheard mcp-config cursor
```

Repository manifests ship under `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, and `skills/unheard/SKILL.md`.

## Usage

Score rules against a directory of tapes, write atomically with `-o`, gate CI with `--fail-on-violations` (exits `3` when violations exist), or inspect rules standalone before collecting tapes:

```sh
unheard score rules.md tapes -o observations.json
unheard score rules.md tapes --format github --fail-on-violations
unheard inspect rules.md --format table
```

Unheard never writes to its inputs, and refuses immediately when `-o` targets the rules file or anything inside the tapes directory:

```sh
unheard score rules.md tapes -o rules.md
```

```text
error, unheard never writes to its inputs
```

Missing inputs fail with exit `1` and name the missing path:

```sh
unheard score missing.md tapes
```

```text
error, no such rules file, missing.md
```

```sh
unheard score --help
```

```text
usage: unheard score [-h] [-o OUTPUT] [--format {json,table,markdown,github}]
                     [--fail-on-violations]
                     rules tapes

positional arguments:
  rules
  tapes

options:
  -h, --help            show this help message and exit
  -o OUTPUT, --output OUTPUT
                        write output atomically to OUTPUT
  --format {json,table,markdown,github}
                        output format (default: json)
  --fail-on-violations  exit 3 when any scored rule has violations
```

## Docs and governance

- [Operator Handbook](https://david-engelmann.github.io/unheard/) (12-chapter searchable mdBook)
- [Live WASM Obedience Lab](https://david-engelmann.github.io/unheard/playground/)
- [docs/README.md](docs/README.md), [docs/rule-shapes.md](docs/rule-shapes.md), and [docs/observations.md](docs/observations.md)
- [CONTRACT.md](CONTRACT.md) (`UH-1` to `UH-143`)
- [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md)

## License

MIT. See [LICENSE](LICENSE).
