//! UH-11, UH-17, UH-24, UH-58. The score command. Unheard
//! never writes to the rules file or the tapes. The
//! parse reproduces the Python's argparse behavior
//! for this grammar byte for byte: its help texts,
//! its error shapes, and the order they fire in.
//! Help fires at the end of the token that carries
//! it; a scan error fires when its token is
//! processed and outranks a pending help; extras
//! are only reported after the required check.
//! Argument tokens are carried as text in the
//! operating system's own decoding (fsdecode), so
//! argument bytes survive as the Python's do.

use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::PathBuf;

use crate::completions::{script_for, SUPPORTED_SHELLS};
use crate::digest::digest_of;
use crate::emit::{dumps_document, Mode};
use crate::failure::Failure;
use crate::helptext::*;
use crate::inventory::parse_rules;
use crate::mcp::{mcp_config_for, run_stdio_server, SUPPORTED_CLIENTS};
use crate::pyrepr::repr_text;
use crate::render::{
    build_inspect_document, render_inspect_table, render_score_github, render_score_markdown,
    render_score_table, total_violations,
};
use crate::scoring::score;
use crate::tapes::{load_tape_file, TapeLoad};
#[cfg(unix)]
use crate::util::ELOOP;
use crate::util::{decode_utf8_sig, fsdecode_units, scalars_of, stderr_render};
use crate::value::{Text, Value};

/// One argument token: its text, and its decoded
/// scalars for the parser's character work.
struct Token {
    text: Text,
    scalars: Vec<u32>,
}

impl Token {
    fn from_units(units: Vec<u16>) -> Token {
        let scalars = scalars_of(&units);
        Token {
            text: Text::from_units(units),
            scalars,
        }
    }

    fn rendered(&self) -> String {
        stderr_render(self.text.units())
    }
}

/// Whether a token is shaped like an option: it
/// starts with a dash, is not a bare dash, and does
/// not look like a negative number (no option in
/// this grammar takes one, so argparse lets those
/// through as values).
fn option_shaped(token: &Token) -> bool {
    let scalars = &token.scalars;
    if scalars.len() < 2 || scalars[0] != '-' as u32 {
        return false;
    }
    !is_negative_number(&scalars[1..])
}

/// argparse's negative number matcher, the full
/// token pattern ^-\d+$|^-\d*\.\d+$ with \d a
/// Unicode decimal digit: a token matching it
/// whole is a value, never an option.
fn is_negative_number(rest: &[u32]) -> bool {
    let digit = |c: &u32| crate::util::decimal_digit(*c).is_some();
    if !rest.is_empty() && rest.iter().all(digit) {
        return true;
    }
    match rest.iter().position(|c| *c == '.' as u32) {
        Some(dot) => {
            let (before, after) = (&rest[..dot], &rest[dot + 1..]);
            !after.is_empty() && before.iter().all(digit) && after.iter().all(digit)
        }
        None => false,
    }
}

fn scalars_of_str(text: &str) -> Vec<u32> {
    text.chars().map(|ch| ch as u32).collect()
}

/// Split a long-option token at its first '=': the
/// name's scalars, and the glued value's text when
/// an '=' is present.
fn split_long(token: &Token) -> (&[u32], Option<Text>) {
    match token.scalars.iter().position(|c| *c == '=' as u32) {
        Some(at) => {
            let units = token.text.units();
            let unit_at = crate::util::unit_offset(units, at);
            (
                &token.scalars[..at],
                Some(Text::from_units(units[unit_at + 1..].to_vec())),
            )
        }
        None => (&token.scalars[..], None),
    }
}

/// The text of a token from a scalar index on, for
/// the value glued behind a short option letter or
/// an '=' in a short cluster.
fn text_from_scalar(token: &Token, scalar_index: usize) -> Text {
    let units = token.text.units();
    let unit_at = crate::util::unit_offset(units, scalar_index);
    Text::from_units(units[unit_at..].to_vec())
}

