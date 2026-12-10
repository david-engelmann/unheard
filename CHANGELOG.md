# Changelog

All notable changes to `unheard` are documented in this file.

## [0.2.1] - 2026-12-09

### Fixed
- **README `Scope and boundaries` table on GitHub & Crates.io**: Replaced `--format github|markdown` with `--format github`, `--format markdown` so the unescaped pipe no longer splits across table columns.
- **`how-it-works` SVG padding**: Shortened Box 3 footer caption in `docs/media/how-it-works-{dark,light}.svg` so text sits comfortably inside the right border.
- **`docs/media/demo.gif` frame 0**: Emit the initial header and `$ unheard inspect` command at `t=0.0` so frame 0 renders immediately without a blank terminal cursor screen.
- **WASM Obedience Lab contrast and Light mode**: Darkened Light mode `--accent` (`#b45309`) for WCAG AA contrast across buttons, active presets, and active tabs, switched Dark mode `.primary` text to dark ink on amber, and added `color-scheme: light` on forced Light mode.

## [0.2.0] - 2026-12-09

### Added
- **Cross-platform 3-OS portability (`UH-138`)**: Platform-conditional `ELOOP` (`62` on Apple/BSD, `40` on Linux) and `ENAMETOOLONG` (`63` vs `36`), plus zero-dependency Windows `BCryptGenRandom` entropy and path handling so atomic `-o OUTPUT` writes work cleanly on Linux, macOS, and Windows.
- **Public Rust library API (`UH-138`)**: Crate-root `pub use` re-exports (`classify`, `Shape`, `parse_rules`, `Rule`, `load_tape_file`, `tape_defects`, `TapeLoad`, `canonical_bytes`, `digest_of`, `score`, `exercises`, `Exercise`, `Value`, `Text`, `Failure`, `dumps_document`, `Mode`) and deterministic release benchmark harness (`examples/bench.rs`).
- **CLI ergonomics and CI gating (`UH-139`)**: Added `-V`/`--version`, `score --format json|table|markdown|github`, `score --fail-on-violations` (exit code `3` when violations > 0), `unheard inspect` (`inspect_version: "1.0"`), `unheard completions <bash|zsh|fish|powershell>`, Draft 2020-12 JSON Schemas (`schema/observations.schema.json`, `schema/inspect.schema.json`), and an expanded multi-tape synthetic example suite under `examples/`.
- **Local read-only MCP server & plugins (`UH-140`)**: Added `unheard mcp` (stdio JSON-RPC 2.0 exposing 4 read-only tools: `inspect_rules`, `score_rules`, `validate_tape`, `list_shapes`), `unheard mcp-config`, multi-client manifests (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`), and `skills/unheard/SKILL.md`.
- **Zero-server WASM Obedience Lab (`UH-141`)**: Enabled `wasm32-unknown-unknown` library compilation and shipped `playground/` with an interactive browser evaluator and five curated synthetic presets.
- **Brand media, 12-chapter handbook & distribution (`UH-142`, `UH-143`)**: Added deterministic `scripts/media/render_assets.py`, real-binary `docs/media/demo.gif`, 12-chapter searchable `mdBook` under `book/`, 5-target release workflow with `crates.io` OIDC publishing, `install.sh`, `install.ps1`, and Homebrew formula under `packaging/homebrew/unheard.rb`.

### Changed
- **Settled `UH-54` description**: Updated `Cargo.toml`, `README.md`, and repository metadata to state the measurement-only boundary cleanly without claiming edit proposals.
- Merged `docs/` and `examples/` starter suite from PR #30.

## [0.1.0] - 2026-11-30

### Completed (Rounds 1 to 22)
- Implemented full Python-parity Rust port of `unheard score` (`UH-1` to `UH-137`) across six checkable rule shapes (`prohibit-tool`, `prohibit-path`, `ordering`, `required-tool`, `cap`, `first`), strict `flighttape 1.0` validation and exclusion reporting, Canonical Form 1 SHA-256 tape digests, and `observations_version: "1.0"` output.
