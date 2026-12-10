# Contributing to Unheard

Thank you for contributing to `unheard`. Read [README.md](README.md) and [CONTRACT.md](CONTRACT.md) before making changes so every pull request preserves the guarantees and honesty discipline of the repository.

## Toolchain and Prerequisites

Install Rust `1.78` or newer (`1.91.1` is pinned in CI) and Python `3.12` or newer. When building the browser WASM playground under `playground/`, also install the `wasm32-unknown-unknown` target and `wasm-pack`.

## Contract-First Workflow

Every behavioral or surface change follows a strict discipline on a dedicated branch targeting `main`:

1. **Contract** states falsifiable obligations in [CONTRACT.md](CONTRACT.md) before feature code lands.
2. **Build** implements the library, CLI, MCP, or documentation change that satisfies the stated obligation without altering existing `UH-1`..`UH-137` behavior.
3. **Tests** adds discriminating unit or integration pins that fail when the claimed behavior is broken.

## Running the Local Gate

Every pull request must pass the full local gate with zero warnings before review:

```sh
python3 scripts/codepoint_scan.py
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo check --target wasm32-unknown-unknown --lib
cargo publish --dry-run --locked
```

## Copy, Typography, and Sanitization Rules

- **Zero em or en dashes** across all tracked text, code, and workflow files (`U+2014` and `U+2013` are rejected by `scripts/codepoint_scan.py`).
- **Strict synthetic inputs** across all tests, fixtures, examples, and documentation. Never include real credentials, personal transcripts, or private machine paths.
- **No bare obedience rates** in output or prose without denominators (`tapes_exercised / tapes_total`, `violations / events_exercised`), and never score unmeasured rules by guesswork.

## Reporting Security Vulnerabilities

Do not open public issues or pull requests for suspected security vulnerabilities. Follow the private disclosure instructions in [SECURITY.md](SECURITY.md) instead.
