//! Tests for running `setup`: its two installs, and what each failure stops. `setup.rs` tests the
//! arguments of the driver's install alone.

use cargo_cgp_front_end::{OutputMode, PINNED_TOOLCHAIN};

use crate::front_end::mock::{
    DENIED, Event, MockFrontEnd, NOT_FOUND, RUSTC, Run, VERSION, driver_query, driver_record,
    fails, message, prints, ran, sysroot_query, version_query,
};

/// The status line before the toolchain's install.
fn installing_toolchain() -> String {
    format!("  Installing toolchain `{PINNED_TOOLCHAIN}` with rustc-dev and llvm-tools")
}

/// The status line before the driver's install.
fn installing_driver() -> String {
    format!("  Installing cargo-cgp-driver {VERSION} under `{PINNED_TOOLCHAIN}`")
}

/// The line that installs the toolchain.
fn toolchain_install() -> String {
    format!("rustup toolchain install {PINNED_TOOLCHAIN} -c rustc-dev -c llvm-tools")
}

/// The line that installs the driver where cargo puts it by default.
fn driver_install() -> String {
    format!("cargo install cargo-cgp-driver --version {VERSION} --locked")
}

/// The line that installs the driver beside the healthy machine's front end.
fn sibling_install() -> String {
    format!("{} --root /home/u/.cargo", driver_install())
}

/// The last program that `setup` ran, which is the driver's install.
fn last_program(front_end: &MockFrontEnd) -> String {
    front_end.programs().pop().expect("`setup` ran a program")
}

/// A machine without a driver, where `setup` has nothing to judge.
fn without_driver() -> MockFrontEnd {
    let mut front_end = MockFrontEnd::healthy();
    front_end.files.clear();
    front_end
}

// Property: `setup` installs the toolchain with the components that the driver links, and then the
//   driver of its own version, built under that toolchain and placed beside the front end. A status
//   line comes before each install, and one after both. A compiler that the user's `RUSTC` names
//   does not build the driver, which only the pinned one can.
#[test]
fn setup_installs_the_toolchain_and_then_the_driver() {
    let front_end = without_driver().with_env("RUSTC", "/usr/bin/rustc");
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    assert_eq!(
        front_end.events(),
        [
            message(&installing_toolchain()),
            ran(&toolchain_install(), &[], OutputMode::PassThrough),
            message(&installing_driver()),
            Event::LocatedSelf,
            ran(
                &sibling_install(),
                &[("RUSTUP_TOOLCHAIN", PINNED_TOOLCHAIN), ("RUSTC", "rustc")],
                OutputMode::PassThrough
            ),
            message("    Finished setup"),
        ]
    );
}

// Property: after a `setup` that succeeds, the preflight accepts the driver. Cargo keeps a driver
//   of the version it is asked for, whatever compiler built it, so `setup` has cargo replace each
//   one beside the front end that the preflight refuses, and leaves one that it accepts.
// Relies on: the preflight's verdicts, which `preflight.rs` tests.
#[test]
fn setup_replaces_a_driver_that_the_preflight_refuses() {
    let other_rustc = "rustc 1.98.0-nightly (2222222 2026-11-16)";
    let answers: [(&str, Run, bool); 5] = [
        ("a match", prints(driver_record(VERSION, RUSTC)), false),
        (
            "another compiler",
            prints(driver_record(VERSION, other_rustc)),
            true,
        ),
        (
            "another version",
            prints(driver_record("0.0.1", RUSTC)),
            true,
        ),
        (
            "no `librustc_driver`",
            fails(127, "cannot open shared object file"),
            true,
        ),
        ("no permission to run it", DENIED, true),
    ];
    for (driver, answer, replaced) in answers {
        let front_end = MockFrontEnd::healthy().with_program(&driver_query(), answer);
        assert_eq!(front_end.dispatch_line("setup"), Ok(0), "{driver}");
        let force = if replaced { " --force" } else { "" };
        assert_eq!(
            front_end.programs(),
            [
                toolchain_install(),
                version_query(PINNED_TOOLCHAIN),
                sysroot_query(PINNED_TOOLCHAIN),
                driver_query(),
                format!("{}{force}", sibling_install()),
            ],
            "{driver}"
        );
    }
}

// Property: where cargo chooses the place, `setup` judges the driver that a check finds on `PATH`.
#[test]
fn setup_replaces_a_refused_driver_on_path_when_cargo_chooses_the_place() {
    for (answer, force) in [
        (prints(driver_record(VERSION, RUSTC)), ""),
        (prints(driver_record("0.0.1", RUSTC)), " --force"),
    ] {
        let mut front_end = MockFrontEnd::healthy()
            .with_env("PATH", "/home/u/.cargo/bin")
            .with_program(&driver_query(), answer);
        front_end.exe = Some("/work/target/debug/cargo-cgp".into());
        assert_eq!(front_end.dispatch_line("setup"), Ok(0));
        assert_eq!(
            last_program(&front_end),
            format!("{}{force}", driver_install())
        );
    }
}

