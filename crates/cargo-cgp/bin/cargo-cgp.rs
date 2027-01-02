//! Thin entrypoint for the `cargo-cgp` subcommand. All logic lives in the front end's
//! [`CanRunFrontEnd`]; this wrapper gives it the context and the arguments, and translates its
//! result into an exit code.

use std::{env, process};

use cargo_cgp::CargoCgp;
use cargo_cgp_front_end::{CanReportError, CanRunFrontEnd, CanTellUser};

fn main() {
    match CargoCgp.run(env::args_os().collect()) {
        Ok(code) => process::exit(code),
        Err(error) => {
            CargoCgp.print_message(&CargoCgp.error_report(&error));
            process::exit(1);
        }
    }
}
