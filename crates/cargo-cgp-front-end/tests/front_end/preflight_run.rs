//! Tests for the order of the preflight's questions, and for what each answer that stops a run
//! makes the front end report. `preflight.rs` tests the decisions and the messages alone.

// The mock's machine has the paths of a Unix system, which the launch joins and compares.
#![cfg(unix)]

use cargo_cgp_front_end::{DYLIB_PATH_VAR, PINNED_TOOLCHAIN};

use crate::front_end::mock::{
    DENIED, DRIVER, MockFrontEnd, NOT_FOUND, RUSTC, Run, VERSION, driver_query, driver_record,
    fails, prints, sysroot_query, version_query,
};

/// Check that a run stops at the question `line` when the machine answers it with `run`: the
/// questions before it were asked, nothing was after it, and the report is `expected`.
fn check_stops_at(line: &str, run: Run, expected: &str) {
    let questions = [
        version_query(PINNED_TOOLCHAIN),
        sysroot_query(PINNED_TOOLCHAIN),
        driver_query(),
    ];
    let stop = questions
        .iter()
        .position(|question| question == line)
        .expect("a question of the preflight");

    for subcommand in ["check", "expand --lib"] {
        let front_end = MockFrontEnd::healthy().with_program(line, run.clone());
        assert_eq!(
            front_end.dispatch_line(subcommand),
            Err(expected.to_owned()),
            "{subcommand}"
        );
        assert_eq!(
            front_end.programs(),
            questions[..=stop],
            "{subcommand} asks nothing after the answer that stops it"
        );
        assert_eq!(front_end.messages(), [""; 0], "{subcommand}");
    }
}

// Property: a run stops at the first question, for the toolchain's compiler, when rustup is
//   missing, when it refuses the toolchain, and when its answer cannot be had or read.
#[test]
fn a_toolchain_that_cannot_be_queried_stops_the_run_first() {
    let question = version_query(PINNED_TOOLCHAIN);
    check_stops_at(
        &question,
        NOT_FOUND,
        &format!(
            "error: rustup was not found on PATH, and cargo-cgp installs and selects its toolchain \
             `{PINNED_TOOLCHAIN}` through rustup\n\n\
             help: install rustup, or install cargo-cgp through its Nix flake, which needs no \
             rustup"
        ),
    );
    check_stops_at(
        &question,
        DENIED,
        "error: failed to run `rustup run … rustc --version`\n\n\
         Caused by:\n  Permission denied",
    );
    check_stops_at(
        &question,
        fails(1, "error: toolchain is not installed\n"),
        &format!(
            "error: toolchain `{PINNED_TOOLCHAIN}` is not available:\n\n  \
             error: toolchain is not installed\n\n\
             help: run `cargo cgp setup`"
        ),
    );
    check_stops_at(
        &question,
        prints(*b"rustc \xff"),
        "error: `rustc --version` produced non-UTF-8 output",
    );
}

// Property: a run stops at the second question, for the toolchain's sysroot, before the driver is
//   asked, when the answer cannot be had or read, and when its libraries cannot be an entry of the
//   loader's search path.
#[test]
fn a_sysroot_that_cannot_be_used_stops_the_run_before_the_driver() {
    let question = sysroot_query(PINNED_TOOLCHAIN);
    check_stops_at(
        &question,
        DENIED,
        "error: failed to run `rustc --print sysroot`\n\nCaused by:\n  Permission denied",
    );
    check_stops_at(
        &question,
        fails(127, "rustc: cannot open shared object file\n"),
        "error: `rustc --print sysroot` failed (exit status: 127):\n\n  \
         rustc: cannot open shared object file",
    );
    check_stops_at(
        &question,
        prints(*b"/sysroot\xff"),
        "error: `rustc --print sysroot` produced non-UTF-8 output\n\n\
         Caused by:\n  invalid utf-8 sequence of 1 bytes from index 8",
    );
    check_stops_at(
        &question,
        prints("/a:b\n"),
        &format!(
            "error: the toolchain library directory /a:b/lib cannot be added to {DYLIB_PATH_VAR}\n\n\
             Caused by:\n  path segment contains separator `:`"
        ),
    );
}

// Property: a run stops before cargo starts when the driver does not start, fails, or answers with
//   another identity than the front end's version and the toolchain's compiler.
#[test]
fn a_driver_that_does_not_match_stops_the_run_before_cargo() {
    let driver = format!("the cargo-cgp-driver at {DRIVER} (beside cargo-cgp)");
    let older = "rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)";
    for (run, expected) in [
        (DENIED, format!("failed to run {driver}: Permission denied")),
        (
            fails(127, "cannot open shared object file\n"),
            format!(
                "{driver} could not run under toolchain `{PINNED_TOOLCHAIN}` (it was likely built \
                 against a different nightly):\n\n  cannot open shared object file"
            ),
        ),
        (
            prints("another program\n"),
            format!("could not parse the `--version` output of {driver}"),
        ),
        (
            prints(driver_record("0.0.1", RUSTC)),
            format!(
                "{driver} is version 0.0.1, but this cargo-cgp is {VERSION} (the two are out of \
                 lockstep)"
            ),
        ),
        (
            prints(driver_record(VERSION, older)),
            format!(
                "{driver} was built against `{older}`, but toolchain `{PINNED_TOOLCHAIN}` provides \
                 `{RUSTC}`"
            ),
        ),
    ] {
        check_stops_at(
            &driver_query(),
            run,
            &format!("error: {expected}\n\nhelp: run `cargo cgp setup`"),
        );
    }
}

// Property: a driver that is neither beside the front end nor on `PATH` is left for the operating
//   system to refuse by its bare name, and the report says where it was looked for.
#[test]
fn a_missing_driver_is_reported_with_the_places_that_were_searched() {
    let mut front_end = MockFrontEnd::healthy()
        .with_env("PATH", "/usr/bin")
        .with_program("cargo-cgp-driver --version", NOT_FOUND);
    front_end.files = vec!["/usr/bin/cargo".into()];
    assert_eq!(
        front_end.dispatch_line("check"),
        Err(
            "error: failed to run the cargo-cgp-driver (none is beside cargo-cgp or on PATH): No \
             such file or directory\n\n\
             help: run `cargo cgp setup`"
                .to_owned()
        )
    );
}
