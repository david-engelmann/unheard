# MCP Server and Editor Plugins

`unheard mcp` runs a zero-dependency stdio JSON-RPC 2.0 Model Context Protocol server bounded to 1 MiB per request line.

## Exposed read-only tools

Every tool carries `readOnlyHint: true`, `destructiveHint: false`, `idempotentHint: true`, and `openWorldHint: false`:

| Tool | Inputs | Output |
| --- | --- | --- |
| `inspect_rules` | `rules_markdown` or `rules_path` | `inspect_version: "1.0"` classification report |
| `score_rules` | `rules_path` + `tapes_dir` or inline `rules_markdown` + `tapes` | `observations_version: "1.0"` document |
| `validate_tape` | `tape` object or `tape_path` | `{ valid, digest, defects }` |
| `list_shapes` | none | All six checkable shapes, phrasings, and examples |

## Editor configuration

Generate ready-to-paste snippets for Claude Code, Codex, or Cursor:

```sh
unheard mcp-config claude-code
unheard mcp-config codex
unheard mcp-config cursor
```

Repository plugin manifests ship under `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, and `skills/unheard/SKILL.md`.
