//! The subcommand dispatcher, the entrypoint the `cargo-cgp` binary calls.

use std::ffi::OsString;
use std::io;

use cgp::prelude::*;

use crate::args::{CanDecodeArgs, strip_subcommand};
use crate::check::CanRunCheck;
use crate::config::CARGO_SUBCOMMAND;
use crate::effect::CanTellUser;
use crate::expand::CanRunExpand;
use crate::help::{
    help_text, is_help_flag, is_version_flag, setup_help_text, update_help_text, version_text,
};
use crate::setup::CanRunSetup;
use crate::update::CanRunUpdate;

/// Parse `raw_args`, the process arguments, and dispatch to the matching subcommand, returning the
/// exit code to propagate. `check` forwards to `cargo check` through the cargo-cgp driver;
/// `expand` shows the Rust a target's CGP macros generate; `setup` provisions the toolchain
/// and driver; `update` upgrades the tool.
#[cgp_fn(CanRunFrontEnd)]
#[handle_error]
#[uses(CanDecodeArgs, CanDispatch)]
pub fn run(&self, raw_args: Vec<OsString>) -> Result<i32, Error> {
    let args = strip_subcommand(Self::utf8_args(raw_args)?, CARGO_SUBCOMMAND);
    self.dispatch(&args)
}

/// Route already-normalized arguments (`["check", ...]`) to a subcommand handler, the half of
/// [`CanRunFrontEnd`] that follows the normalization; see
/// `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanDispatch)]
#[handle_error]
#[uses(
    CanRunCheck,
    CanRunExpand,
    CanRunSetup,
    CanRunUpdate,
    CanAnswer,
    CanAnswerHelp
)]
pub fn dispatch(&self, args: &[String]) -> Result<i32, Error> {
    match args.split_first() {
        None => self.answer(&help_text()),
        Some((flag, _)) if is_help_flag(flag) => self.answer(&help_text()),
        Some((flag, _)) if is_version_flag(flag) => self.answer(&version_text()),
        Some((subcommand, rest)) if subcommand == "check" => self.run_check(rest),
        Some((subcommand, rest)) if subcommand == "expand" => self.run_expand(rest),
        Some((subcommand, rest)) if subcommand == "setup" => {
            match self.no_argument_command(subcommand, rest, setup_help_text)? {
                Some(code) => Ok(code),
                None => self.run_setup(),
            }
        }
        Some((subcommand, rest)) if subcommand == "update" => {
            match self.no_argument_command(subcommand, rest, update_help_text)? {
                Some(code) => Ok(code),
                None => self.run_update(),
            }
        }
        Some((subcommand, _)) => Err(raise_error!(
            "no such command: `{subcommand}`\n\n\
                 help: the commands are `check`, `expand`, `setup`, and `update`"
        )),
    }
}

/// Handle the arguments of a subcommand that takes none. `--help`/`-h` prints its help and returns
/// `Some(0)`, so nothing runs; any other argument is an error naming it; no arguments at all
/// returns `None`, meaning the caller runs the subcommand.
#[cgp_fn(CanAnswerHelp)]
#[handle_error]
#[uses(CanAnswer)]
pub fn no_argument_command(
    &self,
    subcommand: &str,
    rest: &[String],
    help: fn() -> String,
) -> Result<Option<i32>, Error> {
    match rest.first() {
        None => Ok(None),
        Some(arg) if is_help_flag(arg) => self.answer(&help()).map(Some),
        Some(arg) => Err(raise_error!(
            "`cargo cgp {subcommand}` takes no arguments, but was given `{arg}`\n\n\
             help: run `cargo cgp {subcommand} --help` to see what it does"
        )),
    }
}

/// Print one of the front-end's own answers and succeed; a closed stdout ends it successfully
/// too.
#[cgp_fn(CanAnswer)]
#[handle_error]
#[uses(CanTellUser)]
pub fn answer(&self, text: &str) -> Result<i32, Error> {
    self.print_answer(&format!("{text}\n"))
        .raise_and_wrap_error::<io::Error>("failed to write to stdout")?;
    Ok(0)
}