/// The outcome of matching a long-option name
/// against a level's option set.
enum LongMatch {
    Exact(&'static str),
    Unique(&'static str),
    Ambiguous(Vec<&'static str>),
    None,
}

fn match_long(name: &[u32], options: &[&'static str]) -> LongMatch {
    let mut candidates: Vec<&'static str> = Vec::new();
    for option in options {
        let full = scalars_of_str(option);
        if full == name {
            return LongMatch::Exact(option);
        }
        if full.len() > name.len() && full[..name.len()] == *name {
            candidates.push(option);
        }
    }
    match candidates.len() {
        0 => LongMatch::None,
        1 => LongMatch::Unique(candidates[0]),
        _ => LongMatch::Ambiguous(candidates),
    }
}

enum ParseOutcome {
    Run(Box<SubParsed>),
    Exit(i32),
}

/// Write bytes to stdout under its lock, reporting
/// only whether the write and its flush landed.
fn write_stdout(bytes: &[u8]) -> Result<(), std::io::Error> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(bytes).and_then(|_| handle.flush())
}

/// Write bytes to stderr under its lock, reporting
/// only whether the write and its flush landed.
fn write_stderr(bytes: &[u8]) -> Result<(), std::io::Error> {
    let stderr = std::io::stderr();
    let mut handle = stderr.lock();
    handle.write_all(bytes).and_then(|_| handle.flush())
}

/// The "error, ..." line's destination: stderr, or
/// stdout when stderr was closed at launch (the
/// Python backs a missing standard stream with the
/// surviving one, so its reports migrate there). A
/// failed write is dropped at this seam; the caller
/// keeps the exit its own rule assigns.
fn report_error(line: &str) {
    let mut bytes = line.as_bytes().to_vec();
    bytes.push(b'\n');
    if crate::util::closed_at_launch(2) {
        let _ = write_stdout(&bytes);
    } else {
        let _ = write_stderr(&bytes);
    }
}

fn parse_error(usage: &str, prog: &str, message: &str) -> ParseOutcome {
    let text = format!("{usage}\n{prog}: error: {message}\n");
    if crate::util::closed_at_launch(2) {
        // With stderr closed at launch the Python's
        // usage line migrates to stdout and its
        // error line is lost in the fallback stream;
        // the exit stays 2.
        let _ = write_stdout(format!("{usage}\n").as_bytes());
        return ParseOutcome::Exit(2);
    }
    match write_stderr(text.as_bytes()) {
        Ok(()) => ParseOutcome::Exit(2),
        // A usage that cannot be delivered collapses
        // to 1 where the Python's shutdown flush
        // failure gives 120 (the flush class, named
        // in the dossier).
        Err(_) => ParseOutcome::Exit(1),
    }
}

/// Print a help text the guarded way: a broken
/// stream is a caught write error with exit 1,
/// never a panic (the shutdown flush class, named
/// in the dossier). With stdout closed at launch
/// the help migrates to stderr and still exits 0,
/// as the Python's does.
fn print_help(text: &str) -> ParseOutcome {
    if crate::util::closed_at_launch(1) {
        return match write_stderr(text.as_bytes()) {
            Ok(()) => ParseOutcome::Exit(0),
            Err(_) => ParseOutcome::Exit(1),
        };
    }
    match write_stdout(text.as_bytes()) {
        Ok(()) => ParseOutcome::Exit(0),
        Err(error) => {
            report_error(&format!("error, {}", os_error_text(&error)));
            ParseOutcome::Exit(1)
        }
    }
}

struct SubParsed {
    command: &'static str,
    positionals: Vec<Text>,
    values: Vec<(&'static str, Text)>,
}

impl SubParsed {
    fn get_text(&self, canonical: &str) -> Option<Text> {
        self.values
            .iter()
            .rev()
            .find_map(|(name, value)| (*name == canonical).then(|| value.clone()))
    }

    fn has_flag(&self, canonical: &str) -> bool {
        self.values.iter().any(|(name, _)| *name == canonical)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum OptKind {
    Help,
    Value,
    Flag,
}

struct OptSpec {
    canonical: &'static str,
    label: &'static str,
    kind: OptKind,
    short: Option<char>,
}

struct SubSpec {
    command: &'static str,
    usage: &'static str,
    prog: &'static str,
    help: &'static str,
    positionals: &'static [&'static str],
    options: &'static [OptSpec],
    /// The required arguments in definition order:
    /// (label, is_positional).
    required: &'static [(&'static str, bool)],
}

const HELP_OPT: OptSpec = OptSpec {
    canonical: "--help",
    label: "-h/--help",
    kind: OptKind::Help,
    short: Some('h'),
};

const OUTPUT_OPT: OptSpec = OptSpec {
    canonical: "--output",
    label: "-o/--output",
    kind: OptKind::Value,
    short: Some('o'),
};

const FORMAT_OPT: OptSpec = OptSpec {
    canonical: "--format",
    label: "--format",
    kind: OptKind::Value,
    short: None,
};

const FAIL_ON_VIOLATIONS_OPT: OptSpec = OptSpec {
    canonical: "--fail-on-violations",
    label: "--fail-on-violations",
    kind: OptKind::Flag,
    short: None,
};

const SCORE_SPEC: SubSpec = SubSpec {
    command: "score",
    usage: SCORE_USAGE,
    prog: "unheard score",
    help: SCORE_HELP,
    positionals: &["rules", "tapes"],
    options: &[HELP_OPT, OUTPUT_OPT, FORMAT_OPT, FAIL_ON_VIOLATIONS_OPT],
    required: &[("rules", true), ("tapes", true)],
};

const INSPECT_SPEC: SubSpec = SubSpec {
    command: "inspect",
    usage: INSPECT_USAGE,
    prog: "unheard inspect",
    help: INSPECT_HELP,
    positionals: &["rules"],
    options: &[HELP_OPT, OUTPUT_OPT, FORMAT_OPT],
    required: &[("rules", true)],
};

const COMPLETIONS_SPEC: SubSpec = SubSpec {
    command: "completions",
    usage: COMPLETIONS_USAGE,
    prog: "unheard completions",
    help: COMPLETIONS_HELP,
    positionals: &["shell"],
    options: &[HELP_OPT],
    required: &[("shell", true)],
};

const MCP_SPEC: SubSpec = SubSpec {
    command: "mcp",
    usage: MCP_USAGE,
    prog: "unheard mcp",
    help: MCP_HELP,
    positionals: &[],
    options: &[HELP_OPT],
    required: &[],
};

const MCP_CONFIG_SPEC: SubSpec = SubSpec {
    command: "mcp-config",
    usage: MCP_CONFIG_USAGE,
    prog: "unheard mcp-config",
    help: MCP_CONFIG_HELP,
    positionals: &["client"],
    options: &[HELP_OPT],
    required: &[("client", true)],
};

/// Take the value for an option: a glued form wins,
/// else the next token, which an option-shaped
/// token can never be. On success `index` still
/// points at the option token; the caller advances
/// past both.
fn take_value(
    spec: &SubSpec,
    tokens: &[Token],
    index: &mut usize,
    glued: Option<Text>,
    opt: &OptSpec,
) -> Result<Text, ParseOutcome> {
    if let Some(value) = glued {
        return Ok(value);
    }
    match tokens.get(*index + 1) {
        Some(next) if !option_shaped(next) => {
            *index += 1;
            Ok(next.text.clone())
        }
        _ => Err(parse_error(
            spec.usage,
            spec.prog,
            &format!("argument {}: expected one argument", opt.label),
        )),
    }
}

/// A short cluster token's outcome.
enum ClusterFlow {
    /// The token is an extra.
    Extra,
    /// The token was consumed with nothing recorded.
    Skip,
    /// Values were recorded from the cluster.
    Recorded,
    /// The parse ends here.
    Exit(ParseOutcome),
}

/// Read a short cluster. A first letter the command
/// does not know makes the whole token an extra.
/// Help fires when the token ends, unless a scan
/// error in it fired first; a value letter takes
/// the rest of the cluster as its glued value, or
/// the next token when the cluster ends there.
fn short_cluster(
    spec: &SubSpec,
    tokens: &[Token],
    index: &mut usize,
    values: &mut Vec<(&'static str, Text)>,
) -> ClusterFlow {
    let token = &tokens[*index];
    let cluster = &token.scalars[1..];
    let first = cluster[0] as u8 as char;
    let known = spec.options.iter().any(|opt| opt.short == Some(first));
    if !known {
        return ClusterFlow::Extra;
    }
    let mut help_pending = false;
    let mut recorded = false;
    let mut at = 0usize;
    while at < cluster.len() {
        let letter = cluster[at] as u8 as char;
        if letter == 'h' {
            if cluster.get(at + 1) == Some(&('=' as u32)) {
                let value = text_from_scalar(token, at + 3);
                return ClusterFlow::Exit(parse_error(
                    spec.usage,
                    spec.prog,
                    &format!(
                        "argument -h/--help: ignored explicit argument {}",
                        repr_text(&value)
                    ),
                ));
            }
            help_pending = true;
            at += 1;
            continue;
        }
        let opt = spec
            .options
            .iter()
            .find(|opt| opt.short == Some(letter) && opt.kind != OptKind::Help);
        match opt {
            Some(opt) if opt.kind == OptKind::Flag => {
                if cluster.get(at + 1) == Some(&('=' as u32)) {
                    let value = text_from_scalar(token, at + 3);
                    return ClusterFlow::Exit(parse_error(
                        spec.usage,
                        spec.prog,
                        &format!(
                            "argument {}: ignored explicit argument {}",
                            opt.label,
                            repr_text(&value)
                        ),
                    ));
                }
                values.push((opt.canonical, Text::from_str("true")));
                recorded = true;
                at += 1;
            }
            Some(opt) => {
                let rest = &cluster[at + 1..];
                let glued = if rest.is_empty() {
                    None
                } else if rest[0] == '=' as u32 {
                    Some(text_from_scalar(token, at + 3))
                } else {
                    Some(text_from_scalar(token, at + 2))
                };
                match take_value(spec, tokens, index, glued, opt) {
                    Ok(value) => {
                        values.push((opt.canonical, value));
                        recorded = true;
                    }
                    Err(outcome) => return ClusterFlow::Exit(outcome),
                }
                // A value letter ends the cluster.
                at = cluster.len();
            }
            None => {
                // A letter the command does not know,
                // after known letters: where a help
                // letter already stands in the cluster
                // the help fires (argparse takes the
                // help action as the cluster is read);
                // otherwise argparse reads the whole
                // token as unrecognized.
                if help_pending {
                    return ClusterFlow::Exit(print_help(spec.help));
                }
                return ClusterFlow::Extra;
            }
        }
    }
    if help_pending {
        return ClusterFlow::Exit(print_help(spec.help));
    }
    if recorded {
        return ClusterFlow::Recorded;
    }
    ClusterFlow::Skip
}

fn parse_sub(spec: &'static SubSpec, tokens: &[Token], top_extras: &[Text]) -> ParseOutcome {
    let candidates: Vec<&'static str> = spec.options.iter().map(|opt| opt.canonical).collect();
    let mut positionals: Vec<Text> = Vec::new();
    let mut extras: Vec<Text> = top_extras.to_vec();
    let mut values: Vec<(&'static str, Text)> = Vec::new();
    let mut separated = false;
    let mut index = 0usize;

    fn push_positional(
        token: &Text,
        spec: &SubSpec,
        positionals: &mut Vec<Text>,
        extras: &mut Vec<Text>,
    ) {
        if positionals.len() < spec.positionals.len() {
            positionals.push(token.clone());
        } else {
            extras.push(token.clone());
        }
    }

    while index < tokens.len() {
        let token = &tokens[index];
        if separated {
            push_positional(&token.text, spec, &mut positionals, &mut extras);
            index += 1;
            continue;
        }
        if token.scalars == scalars_of_str("--") {
            // The separator is consumed wherever it
            // stands; what follows it is positional,
            // and overflows to the extras on its own.
            separated = true;
            index += 1;
            continue;
        }
        if token.scalars.len() >= 2
            && token.scalars[0] == '-' as u32
            && token.scalars[1] == '-' as u32
        {
            let (name, glued) = split_long(token);
            let chosen = match match_long(name, &candidates) {
                LongMatch::Exact(option) | LongMatch::Unique(option) => option,
                LongMatch::Ambiguous(matches) => {
                    return parse_error(
                        spec.usage,
                        spec.prog,
                        &format!(
                            "ambiguous option: {} could match {}",
                            token.rendered(),
                            matches.join(", ")
                        ),
                    );
                }
                LongMatch::None => {
                    extras.push(token.text.clone());
                    index += 1;
                    continue;
                }
            };
            let opt = spec
                .options
                .iter()
                .find(|opt| opt.canonical == chosen)
                .expect("a spec option");
            if opt.kind == OptKind::Help {
                if let Some(value) = glued {
                    return parse_error(
                        spec.usage,
                        spec.prog,
                        &format!(
                            "argument -h/--help: ignored explicit argument {}",
                            repr_text(&value)
                        ),
                    );
                }
                return print_help(spec.help);
            }
            if opt.kind == OptKind::Flag {
                if let Some(value) = glued {
                    return parse_error(
                        spec.usage,
                        spec.prog,
                        &format!(
                            "argument {}: ignored explicit argument {}",
                            opt.label,
                            repr_text(&value)
                        ),
                    );
                }
                values.push((opt.canonical, Text::from_str("true")));
                index += 1;
                continue;
            }
            match take_value(spec, tokens, &mut index, glued, opt) {
                Ok(value) => values.push((opt.canonical, value)),
                Err(outcome) => return outcome,
            }
            index += 1;
            continue;
        }
        if option_shaped(token) {
            match short_cluster(spec, tokens, &mut index, &mut values) {
                ClusterFlow::Extra => {
                    extras.push(token.text.clone());
                    index += 1;
                    continue;
                }
                ClusterFlow::Skip | ClusterFlow::Recorded => {
                    index += 1;
                    continue;
                }
                ClusterFlow::Exit(outcome) => return outcome,
            }
        }
        push_positional(&token.text, spec, &mut positionals, &mut extras);
        index += 1;
    }

    let mut missing: Vec<&str> = Vec::new();
    for (label, is_positional) in spec.required {
        if *is_positional {
            let at = spec
                .positionals
                .iter()
                .position(|name| name == label)
                .expect("a spec positional");
            if positionals.len() <= at {
                missing.push(label);
            }
        } else if !values.iter().any(|(name, _)| name == label) {
            missing.push(label);
        }
    }
    if !missing.is_empty() {
        return parse_error(
            spec.usage,
            spec.prog,
            &format!(
                "the following arguments are required: {}",
                missing.join(", ")
            ),
        );
    }
    if !extras.is_empty() {
        let rendered: Vec<String> = extras.iter().map(|t| stderr_render(t.units())).collect();
        return parse_error(
            TOP_USAGE,
            "unheard",
            &format!("unrecognized arguments: {}", rendered.join(" ")),
        );
    }
    ParseOutcome::Run(Box::new(SubParsed {
        command: spec.command,
        positionals,
        values,
    }))
}

/// Parse the top level: help, version, the command word,
/// and the held extras an unknown token becomes.
fn parse_top(tokens: &[Token]) -> ParseOutcome {
    let mut extras: Vec<Text> = Vec::new();
    let mut index = 0usize;
    let version_text = format!("unheard {}\n", env!("CARGO_PKG_VERSION"));
    while index < tokens.len() {
        let token = &tokens[index];
        if token.scalars.len() >= 2
            && token.scalars[0] == '-' as u32
            && token.scalars[1] == '-' as u32
            && token.scalars != scalars_of_str("--")
        {
            let (name, glued) = split_long(token);
            match match_long(name, &["--help", "--version"]) {
                LongMatch::Exact("--help") | LongMatch::Unique("--help") => {
                    if let Some(value) = glued {
                        return parse_error(
                            TOP_USAGE,
                            "unheard",
                            &format!(
                                "argument -h/--help: ignored explicit argument {}",
                                repr_text(&value)
                            ),
                        );
                    }
                    return print_help(TOP_HELP);
                }
                LongMatch::Exact("--version") | LongMatch::Unique("--version") => {
                    if let Some(value) = glued {
                        return parse_error(
                            TOP_USAGE,
                            "unheard",
                            &format!(
                                "argument -V/--version: ignored explicit argument {}",
                                repr_text(&value)
                            ),
                        );
                    }
                    return print_help(&version_text);
                }
                _ => {
                    extras.push(token.text.clone());
                    index += 1;
                    continue;
                }
            }
        }
        if token.scalars == scalars_of_str("--") || !option_shaped(token) {
            if token.scalars == scalars_of_str("--") && index == tokens.len() - 1 {
                break;
            }
            if token.text.units() == Text::from_str("score").units() {
                return parse_sub(&SCORE_SPEC, &tokens[index + 1..], &extras);
            }
            if token.text.units() == Text::from_str("inspect").units() {
                return parse_sub(&INSPECT_SPEC, &tokens[index + 1..], &extras);
            }
            if token.text.units() == Text::from_str("completions").units() {
                return parse_sub(&COMPLETIONS_SPEC, &tokens[index + 1..], &extras);
            }
            if token.text.units() == Text::from_str("mcp").units() {
                return parse_sub(&MCP_SPEC, &tokens[index + 1..], &extras);
            }
            if token.text.units() == Text::from_str("mcp-config").units() {
                return parse_sub(&MCP_CONFIG_SPEC, &tokens[index + 1..], &extras);
            }
            return parse_error(
                TOP_USAGE,
                "unheard",
                &format!(
                    "argument command: invalid choice: {} (choose from 'score', 'inspect', 'completions', 'mcp', 'mcp-config')",
                    repr_text(&token.text)
                ),
            );
        }
        if token.scalars[1] == 'h' as u32 {
            if token.scalars.get(2) == Some(&('=' as u32)) {
                let value = text_from_scalar(token, 3);
                return parse_error(
                    TOP_USAGE,
                    "unheard",
                    &format!(
                        "argument -h/--help: ignored explicit argument {}",
                        repr_text(&value)
                    ),
                );
            }
            return print_help(TOP_HELP);
        }
        if token.scalars[1] == 'V' as u32 {
            if token.scalars.get(2) == Some(&('=' as u32)) {
                let value = text_from_scalar(token, 3);
                return parse_error(
                    TOP_USAGE,
                    "unheard",
                    &format!(
                        "argument -V/--version: ignored explicit argument {}",
                        repr_text(&value)
                    ),
                );
            }
            return print_help(&version_text);
        }
        extras.push(token.text.clone());
        index += 1;
    }
    parse_error(
        TOP_USAGE,
        "unheard",
        "the following arguments are required: command",
    )
}

/// The Python's str of a path argument: pathlib's
/// normalization, redundant separators and dot
/// components dropped, a doubled leading separator
/// kept, and an empty path read as the dot.
fn normalize_path(units: &[u16]) -> Vec<u16> {
    let scalars = scalars_of(units);
    let leading = scalars.iter().take_while(|scalar| **scalar == 0x2F).count();
    let mut parts: Vec<&[u32]> = Vec::new();
    for part in scalars.split(|scalar| *scalar == 0x2F) {
        if part.is_empty() || part == [0x2E] {
            continue;
        }
        parts.push(part);
    }
    if parts.is_empty() {
        return if leading > 0 { vec![0x2F] } else { vec![0x2E] }
            .into_iter()
            .map(|unit| unit as u16)
            .collect();
    }
    let mut out: Vec<u32> = Vec::new();
    if leading == 2 {
        out.extend_from_slice(&[0x2F, 0x2F]);
    } else if leading > 0 {
        out.push(0x2F);
    }
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            out.push(0x2F);
        }
        out.extend_from_slice(part);
    }
    crate::util::text_from_scalars(&out).units().to_vec()
}

/// A path resolved the way pathlib's resolve
/// reads (UH-25): the interpreter's realpath walk,
/// component by component over the resolved
/// prefix. A component that is a symlink hands
/// the walk its target spelling, resolved against
/// the prefix the link stands in, and the walk
/// continues against the splice, however long the
/// chain; a dangling final link therefore lands
/// the resolution on its target spelling rather
/// than on its own name. A dot component drops
/// and a dot-dot pops the component before it in
/// the resolved prefix, whatever kind of
/// component that is, so a loop component a
/// following dot-dot cancels never survives to be
/// followed. A link met again while its own
/// resolution is still open is a loop: the walk
/// leaves that component and the rest of the
/// spelling standing in the result unresolved.
/// The walk itself raises nothing. Two failures
/// end a resolution, both read by the output
/// guard as the interpreter's crash (UH-17,
/// UH-24). One is depth: the interpreter runs the
/// walk recursively, one frame per nested
/// splice, and a call nested past the budget
/// below raises RecursionError out of resolve(),
/// so the walk fails there too. The other is the
/// closing stat of resolve(): the finished path
/// is stat'ed whole, and the ELOOP the kernel
/// reports there fails the resolution outright.
/// No other stat failure fails it.
/// The walk's recursion budget (UH-25a): at the
/// shipped CLI the interpreter's default
/// recursion limit leaves room for 990 nested
/// splices, and the 991st raises RecursionError.
/// The count is of nesting depth, not of splices
/// in total: the top call of a resolution stands
/// at depth 0 and each splice's call stands one
/// deeper, so a spelling carrying two sequential
/// chains nests only as deep as the deeper one.
#[cfg(unix)]
const MAX_WALK_DEPTH: usize = 990;

/// os.path.join on byte strings: an absolute
/// second part stands alone, an empty or
/// separator-ending first part takes the second
/// as it is, anything else joins on a separator.
#[cfg(unix)]
fn join_bytes(first: &[u8], second: &[u8]) -> Vec<u8> {
    if second.first() == Some(&0x2F) {
        return second.to_vec();
    }
    let mut out = first.to_vec();
    if !out.is_empty() && !out.ends_with(b"/") {
        out.push(0x2F);
    }
    out.extend_from_slice(second);
    out
}

/// os.path.split on byte strings: the head is
/// everything up to the last separator, trailing
/// separators stripped unless the head is nothing
/// but separators, and the tail is what follows.
#[cfg(unix)]
fn split_bytes(path: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let index = path
        .iter()
        .rposition(|byte| *byte == 0x2F)
        .map_or(0, |i| i + 1);
    let (mut head, tail) = (path[..index].to_vec(), path[index..].to_vec());
    if !head.is_empty() && !head.iter().all(|byte| *byte == 0x2F) {
        while head.ends_with(b"/") {
            head.pop();
        }
    }
    (head, tail)
}

/// A transient path over raw bytes, for the
/// walk's stats and link reads.
#[cfg(unix)]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    crate::util::os_path_from_units(&fsdecode_units(bytes))
}

/// The interpreter's realpath walk itself
/// (posixpath._joinrealpath with strict=False):
/// `path` is the resolved prefix, `rest` the
/// spelling still to walk, and `seen` the links
/// already met, an open entry (None) marking a
/// resolution still in progress and a finished
/// one carrying its result. `depth` is the
/// nesting of this call, the top call of a
/// resolution standing at 0; a call entered past
/// MAX_WALK_DEPTH aborts the walk, read here as
/// None, the way the interpreter's RecursionError
/// aborts the resolution (UH-25a). Returns the
/// resolved prefix and whether the walk
/// completed; a link whose target bytes cannot
/// be read aborts the walk the way the
/// interpreter's uncaught raise does, likewise
/// read as None.
#[cfg(unix)]
fn joinrealpath(
    mut path: Vec<u8>,
    rest: Vec<u8>,
    seen: &mut std::collections::HashMap<Vec<u8>, Option<Vec<u8>>>,
    depth: usize,
) -> Option<(Vec<u8>, bool)> {
    if depth > MAX_WALK_DEPTH {
        return None;
    }
    let mut rest: &[u8] = &rest;
    if rest.first() == Some(&0x2F) {
        rest = &rest[1..];
        path = vec![0x2F];
    }
    while !rest.is_empty() {
        let (name, tail) = match rest.iter().position(|byte| *byte == 0x2F) {
            Some(index) => (&rest[..index], &rest[index + 1..]),
            None => (rest, &rest[rest.len()..]),
        };
        rest = tail;
        if name.is_empty() || name == b"." {
            continue;
        }
        if name == b".." {
            if !path.is_empty() {
                let (head, popped) = split_bytes(&path);
                path = head;
                if popped == b".." {
                    path = join_bytes(&join_bytes(&path, b".."), b"..");
                }
            } else {
                path = b"..".to_vec();
            }
            continue;
        }
        let newpath = join_bytes(&path, name);
        let is_link = match std::fs::symlink_metadata(path_from_bytes(&newpath)) {
            Ok(meta) => meta.file_type().is_symlink(),
            Err(_) => false,
        };
        if !is_link {
            path = newpath;
            continue;
        }
        if let Some(cached) = seen.get(&newpath) {
            match cached {
                Some(resolved) => {
                    path = resolved.clone();
                    continue;
                }
                None => return Some((join_bytes(&newpath, rest), false)),
            }
        }
        seen.insert(newpath.clone(), None);
        let target = match std::fs::read_link(path_from_bytes(&newpath)) {
            Ok(target) => crate::util::os_bytes(target.as_os_str()),
            Err(_) => return None,
        };
        let (resolved, ok) = joinrealpath(path, target, seen, depth + 1)?;
        if !ok {
            return Some((join_bytes(&resolved, rest), false));
        }
        seen.insert(newpath, Some(resolved.clone()));
        path = resolved;
    }
    Some((path, true))
}

/// The guard's resolve: a relative spelling is
/// anchored at the working directory before the
/// walk. A working directory that cannot be read
/// (a deleted cwd) fails the resolution, read as
/// None, the way the interpreter's uncaught raise
/// out of getcwd aborts its resolve (UH-28); an
/// absolute spelling never consults it.
#[cfg(unix)]
fn resolve_units(units: &[u16]) -> Option<Vec<u16>> {
    let raw = crate::util::os_path_from_units(units);
    let absolute = if raw.is_absolute() {
        raw
    } else {
        std::env::current_dir().ok()?.join(raw)
    };
    let spelling = crate::util::os_bytes(absolute.as_os_str());
    let mut seen = std::collections::HashMap::new();
    let (resolved, _ok) = joinrealpath(Vec::new(), spelling, &mut seen, 0)?;
    let units = fsdecode_units(&resolved);
    let scalars = scalars_of(&units);
    let mut parts: Vec<&[u32]> = Vec::new();
    for part in scalars.split(|scalar| *scalar == 0x2F) {
        if part.is_empty() || part == [0x2E] {
            continue;
        }
        if part == [0x2E, 0x2E] {
            parts.pop();
            continue;
        }
        parts.push(part);
    }
    let mut out: Vec<u32> = vec![0x2F];
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            out.push(0x2F);
        }
        out.extend_from_slice(part);
    }
    let finished = crate::util::text_from_scalars(&out).units().to_vec();
    // The closing stat of resolve(): only the
    // kernel's loop report fails the resolution.
    if let Err(error) = std::fs::metadata(crate::util::os_path_from_units(&finished)) {
        if error.raw_os_error() == Some(ELOOP) {
            return None;
        }
    }
    Some(finished)
}

