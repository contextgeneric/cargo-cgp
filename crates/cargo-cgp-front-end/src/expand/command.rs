//! Running the wrapped `cargo rustc` that produces an expansion.

use std::io;

use anyhow::Context;
use cargo_cgp_handshake::{EXPAND_FLAG, EXPAND_ITEM_FLAG};
use cgp::prelude::*;

use crate::effect::{CanRunProcess, OutputMode};
use crate::expand::item::take_item;
use crate::expand::output::{ExpansionDir, read_expansion};
use crate::expand::profile::forwards_profile;
use crate::help::{expand_help_text, is_help_flag};
use crate::launch::{CanWrapCargo, split_forwarded};
use crate::stdout::{print_line, write_output};

/// Expand one target's CGP macros through `cargo rustc` and print the result, returning the exit
/// code to propagate; see `cgp-knowledge-base/cargo-cgp/implementation/expand-command.md`.
#[cgp_fn(CanRunExpand)]
#[uses(CanWrapCargo, CanRunProcess)]
pub fn run_expand(&self, forwarded_args: &[String]) -> anyhow::Result<i32> {
    // Answer a help request here rather than forwarding it: `cargo rustc --help` would describe
    // cargo's options and never mention `--item`, the one flag that is ours.
    if asks_for_help(forwarded_args) {
        print_line(&expand_help_text()).context("failed to write the help to stdout")?;
        return Ok(0);
    }

    let (cargo_args, item) = take_item(forwarded_args)?;

    // A directory of this run's own, so nobody else can redirect the driver's write, and no
    // previous run's output can be printed. It is removed when it goes out of scope.
    let directory =
        ExpansionDir::create().context("failed to create a private directory for the expansion")?;
    let output = directory.output_path();

    // Expansion needs no codegen, so build under the `check` profile unless the caller chose a
    // profile of their own.
    let mut tool_cargo_args = Vec::new();
    if !forwards_profile(&cargo_args) {
        tool_cargo_args.extend(["--profile".to_owned(), "check".to_owned()]);
    }

    // Everything after `--` reaches the selected target's rustc invocation, where the driver
    // recognizes the flags and takes over; see `cargo-cgp-driver`'s `expand` module. They follow
    // any rustc arguments of the user's own, after the same `--`.
    let mut tool_rustc_args = vec![format!("{EXPAND_FLAG}={}", output.display())];
    if let Some(item) = &item {
        tool_rustc_args.push(format!("{EXPAND_ITEM_FLAG}={item}"));
    }

    let request = self.wrapped_cargo("rustc", &cargo_args, &tool_cargo_args, &tool_rustc_args)?;

    let ended = self
        .run_process(&request, OutputMode::PassThrough)
        .context("failed to run `cargo rustc` (is cargo on PATH?)")?;

    let expansion = read_expansion(&output);
    match &expansion {
        Some(expansion) => {
            write_output(&mut io::stdout(), expansion)
                .context("failed to write the expansion to stdout")?;
        }
        None => {
            // Whatever went wrong, the layer that knows has already said so above, cargo when it
            // would not run the expansion at all (a package with several targets needs `--lib` or
            // `--bin NAME`), the compiler when the crate failed before expanding, the driver when
            // an `--item` path matched nothing. So this line only reports that nothing came back;
            // guessing at a cause here made it confusing.
            eprintln!("error: no expansion was produced; see the errors above");
        }
    }
    Ok(expansion_exit_code(ended.code, expansion.is_some()))
}

/// The exit code of an expansion, from cargo's code and whether an expansion came back; see
/// `cgp-knowledge-base/cargo-cgp/implementation/expand-command.md`.
///
/// Postcondition: a failure in cargo's code is kept either way, since the compiler reported an
/// error even when it printed what expanded; and with no expansion the result is never 0, since
/// nothing to print is a failure whatever cargo's status says (the driver's `--item` miss leaves
/// cargo at 0).
pub fn expansion_exit_code(cargo_code: i32, produced: bool) -> i32 {
    match (cargo_code, produced) {
        (0, false) => 1,
        (code, _) => code,
    }
}

/// Whether the forwarded arguments ask for `expand`'s help: a help flag cargo would read, not one
/// after a `--`, which goes to rustc.
pub fn asks_for_help(forwarded_args: &[String]) -> bool {
    split_forwarded(forwarded_args)
        .0
        .iter()
        .any(|arg| is_help_flag(arg))
}
