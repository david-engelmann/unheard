# Install and 30-Second Quickstart

## Install

Install from Crates.io, `cargo-binstall`, Homebrew, or prebuilt SHA256-verified release archives:

```sh
cargo install unheard --locked
cargo binstall unheard
curl -fsSL https://raw.githubusercontent.com/david-engelmann/unheard/v0.2.0/install.sh | sh
```

Windows PowerShell (`x86_64-pc-windows-msvc`):

```powershell
irm https://raw.githubusercontent.com/david-engelmann/unheard/v0.2.0/install.ps1 | iex
```

Verify the binary:

```sh
unheard --version
```

## 30-Second Quickstart

Clone the repository to run against the bundled synthetic rules and four sample flight tapes (`tape_a.json`, `tape_b.json`, `tape_c_clean.json`, and `tape_d_corrupt.json`):

```sh
git clone https://github.com/david-engelmann/unheard.git
cd unheard
unheard inspect examples/rules.md --format table
unheard score examples/rules.md examples/tapes --format table
```

To emit the canonical `observations_version` `1.0` JSON document (or gate CI on violations with exit `3`):

```sh
unheard score examples/rules.md examples/tapes -o observations.json
unheard score examples/rules.md examples/tapes --fail-on-violations
```