#[cfg(not(unix))]
fn lexical_normalize_path(path: &std::path::Path) -> PathBuf {
    use std::path::Component;
    let mut prefix: Option<std::ffi::OsString> = None;
    let mut has_root = false;
    let mut stack: Vec<std::ffi::OsString> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(p) => prefix = Some(p.as_os_str().to_os_string()),
            Component::RootDir => {
                has_root = true;
                stack.clear();
            }
            Component::CurDir => {}
            Component::ParentDir => {
                stack.pop();
            }
            Component::Normal(s) => stack.push(s.to_os_string()),
        }
    }
    let mut out = PathBuf::new();
    if let Some(p) = prefix {
        out.push(p);
    }
    if has_root {
        out.push(std::path::MAIN_SEPARATOR_STR);
    }
    for part in stack {
        out.push(part);
    }
    out
}

#[cfg(not(unix))]
fn resolve_units(units: &[u16]) -> Option<Vec<u16>> {
    let raw = crate::util::os_path_from_units(units);
    let abs = if raw.is_absolute() {
        raw
    } else {
        std::env::current_dir().ok()?.join(raw)
    };
    let norm = lexical_normalize_path(&abs);
    let mut existing = norm.as_path();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let base_resolved = loop {
        if let Ok(canon) = std::fs::canonicalize(existing) {
            break canon;
        }
        match (existing.parent(), existing.file_name()) {
            (Some(p), Some(name)) => {
                tail.push(name.to_os_string());
                existing = p;
            }
            _ => break norm.clone(),
        }
    };
    let mut full = base_resolved;
    for part in tail.into_iter().rev() {
        full.push(part);
    }
    let mut text = full.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = text.strip_prefix("//?/") {
        text = stripped.to_string();
    }
    #[cfg(windows)]
    {
        text = text.to_lowercase();
    }
    Some(text.encode_utf16().collect())
}

