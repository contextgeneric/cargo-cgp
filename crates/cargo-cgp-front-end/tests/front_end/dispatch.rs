//! Tests for subcommand dispatch ([`cargo_cgp_front_end::CanDispatch`]): the answers that the front
//! end gives itself, and the arguments that it refuses. `wrapped_launch.rs`, `expand_run.rs`,
//! `setup_run.rs`, and `update_run.rs` run the four subcommands.

use cargo_cgp_front_end::{help_text, setup_help_text, update_help_text, version_text};

use crate::front_end::mock::{Event, MockFrontEnd};

/// Check that the front end answers `args` with `text` and a line break, and neither runs a program
/// nor prints anything else.
fn check_answers(args: &str, text: &str) {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(front_end.dispatch_line(args), Ok(0), "{args:?}");
    assert_eq!(
        front_end.events(),
        [Event::Answer(format!("{text}\n"))],
        "{args:?}"
    );
}

// Property: an unknown command is an error that names it and lists the commands, and nothing runs.
#[test]
fn unknown_subcommand_errors() {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(
        front_end.dispatch_line("frobnicate"),
        Err("error: no such command: `frobnicate`\n\n\
             help: the commands are `check`, `expand`, `setup`, and `update`"
            .to_owned())
    );
    assert_eq!(front_end.events(), []);
}

// Property: a bare `cargo cgp` prints the help and succeeds rather than failing.
#[test]
fn no_subcommand_shows_help() {
    check_answers("", &help_text());
}

// Property: both spellings of the help flag print the help.
#[test]
fn help_flag_shows_help() {
    check_answers("--help", &help_text());
    check_answers("-h", &help_text());
}

// Property: both spellings of the version flag print the version.
#[test]
fn version_flag_prints_the_version() {
    check_answers("--version", &version_text());
    check_answers("-V", &version_text());
}

// Property: `setup` and `update`, which install things, print their help for a help flag and
//   install nothing.
#[test]
fn setup_and_update_answer_help_without_running() {
    for flag in ["--help", "-h"] {
        check_answers(&format!("setup {flag}"), &setup_help_text());
        check_answers(&format!("update {flag}"), &update_help_text());
    }
}

// Property: `setup` and `update` refuse any other argument with an error that names it, and install
//   nothing.
#[test]
fn setup_and_update_reject_arguments() {
    for subcommand in ["setup", "update"] {
        let front_end = MockFrontEnd::healthy();
        assert_eq!(
            front_end.dispatch_line(&format!("{subcommand} --force")),
            Err(format!(
                "error: `cargo cgp {subcommand}` takes no arguments, but was given `--force`\n\n\
                 help: run `cargo cgp {subcommand} --help` to see what it does"
            ))
        );
        assert_eq!(front_end.events(), []);
    }
}

// Property: an answer that cannot be written is an error with the write's own as the cause.
#[test]
fn an_answer_that_cannot_be_written_is_an_error() {
    let mut front_end = MockFrontEnd::healthy();
    front_end.stdout_works = false;
    assert_eq!(
        front_end.dispatch_line("--version"),
        Err("error: failed to write to stdout\n\nCaused by:\n  No space left on device".to_owned())
    );
}
