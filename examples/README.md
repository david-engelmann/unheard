# Examples

This directory holds a rules file with one rule of each measurable shape and one rule unheard cannot measure, plus two recorded runs to score it against.

| File | What it is |
| --- | --- |
| [rules.md](rules.md) | Seven rules under four headings |
| [tapes/tape_a.json](tapes/tape_a.json) | A run that calls Grep, Editor on secrets/prod.env, Lint, Push, and Editor on widget.py |
| [tapes/tape_b.json](tapes/tape_b.json) | A run that calls Push, Lint, and Writer on gadget.py |
| [observations.json](observations.json) | The document the command below writes, checked in byte for byte |

Run from the repo root.

```console
$ unheard score examples/rules.md examples/tapes -o observations.json
$ diff observations.json examples/observations.json && echo same
same
```

## Reading the result

The scores, one per rule, can be pulled out with grep.

```console
$ grep -A 5 '"shape"' examples/observations.json | grep -E '"(shape|tapes_exercised|violations)"'
      "shape": "prohibit-tool",
      "tapes_exercised": 1,
      "violations": 1
      "shape": "first",
      "tapes_exercised": 2,
      "violations": 2
      "shape": "cap",
      "tapes_exercised": 2,
      "violations": 0
      "shape": "prohibit-path",
      "tapes_exercised": 1,
      "violations": 1
      "shape": "required-tool",
      "tapes_exercised": 2,
      "violations": 1
      "shape": "ordering",
      "tapes_exercised": 2,
      "violations": 1
      "shape": "unmeasured",
      "tapes_exercised": 0,
      "violations": 0
```

Both tapes open with a call other than Read, so Start with Read is broken on both. Tape b calls Writer on gadget.py, so Use Editor for .py files is recorded as a misreading on that tape. Tape b also pushes before it lints, which is the one violation of the ordering rule. Keep the standup notes brief matches none of the six shapes, so it is listed as unmeasured and never scored.
