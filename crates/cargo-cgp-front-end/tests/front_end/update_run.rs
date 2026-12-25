//! Tests for running `update`: the order of its steps, and what each failure stops. `update.rs`
//! tests the choice of the version alone.

use cargo_cgp_front_end::OutputMode;

use crate::front_end::mock::{
    DENIED, Event, FRONT_END, MockFrontEnd, NOT_FOUND, VERSION, fails, index_of, message, ran,
};

/// The line that reinstalls the front end at the newer version of [`outdated`].
const REINSTALL: &str = "cargo install cargo-cgp --version 99.0.0 --locked";

/// The healthy machine once the index holds a newer version.
fn outdated() -> MockFrontEnd {
    let mut front_end = MockFrontEnd::healthy();
    front_end.index = Ok(index_of(&[VERSION, "99.0.0"]));
    front_end
}

// Property: with nothing newer in the index, `update` says so and installs nothing.
#[test]
fn an_update_without_a_newer_version_installs_nothing() {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(front_end.dispatch_line("update"), Ok(0));
    assert_eq!(
        front_end.events(),
        [
            Event::FetchedIndex("cargo-cgp".to_owned()),
            message(&format!("note: cargo-cgp v{VERSION} is already up to date")),
        ]
    );
}

// Property: an update reads its own path before the reinstall replaces the file, reinstalls the
//   front end at the newer version, and then runs `setup` of the program at that path, whose exit
//   code it returns.
#[test]
fn an_update_reinstalls_the_front_end_and_runs_the_new_setup() {
    let new_setup = format!("{FRONT_END} setup");
    let front_end = outdated().with_program(&new_setup, fails(7, ""));
    assert_eq!(front_end.dispatch_line("update"), Ok(7));
    assert_eq!(
        front_end.events(),
        [
            Event::FetchedIndex("cargo-cgp".to_owned()),
            Event::LocatedSelf,
            message(&format!("    Updating cargo-cgp v{VERSION} to v99.0.0")),
            ran(REINSTALL, &[], OutputMode::PassThrough),
            ran(&new_setup, &[], OutputMode::PassThrough),
        ]
    );
}

// Property: a reinstall that fails stops the update before the new `setup`. One that ran and failed
//   gives the commands to run by hand.
#[test]
fn a_failed_reinstall_stops_the_update_before_setup() {
    for (run, expected) in [
        (
            NOT_FOUND,
            "error: failed to run `cargo install` (is cargo on PATH?)\n\n\
             Caused by:\n  No such file or directory",
        ),
        (
            fails(101, ""),
            "error: `cargo install cargo-cgp --version 99.0.0 --locked` failed (exit status: 101)\n\
             \n\
             note: on Windows the running executable is locked and cannot be replaced in place\n\
             help: from a shell where cargo-cgp is not running, update by hand with:\n    \
             cargo install cargo-cgp --version 99.0.0 --locked\n    \
             cargo cgp setup",
        ),
    ] {
        let front_end = outdated().with_program("cargo install", run);
        assert_eq!(front_end.dispatch_line("update"), Err(expected.to_owned()));
        assert_eq!(front_end.programs(), [REINSTALL]);
    }
}

// Property: an index that cannot be read stops the update at once, and the error stays the one that
//   the context gave.
#[test]
fn an_index_that_cannot_be_read_stops_the_update() {
    let mut front_end = MockFrontEnd::healthy();
    front_end.index = Err("no network");
    assert_eq!(
        front_end.dispatch_line("update"),
        Err("error: no network".to_owned())
    );
    assert_eq!(
        front_end.events(),
        [Event::FetchedIndex("cargo-cgp".to_owned())]
    );
}

// Property: a front end that cannot find itself installs nothing, since it could not run the new
//   `setup` afterwards.
#[test]
fn an_update_that_cannot_find_itself_installs_nothing() {
    let mut front_end = outdated();
    front_end.exe = None;
    assert_eq!(
        front_end.dispatch_line("update"),
        Err("error: failed to locate the cargo-cgp executable\n\n\
             Caused by:\n  no such process"
            .to_owned())
    );
    assert_eq!(front_end.programs(), [""; 0]);
}

// Property: a new front end that does not start is an error with the operating system's own as the
//   cause.
#[test]
fn a_new_setup_that_does_not_start_is_an_error() {
    let front_end = outdated().with_program(&format!("{FRONT_END} setup"), DENIED);
    assert_eq!(
        front_end.dispatch_line("update"),
        Err("error: failed to run the updated `cargo cgp setup`\n\n\
             Caused by:\n  Permission denied"
            .to_owned())
    );
}
