# Rust Library and WASM Obedience Lab

## Embedding as a Rust library

`unheard` compiles with a single external runtime crate (`sha2 = "0.10"`) and re-exports its core primitives at the crate root:

```rust
use unheard::{classify, parse_rules, Shape, Text};

let md = Text::from_str("# Rules\n\n- Never use Grep\n");
let (rules, _) = parse_rules(&md).expect("valid rules");
assert_eq!(
    classify(&rules[0].text),
    Some(Shape::ProhibitTool { tool: Text::from_str("Grep") }),
);
```

Full crate documentation is published at [docs.rs/unheard](https://docs.rs/unheard) and hosted alongside this handbook under [api/](api/unheard/index.html).

## Zero-server WASM Obedience Lab

OS-specific modules (`cli`, `completions`, `mcp`, `run_cli`, `load_tape_file`) are gated behind `#[cfg(not(target_arch = "wasm32"))]`, so the full scoring, inventory, shape-matching, tape-validation, and Canonical Form 1 digest engine runs in browser memory via WebAssembly:

- **Live Lab**: [https://david-engelmann.github.io/unheard/playground/](https://david-engelmann.github.io/unheard/playground/)
- Zero backend calls, zero uploads, zero API keys, and five curated synthetic presets.