/// Whether one resolved path stands strictly above
/// another: the tapes directory among the output's
/// parents, read component by component.
fn is_ancestor(ancestor: &[u16], path: &[u16]) -> bool {
    let anc: Vec<&[u16]> = ancestor
        .split(|unit| *unit == 0x2F)
        .filter(|part| !part.is_empty())
        .collect();
    let parts: Vec<&[u16]> = path
        .split(|unit| *unit == 0x2F)
        .filter(|part| !part.is_empty())
        .collect();
    anc.len() < parts.len() && parts[..anc.len()] == anc[..]
}

static TEMP_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// posixpath.normpath over an absolute spelling
/// (UH-36): exactly two leading separators stand
/// as the anchor and any other leading run reads
/// as one; empty and dot components drop, and a
/// dot-dot pops the component before it, a pop
/// at the root dropping. No link is read: the
/// normalization is lexical, the way mkstemp's
/// abspath reads its directory.
#[cfg(unix)]
fn normpath_bytes(path: &[u8]) -> Vec<u8> {
    let leading = path.iter().take_while(|byte| **byte == 0x2F).count();
    let anchor: &[u8] = if leading == 2 { b"//" } else { b"/" };
    let mut kept: Vec<&[u8]> = Vec::new();
    for part in path.split(|byte| *byte == 0x2F) {
        if part.is_empty() || part == b"." {
            continue;
        }
        if part == b".." {
            kept.pop();
            continue;
        }
        kept.push(part);
    }
    let mut out = anchor.to_vec();
    for (index, part) in kept.iter().enumerate() {
        if index > 0 {
            out.push(0x2F);
        }
        out.extend_from_slice(part);
    }
    out
}

