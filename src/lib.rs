//! `unheard`: obedience scoring for standing agent instructions.
//!
//! It takes a rules file (`rules.md`, `AGENTS.md`, `CLAUDE.md`) and a
//! set of recorded runs in `flighttape` format `1.0`, classifies every
//! checkable rule into one of six deterministic shapes (leaving every
//! other rule explicitly `unmeasured`), and reports exercised and
//! violation counts with canonical Form 1 SHA-256 tape citations.
//!
//! # Example
//!
//! ```
//! use unheard::{classify, parse_rules, Shape, Text};
//!
//! let md = Text::from_str("# Rules\n\n- Never use Grep\n- Keep notes brief\n");
//! let (rules, warnings) = parse_rules(&md).expect("valid rules");
//! assert!(warnings.is_empty());
//! assert_eq!(
//!     classify(&rules[0].text),
//!     Some(Shape::ProhibitTool { tool: Text::from_str("Grep") }),
//! );
//! assert_eq!(classify(&rules[1].text), None);
//! ```

#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
#[cfg(not(target_arch = "wasm32"))]
pub mod completions;
pub mod digest;
pub mod emit;
pub mod failure;
pub mod helptext;
pub mod inventory;
pub mod json;
#[cfg(not(target_arch = "wasm32"))]
pub mod mcp;
pub mod pyrepr;
pub mod render;
pub mod repr_table;
pub mod scoring;
pub mod shapes;
pub mod tapes;
pub mod util;
pub mod value;

pub use crate::digest::{canonical_bytes, digest_of, DigestError};
pub use crate::emit::{dumps_document, Mode};
pub use crate::failure::Failure;
pub use crate::inventory::{parse_rules, Rule};
pub use crate::render::build_inspect_document;
pub use crate::scoring::{exercises, score, Exercise};
pub use crate::shapes::{classify, Shape};
#[cfg(not(target_arch = "wasm32"))]
pub use crate::tapes::{load_tape_file, TapeLoad};
pub use crate::tapes::{parse_tape_str, tape_defects};
pub use crate::value::{Text, Value};

/// The command line entry, in the cli module.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_cli() -> i32 {
    // A generous stack on a spawned thread, the
    // family precedent: parsed values nest as deep
    // as their files, and cloning or dropping a deep
    // value recurses with its depth.
    let child = std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(crate::cli::run_cli)
        .expect("the CLI thread starts");
    child.join().unwrap_or(1)
}
