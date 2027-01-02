//! Tests for running `update`: the order of its steps, and what each failure stops. `update.rs`
//! tests the choice of the version alone.

use cargo_cgp_front_end::OutputMode;

use crate::front_end::mock::{
    DENIED, Event, FRONT_END, MockFrontEnd, NOT_FOUND, VERSION, fails, index_of, message, prints,
    ran,
};

/// The line that reinstalls the front end at the newer version of [`outdated`].
const REINSTALL: &str = "cargo install cargo-cgp --version 99.0.0 --locked --root /home/u/.cargo";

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
//   front end at the newer version in the root that it runs from, and then runs `setup` of the
//   program at that path, whose exit code it returns.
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

// Property: the program whose `setup` an update runs is the one that it installed, wherever the
//   front end is installed.
#[test]
fn an_update_installs_into_the_root_that_it_runs_from() {
    let mut front_end = outdated().with_program("/opt/tools/bin/cargo-cgp setup", prints(""));
    front_end.exe = Some("/opt/tools/bin/cargo-cgp".into());
    assert_eq!(front_end.dispatch_line("update"), Ok(0));
    assert_eq!(
        front_end.programs(),
        [
            "cargo install cargo-cgp --version 99.0.0 --locked --root /opt/tools",
            "/opt/tools/bin/cargo-cgp setup",
        ]
    );
}

// Property: an update that cannot replace the running front end installs nothing, and its error
//   says why. That is a front end in a directory where `cargo install` puts nothing, and an
//   unmanaged one, such as the Nix package's, although that one is in a `bin` directory.
#[test]
fn an_update_that_cannot_replace_the_front_end_installs_nothing() {
    let mut built = outdated();
    built.exe = Some("/work/target/debug/cargo-cgp".into());
    let mut packaged = outdated().with_env("CARGO_CGP_NO_MANAGE", "1");
    packaged.exe = Some("/nix/store/1-cargo-cgp/bin/cargo-cgp".into());
    for (front_end, expected) in [
        (
            built,
            "error: cargo-cgp v99.0.0 is published, but `cargo cgp update` cannot replace this \
             cargo-cgp, because it is in `/work/target/debug` and `cargo install` places programs \
             only in a directory named `bin`",
        ),
        (
            packaged,
            "error: cargo-cgp v99.0.0 is published, but `cargo cgp update` does not replace this \
             cargo-cgp, because `CARGO_CGP_NO_MANAGE` is set. The Nix package sets it, and is \
             updated through Nix",
        ),
    ] {
        assert_eq!(front_end.dispatch_line("update"), Err(expected.to_owned()));
        assert_eq!(front_end.programs(), [""; 0]);
        assert_eq!(front_end.messages(), [""; 0]);
    }
}

// Property: a reinstall that fails stops the update before the new `setup`. One that ran and failed
//   gives the commands to run by hand, which install into the same root, and names the lock on a
//   running executable on Windows alone.
#[test]
fn a_failed_reinstall_stops_the_update_before_setup() {
    let note = if cfg!(windows) {
        "note: on Windows the running executable is locked and cannot be replaced in place\n"
    } else {
        ""
    };
    for (run, expected) in [
        (
            NOT_FOUND,
            "error: failed to run `cargo install` (is cargo on PATH?)\n\n\
             Caused by:\n  No such file or directory"
                .to_owned(),
        ),
        (
            fails(101, ""),
            format!(
                "error: `cargo install cargo-cgp --version 99.0.0 --locked --root \
                 \"/home/u/.cargo\"` failed (exit status: 101)\n\
                 \n\
                 {note}\
                 help: from a shell where cargo-cgp is not running, update by hand with:\n    \
                 cargo install cargo-cgp --version 99.0.0 --locked --root \"/home/u/.cargo\"\n    \
                 cargo cgp setup"
            ),
        ),
    ] {
        let front_end = outdated().with_program("cargo install", run);
        assert_eq!(front_end.dispatch_line("update"), Err(expected));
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
