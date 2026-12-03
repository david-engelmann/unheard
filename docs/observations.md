# The observations document

The score command writes one JSON document, to stdout or to the file named by -o. Its keys come in the order below. The full document for the sample run is [../examples/observations.json](../examples/observations.json).

| Key | Type | Meaning |
| --- | --- | --- |
| observations_version | string | The document's own version, 1.0. It is always the first key |
| observations | array | One entry per instance found, in rule order |
| scores | array | One entry per rule in the rules file, in file order, measured or not |
| unmeasured | array of strings | The rules whose text matches none of the six shapes |
| unmeasured_count | number | The length of the unmeasured list |
| unexercised | array of strings | Measured rules that no tape exercised |
| tapes | object | What happened to each file in the tapes directory |

## observations

| Key | Meaning |
| --- | --- |
| rule | The rule's exact text from the rules file |
| kind | followed, ignored, or misreading |
| quote | The tape digest and event sequence number the observation rests on. A misreading quote ends with used and the tool that was used |

## scores

| Key | Meaning |
| --- | --- |
| rule | The rule's exact text |
| shape | One of the six shape names, or unmeasured |
| tapes_exercised | Tapes with at least one event that exercised the rule |
| tapes_total | Tapes that were scored |
| events_exercised | Events across all tapes that exercised the rule |
| violations | Exercised events that broke the rule |

A score always carries its denominators. Read exercised of total and violations of exercised together. A rule never exercised and a rule never measured are different states, and the document keeps them apart in the unexercised and unmeasured lists.

## tapes

| Key | Meaning |
| --- | --- |
| read | Files read from the tapes directory |
| scored | Files that loaded as tapes and were scored |
| excluded | One entry per file that failed to load, with its file name, the reason, and any defects found |

A file that fails to load is excluded and the run goes on with the rest.

```console
$ mkdir mixed
$ cp examples/tapes/*.json mixed/
$ echo '{nope' > mixed/broken.json
$ unheard score examples/rules.md mixed | grep -A 9 '"tapes": {'
  "tapes": {
    "read": 3,
    "scored": 2,
    "excluded": [
      {
        "file": "broken.json",
        "reason": "the file is not valid JSON",
        "defects": []
      }
    ]
```
