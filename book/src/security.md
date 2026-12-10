# Security, Privacy, and Contract

## Read-only and atomic guarantees

- **Never writes to inputs (`UH-11`)**: `-o OUTPUT` resolves the output path, rules file, and tapes directory (and checks ancestor containment) before writing, refusing with exit `1` and `error, unheard never writes to its inputs`.
- **CSPRNG atomic temp writes (`UH-58`)**: Temp filenames mix `pid`, wall-clock nanoseconds, counter, retry attempt, and 16 bytes of fresh OS CSPRNG entropy (`/dev/urandom` on Unix with `0o600` mode, `BCryptGenRandom` on Windows).
- **Zero execution and zero network access**: Scoring, inspecting, validating, and MCP serving execute zero subprocesses and make zero network requests.

## Privacy Notice

Unheard processes local Markdown rules files and local `flighttape` `1.0` JSON files strictly on the user's machine (or strictly in browser memory inside the WASM Obedience Lab). No telemetry, analytics, prompts, or tape payloads are collected or transmitted to any remote server.

## Terms of Use

Unheard is open-source software licensed under the MIT License (`LICENSE`). It is provided as-is without warranty of any kind. Users remain responsible for reviewing rule evaluations and compliance gating decisions before applying edits or blocking deployments.

## Contract Reference

Every behavioral invariant from Round 1 (`UH-1`) through Launch Wave 6 (`UH-143`) is specified and test-pinned in [CONTRACT.md](https://github.com/david-engelmann/unheard/blob/main/CONTRACT.md).