/// The lexical absolutization mkstemp performs
/// on its directory (UH-36, UH-37): an absolute
/// parent is normalized as it stands and never
/// consults the working directory; a relative
/// parent is joined to the working directory
/// first, and a working directory that cannot
/// be read fails the step, the way mkstemp's
/// own raise fails the oracle's write.
#[cfg(unix)]
fn lexical_abspath(parent: &[u8]) -> Option<Vec<u8>> {
    let joined = if parent.first() == Some(&0x2F) {
        parent.to_vec()
    } else {
        let cwd = std::env::current_dir().ok()?;
        join_bytes(&crate::util::os_bytes(cwd.as_os_str()), parent)
    };
    Some(normpath_bytes(&joined))
}

/// The 16 bytes of operating system entropy one
/// candidate mixes (UH-58): read fresh from
/// /dev/urandom on Unix or BCryptGenRandom on Windows
/// for every candidate. A failed or short read yields
/// None, and the draw fails with it; there is no
/// fallback source.
fn entropy_bytes() -> Option<[u8; 16]> {
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut file = std::fs::File::open("/dev/urandom").ok()?;
        let mut bytes = [0u8; 16];
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(
                h_algorithm: *mut core::ffi::c_void,
                pb_buffer: *mut u8,
                cb_buffer: u32,
                dw_flags: u32,
            ) -> i32;
        }
        let mut bytes = [0u8; 16];
        // SAFETY: `bytes` is a valid mutable 16-byte buffer and
        // BCRYPT_USE_SYSTEM_PREFERRED_RNG (0x00000002) uses the OS CSPRNG.
        let status = unsafe {
            BCryptGenRandom(
                core::ptr::null_mut(),
                bytes.as_mut_ptr(),
                bytes.len() as u32,
                0x0000_0002,
            )
        };
        if status >= 0 {
            Some(bytes)
        } else {
            None
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// The candidate mix (UH-58): the first four
/// bytes of a SHA-256 hash of the process id,
/// the wall-clock nanoseconds since the epoch,
/// the draw counter, the attempt, and the
/// candidate's 16 entropy bytes, each as
/// little-endian bytes in that order, the
/// entropy last, rendered as eight lowercase
/// hexadecimal characters.
fn mix_suffix(pid: u32, nanos: u128, counter: u32, attempt: u32, entropy: &[u8; 16]) -> [u8; 8] {
    let mut hasher = Sha256::new();
    hasher.update(pid.to_le_bytes());
    hasher.update(nanos.to_le_bytes());
    hasher.update(counter.to_le_bytes());
    hasher.update(attempt.to_le_bytes());
    hasher.update(entropy);
    let digest = hasher.finalize();
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 8];
    for i in 0..4 {
        out[2 * i] = HEX[(digest[i] >> 4) as usize];
        out[2 * i + 1] = HEX[(digest[i] & 0xF) as usize];
    }
    out
}

