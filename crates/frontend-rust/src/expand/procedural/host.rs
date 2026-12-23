//! One macro crate's host, as expansion uses it: started at the crate's
//! first invocation, kept for the whole compilation (its statics persist),
//! and asked to quit when expansion ends. The driver runs its process.

use std::io;
use std::path::Path;
use std::time::Duration;

use super::wire::{Question, Reader, Remark, Stream, Writer};

/// Why a host could not run an entry.
#[derive(Debug)]
pub enum Failure {
    /// The executable did not start, or exited before greeting.
    Start(String),
    /// The greeting names another build than the interface.
    Identity,
    /// The host exited while running an entry.
    Exited(String),
    TimedOut,
    /// The host broke the protocol.
    Protocol(String),
}

impl Failure {
    /// The diagnostic for macro crate `name`'s host at `path`.
    pub fn message(&self, name: &str, path: &Path) -> String {
        match self {
            Failure::Start(why) => format!(
                "cannot start host `{}` of procedural macro crate `{name}`: {why}",
                path.display()
            ),
            Failure::Identity => format!(
                "the host and the interface describe different builds of procedural macro crate `{name}`"
            ),
            Failure::Exited(status) => {
                format!("the host exited ({status}) while running a macro of `{name}`")
            }
            Failure::TimedOut => {
                format!("the host timed out while running a macro of `{name}`")
            }
            Failure::Protocol(why) => {
                format!("the host of procedural macro crate `{name}` broke the protocol: {why}")
            }
        }
    }
}

/// What an entry returned.
pub enum Outcome {
    Output(Stream),
    /// The entry panicked, with its message when the payload is a string.
    Panic(Option<String>),
}

/// The compilation's side of what a host asks.
pub trait Server {
    /// Answers `question`, whose operands `request` holds.
    fn answer(
        &mut self,
        question: Question,
        request: &mut Reader,
        reply: &mut Writer,
    ) -> io::Result<()>;
    /// Takes a remark, which has no answer.
    fn remark(&mut self, remark: Remark, request: &mut Reader) -> io::Result<()>;
}

/// A running host.
pub trait MacroHost {
    /// Runs one entry: `request` is the whole [`super::wire::Message::Run`]
    /// frame. What the host asks goes to `server` until its output arrives.
    fn run(
        &mut self,
        request: Writer,
        timeout: Duration,
        server: &mut dyn Server,
    ) -> Result<Outcome, Failure>;

    /// Asks the host to exit, then makes sure it has.
    fn quit(self: Box<Self>);
}
