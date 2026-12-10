# Flighttape Validation and Canonical Form 1 Digests

`unheard` reads recorded runs exclusively in the `flighttape` `1.0` format (`UH-5a`, `UH-19`, `UH-20`, `UH-21`).

## Directory walk and strict exclusion discipline

Entries in the tapes directory are read in deterministic code-point order of their filenames. Every file is validated independently before scoring:

1. **File & UTF-8 decoding**: Unreadable files or non-UTF-8 files (strict UTF-8 with no BOM stripping) are excluded with their reason named.
2. **Strict iterative JSON parser**: Rejects nesting beyond `9994` containers, integer literals past `4300` digits, and malformed syntax.
3. **Format & `FT-4` pairing checks**:
   - Top-level value must be a JSON object.
   - `tape_version` must equal `"1.0"`.
   - `run` must be an object.
   - `events` must be a non-empty array with consecutive integer `seq` values starting at `0`.
   - Each event `kind` must belong to the `flighttape` enum (`session_start`, `message`, `tool_call`, `tool_result`, `diff`, `spend`, `note`, `session_end`).
   - Every `tool_call` must carry a non-empty `tool` string and a unique non-empty `call_id` string.
   - Every `tool_result` must cite an earlier `call_id` in `call_id`, and `is_error` (when present) must be a boolean.

Invalid tapes are **never** silently skipped and **never** crash the run: they are recorded in `tapes.excluded` with their `file`, `reason`, and exact `defects` list.

## Canonical Form 1 SHA-256 Digest

Every scored tape is cited in `observations[].quote` by its Canonical Form 1 SHA-256 digest (`FT-26` to `FT-28`):

- Object keys sorted lexicographically by UTF-16 code units.
- Numbers formatted with ECMAScript shortest round-trip digits (`-0` normalized to `0`).
- Zero insignificant whitespace, strict UTF-8 encoding.
- Tapes that fail canonical rendering (non-finite floats, unpaired surrogates, or excessive render depth) are excluded under `cannot be cited under canonical form 1`.