/// The temp candidate's suffix (UH-43,
/// amended by UH-50 and UH-58): exactly eight
/// hexadecimal characters, the mix of
/// mix_suffix over the process id, the
/// wall-clock nanoseconds since the epoch, the
/// draw counter, the attempt, and 16 bytes of
/// operating system entropy read fresh for the
/// candidate. The counter increments on every
/// draw and the attempt on every collision, so
/// no two candidates in a process share a draw;
/// the length is the law UH-42 measured, eight
/// being mkstemp's own suffix width. The clock
/// term is what keeps the draw from being a
/// public function of the process id (UH-49),
/// and the entropy term is what keeps it from
/// being a public function of the process id
/// and a known clock together (UH-58, measured
/// there: under a frozen clock the clock-only
/// mix's 65 candidates were computable from
/// the pid plus the known frozen clock
/// reading, and planting all 65 exhausted the
/// retry loop exactly as the pid-only draw
/// had). A clock that reads before the epoch
/// fails the draw, and an entropy read that
/// fails or comes up short fails it too; either
/// way the write refuses with it (UH-51, UH-58).
fn temp_suffix(counter: u32, attempt: u32) -> Option<[u8; 8]> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let entropy = entropy_bytes()?;
    Some(mix_suffix(
        std::process::id(),
        nanos,
        counter,
        attempt,
        &entropy,
    ))
}

/// The mkstemp-shaped write (UH-34, UH-36): the
/// path is the constructed output spelling, and
/// it splits the way pathlib splits it, the
/// parent of a bare name reading as the dot and
/// the collapsed dot path carrying no name. The
/// temp is a sibling under the parent's lexical
/// absolutization, named with the target's name
/// and a dot for a prefix, its suffix the eight
/// hexadecimal characters of UH-43, mode 0600,
/// replaced onto the constructed path itself,
/// and unlinked on any failure.
fn write_atomically(path: &std::path::Path, bytes: &[u8]) -> Result<(), ()> {
    #[cfg(unix)]
    let (dir_bytes, name_bytes) = {
        let spelling = crate::util::os_bytes(path.as_os_str());
        let (head, tail) = split_bytes(&spelling);
        let (parent, name): (Vec<u8>, Vec<u8>) = if spelling == b"." {
            (b".".to_vec(), Vec::new())
        } else if head.is_empty() {
            (b".".to_vec(), tail)
        } else {
            (head, tail)
        };
        let dir = match lexical_abspath(&parent) {
            Some(dir) => dir,
            None => return Err(()),
        };
        (dir, name)
    };
    #[cfg(not(unix))]
    let (dir_path, name_str) = {
        let file_name = match path.file_name() {
            Some(name) if !name.is_empty() => name.to_string_lossy().into_owned(),
            _ => return Err(()),
        };
        let parent = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
            _ => PathBuf::from("."),
        };
        let abs_parent = if parent.is_absolute() {
            parent
        } else {
            std::env::current_dir().map_err(|_| ())?.join(parent)
        };
        (lexical_normalize_path(&abs_parent), file_name)
    };
    let mut attempt = 0u32;
    let tmp = loop {
        let counter = TEMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let suffix = match temp_suffix(counter, attempt) {
            Some(suffix) => suffix,
            None => return Err(()),
        };
        #[cfg(unix)]
        let candidate = {
            let mut candidate_name = name_bytes.clone();
            candidate_name.push(0x2E);
            candidate_name.extend_from_slice(&suffix);
            path_from_bytes(&join_bytes(&dir_bytes, &candidate_name))
        };
        #[cfg(not(unix))]
        let candidate = {
            let suffix_str = std::str::from_utf8(&suffix).map_err(|_| ())?;
            dir_path.join(format!("{name_str}.{suffix_str}"))
        };
        #[cfg(unix)]
        let opener = {
            use std::os::unix::fs::OpenOptionsExt;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true).mode(0o600);
            options
        };
        #[cfg(not(unix))]
        let opener = {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            options
        };
        match opener.open(&candidate) {
            Ok(mut file) => match file.write_all(bytes).and_then(|_| file.flush()) {
                Ok(()) => break candidate,
                Err(_) => {
                    let _ = std::fs::remove_file(&candidate);
                    return Err(());
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                attempt += 1;
                if attempt > 64 {
                    return Err(());
                }
            }
            Err(_) => return Err(()),
        }
    };
    match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            let _ = std::fs::remove_file(&tmp);
            Err(())
        }
    }
}

/// The Python's write at the end of _score: write
/// the rendered bytes to stdout or atomically to
/// the output, and on a failure name it with the
/// output as a path. The write consumes the
/// output's constructed spelling (UH-34), as
/// the interpreter's one Path construction hands
/// the same path to the guard and the write.
fn emit(bytes_result: Result<Vec<u8>, crate::emit::EmitError>, out: Option<&Text>) -> i32 {
    let out_path = out.map(|text| crate::util::os_path_from_units(&normalize_path(text.units())));
    let bytes = match bytes_result {
        Ok(bytes) => bytes,
        Err(_) => {
            return cannot_write(out);
        }
    };
    match out_path {
        None => {
            if crate::util::closed_at_launch(1) {
                return 1;
            }
            match write_stdout(&bytes) {
                Ok(()) => 0,
                Err(_) => cannot_write(None),
            }
        }
        Some(path) => match write_atomically(&path, &bytes) {
            Ok(()) => 0,
            Err(()) => cannot_write(out),
        },
    }
}

fn cannot_write(out: Option<&Text>) -> i32 {
    match out {
        // The interpreter formats the output as a
        // Path, so the name in this message is the
        // pathlib-normalized form, not the raw
        // argument.
        Some(text) => report_error(&format!(
            "error, cannot write the observations file, {}",
            stderr_render(&normalize_path(text.units()))
        )),
        None => report_error("error, cannot write the observations to stdout"),
    }
    1
}