// Property: a driver on `PATH` is left alone when `setup` installs beside the front end, where a
//   check finds the new one first.
#[test]
fn setup_leaves_another_driver_on_path_alone() {
    let mut front_end = MockFrontEnd::healthy().with_env("PATH", "/usr/bin");
    front_end.files = vec!["/usr/bin/cargo-cgp-driver".into()];
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    assert_eq!(
        front_end.programs(),
        [toolchain_install(), sibling_install()]
    );
}

// Property: `CARGO_CGP_TOOLCHAIN` takes the pin's place in both installs, and in the question
//   whether the driver has to be replaced.
#[test]
fn setup_follows_the_toolchain_override() {
    let front_end = MockFrontEnd::healthy()
        .with_env("CARGO_CGP_TOOLCHAIN", "nightly-next")
        .with_program(
            &version_query("nightly-next"),
            prints("rustc 2.0.0-nightly (3333333 2027-01-17)\n"),
        )
        .with_program(&sysroot_query("nightly-next"), prints("/next\n"));
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    let events = front_end.events();
    assert!(events.contains(&ran(
        "rustup toolchain install nightly-next -c rustc-dev -c llvm-tools",
        &[],
        OutputMode::PassThrough
    )));
    assert!(events.contains(&ran(
        &format!("{} --force", sibling_install()),
        &[("RUSTUP_TOOLCHAIN", "nightly-next"), ("RUSTC", "rustc")],
        OutputMode::PassThrough
    )));
}

// Property: when the toolchain's install fails, `setup` stops with the reason and does not try the
//   driver's.
#[test]
fn a_failed_toolchain_install_stops_setup_before_the_driver() {
    for (run, expected) in [
        (
            NOT_FOUND,
            format!(
                "error: rustup was not found on PATH, and `cargo cgp setup` installs the toolchain \
                 `{PINNED_TOOLCHAIN}` through rustup\n\n\
                 help: install rustup, or install cargo-cgp through its Nix flake, which needs no \
                 rustup"
            ),
        ),
        (
            DENIED,
            "error: failed to run `rustup toolchain install`\n\n\
             Caused by:\n  Permission denied"
                .to_owned(),
        ),
        (
            fails(1, ""),
            format!("error: `rustup toolchain install {PINNED_TOOLCHAIN}` failed (exit status: 1)"),
        ),
    ] {
        let front_end = MockFrontEnd::healthy().with_program("rustup toolchain install", run);
        assert_eq!(front_end.dispatch_line("setup"), Err(expected));
        assert_eq!(front_end.programs(), [toolchain_install()]);
        assert_eq!(front_end.messages(), [installing_toolchain()]);
    }
}

// Property: when the driver's install fails, `setup` stops with the reason and does not say that it
//   finished.
#[test]
fn a_failed_driver_install_is_not_a_finished_setup() {
    for (run, expected) in [
        (
            NOT_FOUND,
            "error: failed to run `cargo install` for the driver (is cargo on PATH?)\n\n\
             Caused by:\n  No such file or directory"
                .to_owned(),
        ),
        (
            fails(101, ""),
            format!("error: installing cargo-cgp-driver {VERSION} failed (exit status: 101)"),
        ),
    ] {
        let front_end = MockFrontEnd::healthy().with_program("cargo install", run);
        assert_eq!(front_end.dispatch_line("setup"), Err(expected));
        assert_eq!(
            front_end.messages(),
            [installing_toolchain(), installing_driver()]
        );
    }
}

// Property: a front end outside a `bin` directory installs the driver to cargo's default place,
//   with a warning that names the front end's directory.
#[test]
fn a_front_end_outside_a_bin_directory_warns_and_leaves_the_place_to_cargo() {
    let mut front_end = MockFrontEnd::healthy();
    front_end.exe = Some("/work/target/debug/cargo-cgp".into());
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    assert_eq!(
        front_end.programs(),
        [toolchain_install(), driver_install()]
    );
    assert_eq!(
        front_end.messages(),
        [
            installing_toolchain(),
            installing_driver(),
            "warning: cargo-cgp is not in a `bin` directory (/work/target/debug); installing the \
             driver to cargo's default location instead of beside it"
                .to_owned(),
            "    Finished setup".to_owned(),
        ]
    );
}

// Property: a front end that cannot find itself leaves the place to cargo too, and says nothing.
#[test]
fn a_front_end_that_cannot_find_itself_leaves_the_place_to_cargo_in_silence() {
    let mut front_end = MockFrontEnd::healthy();
    front_end.exe = None;
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    assert_eq!(
        front_end.programs(),
        [toolchain_install(), driver_install()]
    );
    assert_eq!(
        front_end.messages(),
        [
            installing_toolchain(),
            installing_driver(),
            "    Finished setup".to_owned(),
        ]
    );
}
