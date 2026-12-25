//! Thin entrypoint for the `cargo-cgp` subcommand. All logic lives in the front end's
//! [`cargo_cgp_front_end::run::run`]; this wrapper only translates its result into an exit code.

use std::process;

fn main() {
    match cargo_cgp_front_end::run::run() {
        Ok(code) => process::exit(code),
        Err(error) => {
            eprintln!("{}", cargo_cgp_front_end::report::error_report(&error));
            process::exit(1);
        }
    }
}