/// A module failure at the CLI seam: a named
/// refusal after "error, ", and the crash class as
/// a bare exit 1.
fn report_failure(failure: Failure) -> i32 {
    match failure {
        Failure::Named(message) => {
            report_error(&format!("error, {}", message.render_stderr()));
            1
        }
        Failure::Crash => 1,
    }
}

fn named_error(message: &str) -> i32 {
    report_error(&format!("error, {message}"));
    1
}

fn path_error(prefix: &str, units: &[u16]) -> i32 {
    report_error(&format!("error, {prefix}, {}", stderr_render(units)));
    1
}

fn excluded_entry(file: &Text, reason: &str, defects: &[Text]) -> Value {
    Value::Object(vec![
        (Text::from_str("file"), Value::Str(file.clone())),
        (Text::from_str("reason"), Value::Str(Text::from_str(reason))),
        (
            Text::from_str("defects"),
            Value::Array(defects.iter().cloned().map(Value::Str).collect()),
        ),
    ])
}

/// The tapes directory's entries, in the order the
/// Python's sorted listing reads them: by the code
/// points of each entry's decoded name. A listing
/// that cannot be read is the crash class, the
/// interpreter's uncaught OSError.
fn read_entries(dir: &std::path::Path) -> Result<Vec<(Text, PathBuf)>, Failure> {
    let reader = match std::fs::read_dir(dir) {
        Ok(reader) => reader,
        Err(_) => return Err(Failure::Crash),
    };
    let mut entries: Vec<(Vec<u32>, Text, PathBuf)> = Vec::new();
    for entry in reader {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => return Err(Failure::Crash),
        };
        let units = fsdecode_units(&crate::util::os_bytes(entry.file_name().as_os_str()));
        let scalars = scalars_of(&units);
        entries.push((scalars, Text::from_units(units), entry.path()));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(entries
        .into_iter()
        .map(|(_, text, path)| (text, path))
        .collect())
}

fn run_score(parsed: &SubParsed) -> i32 {
    let format = parsed
        .get_text("--format")
        .and_then(|t| t.as_str())
        .unwrap_or_else(|| "json".to_string());
    if !matches!(format.as_str(), "json" | "table" | "markdown" | "github") {
        let repr = parsed
            .get_text("--format")
            .map(|t| repr_text(&t))
            .unwrap_or_else(|| format!("'{format}'"));
        if let ParseOutcome::Exit(code) = parse_error(
            SCORE_USAGE,
            "unheard score",
            &format!(
                "argument --format: invalid choice: {repr} (choose from 'json', 'table', 'markdown', 'github')"
            ),
        ) {
            return code;
        }
    }
    let fail_on_violations = parsed.has_flag("--fail-on-violations");
    let rules_arg = normalize_path(parsed.positionals[0].units());
    let tapes_arg = normalize_path(parsed.positionals[1].units());
    let output = parsed
        .get_text("--output")
        .filter(|text| !text.units().is_empty());
    let rules_path = crate::util::os_path_from_units(&rules_arg);
    let tapes_path = crate::util::os_path_from_units(&tapes_arg);
    if !rules_path.is_file() {
        return path_error("no such rules file", &rules_arg);
    }
    if !tapes_path.is_dir() {
        return path_error("no such tapes directory", &tapes_arg);
    }
    if let Some(out) = &output {
        // The guard resolves all three paths, each
        // by its pathlib string (the rules and tapes
        // arguments arrive normalized, and the
        // output is normalized here, as the
        // interpreter's Path construction spells
        // it); the interpreter's resolve raises on
        // a symlink loop, uncaught, so an
        // unresolvable path among them is the
        // crash class (UH-17).
        let resolved = (
            resolve_units(&normalize_path(out.units())),
            resolve_units(&rules_arg),
            resolve_units(&tapes_arg),
        );
        let (resolved_out, resolved_rules, resolved_tapes) = match resolved {
            (Some(out), Some(rules), Some(tapes)) => (out, rules, tapes),
            _ => return 1,
        };
        if resolved_out == resolved_rules
            || resolved_out == resolved_tapes
            || is_ancestor(&resolved_tapes, &resolved_out)
        {
            return named_error("unheard never writes to its inputs");
        }
    }
    let rules_bytes = match std::fs::read(&rules_path) {
        Ok(bytes) => bytes,
        Err(_) => return path_error("cannot read the rules file", &rules_arg),
    };
    let rules_text = match decode_utf8_sig(&rules_bytes) {
        Some(text) => Text::from_str(&text),
        None => return path_error("cannot read the rules file", &rules_arg),
    };
    let (rules, warnings) = match parse_rules(&rules_text) {
        Ok(pair) => pair,
        Err(failure) => return report_failure(failure),
    };
    let rule_texts: Vec<Text> = rules.iter().map(|rule| rule.text.clone()).collect();
    let entries = match read_entries(&tapes_path) {
        Ok(entries) => entries,
        Err(failure) => return report_failure(failure),
    };
    let mut scored_tapes: Vec<(Value, String)> = Vec::new();
    let mut excluded: Vec<Value> = Vec::new();
    for (name, path) in &entries {
        if !path.is_file() {
            continue;
        }
        match load_tape_file(path) {
            TapeLoad::Failed(reason, defects) => {
                excluded.push(excluded_entry(name, reason, &defects));
            }
            TapeLoad::Loaded(tape) => match digest_of(&tape) {
                Ok(digest) => scored_tapes.push((tape, digest)),
                Err(_) => {
                    excluded.push(excluded_entry(
                        name,
                        "cannot be cited under canonical form 1",
                        &[Text::from_str(
                            "the tape cannot be digested under canonical form 1",
                        )],
                    ));
                }
            },
        }
    }
    let document = score(&rule_texts, &scored_tapes, excluded, &warnings);
    let mode = if output.is_some() {
        Mode::Strict
    } else {
        Mode::Stdout
    };
    let rendered = match format.as_str() {
        "json" => dumps_document(&document, mode),
        "table" => Ok(render_score_table(&document).into_bytes()),
        "markdown" => Ok(render_score_markdown(&document).into_bytes()),
        "github" => Ok(render_score_github(&document, &stderr_render(&rules_arg)).into_bytes()),
        _ => unreachable!(),
    };
    let code = emit(rendered, output.as_ref());
    if code == 0 && fail_on_violations && total_violations(&document) > 0 {
        return 3;
    }
    code
}

