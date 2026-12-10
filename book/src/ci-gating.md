# CI Obedience Gating

Use `unheard inspect` and `unheard score` in pull-request pipelines to verify that standing instruction files (`AGENTS.md`, `CLAUDE.md`) remain measurable and obeyed across recorded evaluation tapes.

## GitHub Actions workflow step

```yaml
- name: Check rule obedience
  run: |
    unheard score AGENTS.md eval/tapes --format github --fail-on-violations
```

## PR comment summary

```sh
unheard score AGENTS.md eval/tapes --format markdown -o report.md
```

The Markdown output lists every distinct rule with `tapes_exercised / tapes_total`, `violations / events_exercised`, and collapsible `<details>` citations naming the exact tape SHA-256 digest and event sequence number (`seq`).
