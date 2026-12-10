# Security Policy

## Supported Versions

Security fixes land on the `0.2.x` release line. Versions prior to `0.2.0` do not receive security patches.

## Security Model

Unheard scores standing rules files against recorded `flighttape` `1.0` JSON files and emits deterministic observation documents. It never modifies its input rules file or tape files (`UH-11`), never executes tools or subprocesses during scoring, performs zero network requests, and holds zero credentials. All CLI file writes use sibling atomic temp files with fresh OS CSPRNG entropy (`/dev/urandom` on Unix, `BCryptGenRandom` on Windows) and resolve-guarded input-write refusals.

## Reporting a Vulnerability

Do not open a public issue for a suspected security vulnerability. Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/unheard/security/advisories/new) with a minimal synthetic rules file and tape snippet, the affected version, and the contract obligation involved. Every report receives an initial review within seven days, and confirmed fixes ship with a regression pin in the test suite before public disclosure.
