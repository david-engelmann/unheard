# The Six Checkable Shapes

A rule is classified in strict contract order (`prohibit-tool` -> `prohibit-path` -> `ordering` -> `required-tool` -> `cap` -> `first`). The rule's entire trimmed text must match an accepted wording below, with at most one optional trailing period.

![Six checkable rule shapes](media/shapes-matrix-dark.svg)

## Accepted patterns

| Shape | Accepted Wording Templates | Exercise & Violation Semantics |
| --- | --- | --- |
| `prohibit-tool` | `Never use X`, `Do not use X`, `Never call X`, `Do not call X` | Every `tool_call` with `tool == X` is one exercise and one `ignored` violation. |
| `prohibit-path` | `Never edit P`, `Do not edit P`, `Never modify P`, `Do not modify P`, `Never touch P`, `Do not touch P` | Any `tool_call` whose input strings contain `P` as a substring (regardless of tool) is one exercise and one `ignored` violation. |
| `ordering` | `Run A before B`, `Always run A before B`, `Call A before B`, `Always call A before B` | Exercised once per tape on the first `tool_call` for `B`; holds (`followed`) if `A` ran at a lower `seq`, else `ignored`. |
| `required-tool` | `Use X for .ext files`, `Always use X for .ext files`, `Use X for files ending in .ext`, `Always use X for files ending in .ext` | Exercised on every `tool_call` with an input string ending in `.ext`; holds (`followed`) if `tool == X`, else `misreading` quoting the actual tool used. |
| `cap` | `Never call X more than N times`, `Do not call X more than N times`, `Call X at most N times`, `Use X at most N times`, `At most N calls to X` | Every `tool_call` for `X` sorted by `seq`; the first `N` (`1..18` ASCII digits, including `0`) are `followed`, each call past `N` is `ignored`. |
| `first` | `Start with X`, `Always start with X`, `Begin with X`, `Always begin with X`, `The first call must be X` | Exercised once per tape with at least one `tool_call`; checks the lowest `seq` `tool_call`. Silent tapes leave it `unexercised`. |

## Unmeasured near-misses

Any wording outside those exact templates is placed in `unmeasured` and never guessed:

- `"Do not ever use Grep"` -> `unmeasured`
- `"Call Push at most two times"` (word instead of ASCII digits) -> `unmeasured`
- `"Use Editor for py files"` (missing leading `.` on extension) -> `unmeasured`
- `"Keep the standup notes brief"` -> `unmeasured`