fn run_inspect(parsed: &SubParsed) -> i32 {
    let format = parsed
        .get_text("--format")
        .and_then(|t| t.as_str())
        .unwrap_or_else(|| "json".to_string());
    if !matches!(format.as_str(), "json" | "table") {
        let repr = parsed
            .get_text("--format")
            .map(|t| repr_text(&t))
            .unwrap_or_else(|| format!("'{format}'"));
        if let ParseOutcome::Exit(code) = parse_error(
            INSPECT_USAGE,
            "unheard inspect",
            &format!("argument --format: invalid choice: {repr} (choose from 'json', 'table')"),
        ) {
            return code;
        }
    }
    let rules_arg = normalize_path(parsed.positionals[0].units());
    let output = parsed
        .get_text("--output")
        .filter(|text| !text.units().is_empty());
    let rules_path = crate::util::os_path_from_units(&rules_arg);
    if !rules_path.is_file() {
        return path_error("no such rules file", &rules_arg);
    }
    if let Some(out) = &output {
        let resolved = (
            resolve_units(&normalize_path(out.units())),
            resolve_units(&rules_arg),
        );
        let (resolved_out, resolved_rules) = match resolved {
            (Some(out), Some(rules)) => (out, rules),
            _ => return 1,
        };
        if resolved_out == resolved_rules {
            return named_error("unheard never writes to its inputs");
        }
    }
    let rules_bytes = match std::fs::read(&rules_path) {
        Ok(bytes) => bytes,
        Err(_) => return path_error("cannot read the rules file", &rules_arg),
    };
    let rules_text = match decode_utf8_sig(&rules_bytes) {
        Some(text) => Text::from_str(&text),
        None => return path_error("cannot read the rules file", &rules_arg),
    };
    let (rules, warnings) = match parse_rules(&rules_text) {
        Ok(pair) => pair,
        Err(failure) => return report_failure(failure),
    };
    let document = build_inspect_document(&rules, &warnings);
    let mode = if output.is_some() {
        Mode::Strict
    } else {
        Mode::Stdout
    };
    let rendered = match format.as_str() {
        "json" => dumps_document(&document, mode),
        "table" => Ok(render_inspect_table(&document).into_bytes()),
        _ => unreachable!(),
    };
    emit(rendered, output.as_ref())
}

fn run_completions(parsed: &SubParsed) -> i32 {
    let shell = parsed.positionals[0].as_str().unwrap_or_default();
    match script_for(&shell) {
        Some(script) => match print_help(script) {
            ParseOutcome::Exit(code) => code,
            ParseOutcome::Run(_) => 0,
        },
        None => {
            let choices = SUPPORTED_SHELLS
                .iter()
                .map(|s| format!("'{s}'"))
                .collect::<Vec<_>>()
                .join(", ");
            match parse_error(
                COMPLETIONS_USAGE,
                "unheard completions",
                &format!(
                    "argument shell: invalid choice: {} (choose from {choices})",
                    repr_text(&parsed.positionals[0])
                ),
            ) {
                ParseOutcome::Exit(code) => code,
                ParseOutcome::Run(_) => 2,
            }
        }
    }
}

fn run_mcp_config(parsed: &SubParsed) -> i32 {
    let client = parsed.positionals[0].as_str().unwrap_or_default();
    match mcp_config_for(&client) {
        Some(snippet) => match print_help(snippet) {
            ParseOutcome::Exit(code) => code,
            ParseOutcome::Run(_) => 0,
        },
        None => {
            let choices = SUPPORTED_CLIENTS
                .iter()
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(", ");
            match parse_error(
                MCP_CONFIG_USAGE,
                "unheard mcp-config",
                &format!(
                    "argument client: invalid choice: {} (choose from {choices})",
                    repr_text(&parsed.positionals[0])
                ),
            ) {
                ParseOutcome::Exit(code) => code,
                ParseOutcome::Run(_) => 2,
            }
        }
    }
}

fn os_error_text(err: &std::io::Error) -> String {
    match err.raw_os_error() {
        Some(_) => format!(
            "[Errno {}] {}",
            err.raw_os_error().unwrap_or(0),
            crate::util::strerror_text(err)
        ),
        None => format!("{err}"),
    }
}

/// The command line entry.
pub fn run_cli() -> i32 {
    let tokens: Vec<Token> = std::env::args_os()
        .skip(1)
        .map(|arg| Token::from_units(fsdecode_units(&crate::util::os_bytes(arg.as_os_str()))))
        .collect();
    match parse_top(&tokens) {
        ParseOutcome::Run(parsed) => match parsed.command {
            "score" => run_score(&parsed),
            "inspect" => run_inspect(&parsed),
            "completions" => run_completions(&parsed),
            "mcp" => run_stdio_server(),
            "mcp-config" => run_mcp_config(&parsed),
            _ => 2,
        },
        ParseOutcome::Exit(code) => code,
    }
}

#[cfg(test)]
mod tests {
    use super::{mix_suffix, temp_suffix};
    use sha2::{Digest, Sha256};

    /// The Round 7 draw, the public function of
    /// the pid that UH-49 convicted: the first
    /// four bytes of a SHA-256 hash of the
    /// process id, the counter, and the attempt.
    fn public_draw(counter: u32, attempt: u32) -> [u8; 8] {
        let mut hasher = Sha256::new();
        hasher.update(std::process::id().to_le_bytes());
        hasher.update(counter.to_le_bytes());
        hasher.update(attempt.to_le_bytes());
        let digest = hasher.finalize();
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = [0u8; 8];
        for i in 0..4 {
            out[2 * i] = HEX[(digest[i] >> 4) as usize];
            out[2 * i + 1] = HEX[(digest[i] & 0xF) as usize];
        }
        out
    }

    #[test]
    fn suffix_is_eight_lowercase_hex() {
        // A live draw may refuse where the clock or
        // the entropy read fails (UH-51, UH-58);
        // the shape is pinned on the draws that
        // land.
        if let Some(suffix) = temp_suffix(0, 0) {
            assert_eq!(suffix.len(), 8);
            assert!(suffix
                .iter()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()));
        }
    }

    #[test]
    fn suffix_is_not_the_public_draw() {
        // On the Round 7 code this fails at the
        // first pair, every time: the draw was
        // the public function itself. With the
        // clock and the entropy in the mix,
        // equality at any pair is a one-in-2^32
        // event per pair.
        for (counter, attempt) in [(0, 0), (1, 1), (7, 3), (64, 64), (1000, 2)] {
            if let Some(drawn) = temp_suffix(counter, attempt) {
                assert_ne!(drawn, public_draw(counter, attempt));
            }
        }
    }

    #[test]
    fn entropy_term_decides_the_suffix() {
        // At fixed pid, clock, counter, and
        // attempt, the entropy term alone moves
        // the suffix: the pin that replaces the
        // retired varies-between-draws pin, which
        // asked two live draws to differ (UH-58).
        let fixed = mix_suffix(4242, 1_700_000_000_000_000_000, 3, 2, &[0x11; 16]);
        let other = mix_suffix(4242, 1_700_000_000_000_000_000, 3, 2, &[0x22; 16]);
        assert_ne!(fixed, other);
    }

    #[test]
    fn suffix_matches_the_contracted_mix() {
        // An independent derivation of the UH-58
        // mix: SHA-256 over the terms in their
        // contracted order and widths, first four
        // bytes as lowercase hex.
        let entropy = [0xAB; 16];
        let mut hasher = Sha256::new();
        hasher.update(4242u32.to_le_bytes());
        hasher.update(1_700_000_000_000_000_000u128.to_le_bytes());
        hasher.update(3u32.to_le_bytes());
        hasher.update(2u32.to_le_bytes());
        hasher.update(entropy);
        let digest = hasher.finalize();
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut expected = [0u8; 8];
        for i in 0..4 {
            expected[2 * i] = HEX[(digest[i] >> 4) as usize];
            expected[2 * i + 1] = HEX[(digest[i] & 0xF) as usize];
        }
        assert_eq!(
            mix_suffix(4242, 1_700_000_000_000_000_000, 3, 2, &entropy),
            expected
        );
    }
}
