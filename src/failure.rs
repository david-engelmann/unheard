//! The one failure shape every module returns: a
//! named refusal, the Python's error classes all
//! printing as one error line at the CLI, or the
//! crash class, where the Python dies with an
//! uncaught exception and the port exits 1 in
//! silence (a named deviation in the dossier).

use crate::util::Msg;

#[derive(Debug)]
/// A failure any module can return, either a named refusal or a crash.
pub enum Failure {
    /// A named refusal. The CLI prints `error, ` and the message as one
    /// line on stderr, or on stdout when stderr was closed at launch, and
    /// exits 1.
    Named(Msg),
    /// The crash class. The CLI exits 1 and prints nothing.
    Crash,
}

impl Failure {
    /// A named refusal carrying `text` as its message.
    pub fn named(text: &str) -> Failure {
        Failure::Named(Msg::str(text))
    }

    /// A named refusal carrying an already built message, which keeps any
    /// raw path units it holds until the message is rendered.
    pub fn named_msg(message: Msg) -> Failure {
        Failure::Named(message)
    }
}
