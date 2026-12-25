//! Tests for subcommand dispatch error paths ([`cargo_cgp_front_end::CanDispatch`]). The success
//! paths spawn cargo/rustup and are exercised end to end by the UI suite, so only the
//! side-effect-free error branches are unit-tested here.

use cargo_cgp_front_end::{CanDispatch as _, CanReportError as _};

use crate::front_end::support::OsFrontEnd;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn unknown_subcommand_errors() {
    let error = OsFrontEnd.dispatch(&args(&["frobnicate"])).unwrap_err();
    assert_eq!(
        OsFrontEnd.error_report(&error),
        "error: no such command: `frobnicate`\n\n\
         help: the commands are `check`, `expand`, `setup`, and `update`"
    );
}

#[test]
fn no_subcommand_shows_help() {
    // A bare `cargo cgp` prints the help and succeeds rather than erroring.
    assert_eq!(OsFrontEnd.dispatch(&[]).unwrap(), 0);
}

#[test]
fn help_flag_shows_help() {
    assert_eq!(OsFrontEnd.dispatch(&args(&["--help"])).unwrap(), 0);
    assert_eq!(OsFrontEnd.dispatch(&args(&["-h"])).unwrap(), 0);
}

#[test]
fn version_flag_prints_the_version() {
    assert_eq!(OsFrontEnd.dispatch(&args(&["--version"])).unwrap(), 0);
    assert_eq!(OsFrontEnd.dispatch(&args(&["-V"])).unwrap(), 0);
}

#[test]
fn setup_and_update_answer_help_without_running() {
    // Both install things, so `--help` must print help rather than start the install.
    for subcommand in ["setup", "update"] {
        assert_eq!(
            OsFrontEnd.dispatch(&args(&[subcommand, "--help"])).unwrap(),
            0
        );
        assert_eq!(OsFrontEnd.dispatch(&args(&[subcommand, "-h"])).unwrap(), 0);
    }
}

#[test]
fn setup_and_update_reject_arguments() {
    for subcommand in ["setup", "update"] {
        let error = OsFrontEnd
            .dispatch(&args(&[subcommand, "--force"]))
            .unwrap_err();
        assert_eq!(
            OsFrontEnd.error_report(&error),
            format!(
                "error: `cargo cgp {subcommand}` takes no arguments, but was given `--force`\n\n\
                 help: run `cargo cgp {subcommand} --help` to see what it does"
            )
        );
    }
}
