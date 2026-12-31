//! Telling the user something.

use std::io;

use cgp::prelude::*;

use crate::stdout::write_output;

/// Telling the user something, on either of the front end's output streams.
#[cgp_component(UserTeller)]
pub trait CanTellUser {
    /// Print `text`, a status line, a warning, or another message about the run, and a newline on
    /// stderr. A message that cannot be written is dropped.
    fn print_message(&self, text: &str);

    /// Print `text`, an answer that the user asked for, on stdout as it stands. A reader that
    /// closed the pipe is not a failure.
    fn print_answer(&self, text: &str) -> io::Result<()>;
}

/// Prints on the process's own stdout and stderr.
#[cgp_impl(new PrintToOsStreams)]
impl UserTeller {
    fn print_message(&self, text: &str) {
        // `eprintln!` would panic when the message cannot be written, and there is nobody to tell.
        let _ = write_output(&mut io::stderr(), &format!("{text}\n"));
    }

    fn print_answer(&self, text: &str) -> io::Result<()> {
        write_output(&mut io::stdout(), text)
    }
}
