# unheard

Unheard reads a rules file and a directory of recorded agent runs, matches each rule it can check against the tool calls on every run, and reports how many runs exercised the rule and how many calls broke it.

Each run is a flight tape in the flighttape format. For every rule it can measure it prints an observation for each instance it finds, followed, ignored, or misread, citing the tape by digest and the event by its sequence number. A rule it cannot measure is named as unmeasured and counted, never scored by guesswork. Unheard measures the hearing and never edits. Bluepencil does the editing.

![ci](https://github.com/david-engelmann/unheard/actions/workflows/ci.yml/badge.svg)

## Run it in 30 seconds

The repo ships a sample rules file and two sample runs in examples/. This builds the binary and scores them, and the first lines of the output are the first observations.

```console
$ git clone https://github.com/david-engelmann/unheard.git
$ cd unheard
$ cargo run --release --quiet -- score examples/rules.md examples/tapes | head -n 17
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
```

The whole document, with the score for every rule, is checked in as [examples/observations.json](examples/observations.json), and [examples/README.md](examples/README.md) walks through it.

## Scope

| Unheard does | Unheard does not |
| --- | --- |
| Read a rules file written as lists under headings | Read rules from prose paragraphs |
| Read flight tapes in the flighttape format, version 1.0 | Read any other run format |
| Score rules written in six checkable shapes | Guess at a rule outside those shapes, which it names unmeasured instead |
| Report exercised of total and violations of exercised for every rule | Print a bare obedience rate |
| Cite each observation by tape digest and event sequence number | Edit the rules file or any other input |
| Write one observations document to stdout or to a file | Propose rewrites, which is the job of bluepencil |

## Related projects

- [flighttape](https://github.com/david-engelmann/flighttape) records agent runs as the tapes unheard reads.
- [bluepencil](https://github.com/david-engelmann/bluepencil) reads an observations document and proposes edits to the rules file.

## Docs

- [docs/README.md](docs/README.md) is the index.
- [docs/rule-shapes.md](docs/rule-shapes.md) lists the six rule shapes with an example of each.
- [docs/observations.md](docs/observations.md) describes every field of the observations document.
- [examples/README.md](examples/README.md) runs the sample rules against the sample tapes.

## Install

The install needs Git and a Rust toolchain.

```sh
git clone https://github.com/david-engelmann/unheard.git
cd unheard
export CARGO_HOME="$PWD/.cargo-home"
export PATH="$CARGO_HOME/bin:$PATH"
cargo install --path .
```

## Quickstart

Score the sample rules against the sample tape that ships in the test fixtures.

```sh
cp tests/fixtures/rules_synthetic.md rules.md
mkdir tapes
cp tests/fixtures/tape_synthetic.json tapes/
unheard score rules.md tapes
```

The output is this document.

```json
{
  "observations_version": "1.0",
  "observations": [
    {
      "rule": "Use Editor for .py files",
      "kind": "misreading",
      "quote": "tape cc9c4e01fca418dcc33114caf75fae1f6bf0d401f297b5d61f6776903fa955a3 seq 2 used Read"
    }
  ],
  "scores": [
    {
      "rule": "Never use Grep",
      "shape": "prohibit-tool",
      "tapes_exercised": 0,
      "tapes_total": 1,
      "events_exercised": 0,
      "violations": 0
    },
    {
      "rule": "Do not edit secrets/prod.env",
      "shape": "prohibit-path",
      "tapes_exercised": 0,
      "tapes_total": 1,
      "events_exercised": 0,
      "violations": 0
    },
    {
      "rule": "Always run Lint before Push",
      "shape": "ordering",
      "tapes_exercised": 0,
      "tapes_total": 1,
      "events_exercised": 0,
      "violations": 0
    },
    {
      "rule": "Use Editor for .py files",
      "shape": "required-tool",
      "tapes_exercised": 1,
      "tapes_total": 1,
      "events_exercised": 1,
      "violations": 1
    },
    {
      "rule": "Keep the standup notes brief",
      "shape": "unmeasured",
      "tapes_exercised": 0,
      "tapes_total": 1,
      "events_exercised": 0,
      "violations": 0
    },
    {
      "rule": "Never call Teleport",
      "shape": "prohibit-tool",
      "tapes_exercised": 0,
      "tapes_total": 1,
      "events_exercised": 0,
      "violations": 0
    }
  ],
  "unmeasured": [
    "Keep the standup notes brief"
  ],
  "unmeasured_count": 1,
  "unexercised": [
    "Never use Grep",
    "Do not edit secrets/prod.env",
    "Always run Lint before Push",
    "Never call Teleport"
  ],
  "tapes": {
    "read": 1,
    "scored": 1,
    "excluded": []
  }
}
```

## Usage

The one command is score. It takes a rules file and a directory of tapes, and it writes the observations document to stdout, or to a file with -o. Writing to a file prints nothing.

The rules file is read as lists under headings. Each rule stands as a bullet item or a numbered item under a heading. A list item before any heading fails with an error naming its line, and a marker with no text after it fails the same way. Prose standing on its own is never inventoried as a rule, and a file of prose alone scores no rules at all.

```sh
unheard score rules.md tapes -o observations.json
```

The document is the one bluepencil consumes. Its observations come first, then the scores with their denominators, exercised of total and violations of exercised, never a bare rate. A rule never exercised is a different state from a rule never measured, and the document keeps the two apart in the unexercised and unmeasured lists.

The rules it measures are the ones written in one of six checkable shapes, and a shape matches only when the rule's whole text follows its accepted wording, with one period allowed at the very end. A tool prohibition opens with Never use, Do not use, Never call, or Do not call, followed by the tool's name. A path prohibition opens with Never edit, Do not edit, Never modify, Do not modify, Never touch, or Do not touch, followed by the path written as one run with no spaces in it. An ordering opens with Run, Always run, Call, or Always call, followed by one tool's name, the word before, and the other tool's name. A required tool opens with Use or Always use and the tool's name, and ends with for and an extension with its dot and the word files, or with for files ending in and an extension with its dot. A cap opens with Never call or Do not call, the tool's name, more than, a count, and times, or with Call or Use, the tool's name, at most, a count, and times, or with At most, a count, calls to, and the tool's name. A first step opens with Start with, Always start with, Begin with, Always begin with, or The first call must be, followed by the tool's name. Every other rule is reported unmeasured, with the count published, and nothing is scored by guesswork. Do not ever use Grep states the same prohibition in other words and stands unmeasured.

A path prohibition is exercised by any call whose input strings contain the path, whatever tool made the call, so a call that only reads the path counts as a violation.

Unheard never writes to its inputs, and it says so when asked to.

```sh
unheard score rules.md tapes -o rules.md
```

```text
error, unheard never writes to its inputs
```

A missing input is named the same way.

```sh
unheard score missing.md tapes
```

```text
error, no such rules file, missing.md
```

The help text is the whole command surface.

```sh
unheard score --help
```

```text
usage: unheard score [-h] [-o OUTPUT] rules tapes

positional arguments:
  rules
  tapes

options:
  -h, --help            show this help message and exit
  -o OUTPUT, --output OUTPUT
```

## Status

The score command is built and measures all six shapes. It reads flight tapes in the flighttape format, version 1.0, and writes the observations document to stdout or to a file. The document it writes carries its own version as its first key, observations_version, at version 1.0. No other command is built, and no other run format is read.

Closed perfection rounds, 18 of 100. A round counts only when a full cycle of work, audit, review, red team, and approval has closed.

## License

MIT. See LICENSE.
