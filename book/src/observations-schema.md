# Observations and Inspect Schemas

Both machine-readable JSON outputs carry explicit schema identifiers and Draft 2020-12 JSON Schemas in `schema/`.

## `observations_version` `1.0` (`unheard score`)

Schema file: [schema/observations.schema.json](https://github.com/david-engelmann/unheard/blob/main/schema/observations.schema.json)

| Key | Type | Description |
| --- | --- | --- |
| `observations_version` | `"1.0"` | Always the first key in the document. |
| `observations` | array | One entry per exercised event (`rule`, `kind`, `quote`) in rule order and tape order. `kind` is `followed`, `ignored`, or `misreading`. |
| `scores` | array | Per distinct rule: `rule`, `shape`, `tapes_exercised`, `tapes_total`, `events_exercised`, `violations`. |
| `unmeasured` | array | Distinct rules matching none of the six checkable shapes. |
| `unmeasured_count` | integer | Length of `unmeasured`. |
| `unexercised` | array | Checkable rules with `events_exercised == 0`. |
| `tapes` | object | `read`, `scored`, and `excluded` (`file`, `reason`, `defects`). |
| `duplicates` | array (optional) | Repeated rule texts (included only when duplicates exist; scored once). |
| `warnings` | array (optional) | Parser warnings such as an unclosed fenced code block. |

## `inspect_version` `1.0` (`unheard inspect`)

Schema file: [schema/inspect.schema.json](https://github.com/david-engelmann/unheard/blob/main/schema/inspect.schema.json)

Returns `inspect_version`, `rules` (`id`, `section`, `line_span`, `rule`, `shape`, `checkable`), `summary` (`total`, `checkable`, `unmeasured`, `duplicates`, `by_shape`), `unmeasured`, and optional `duplicates` / `warnings`.
