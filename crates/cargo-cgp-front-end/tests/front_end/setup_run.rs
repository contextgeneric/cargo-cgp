//! Tests for running `setup`: its two installs, and what each failure stops. `setup.rs` tests the
//! arguments of the driver's install alone.

use cargo_cgp_front_end::{OutputMode, PINNED_TOOLCHAIN};

use crate::front_end::mock::{
    DENIED, Event, MockFrontEnd, NOT_FOUND, VERSION, fails, message, ran,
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

// Property: `setup` installs the toolchain with the components that the driver links, and then the
//   driver of its own version, built under that toolchain and placed beside the front end. A status
//   line comes before each install, and one after both.
#[test]
fn setup_installs_the_toolchain_and_then_the_driver() {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    assert_eq!(
        front_end.events(),
        [
            message(&installing_toolchain()),
            ran(&toolchain_install(), &[], OutputMode::PassThrough),
            message(&installing_driver()),
            Event::LocatedSelf,
            ran(
                &format!("{} --root /home/u/.cargo", driver_install()),
                &[("RUSTUP_TOOLCHAIN", PINNED_TOOLCHAIN)],
                OutputMode::PassThrough
            ),
            message("    Finished setup"),
        ]
    );
}

// Property: `CARGO_CGP_TOOLCHAIN` takes the pin's place in both installs.
#[test]
fn setup_follows_the_toolchain_override() {
    let front_end = MockFrontEnd::healthy().with_env("CARGO_CGP_TOOLCHAIN", "nightly-next");
    assert_eq!(front_end.dispatch_line("setup"), Ok(0));
    let events = front_end.events();
    assert!(events.contains(&ran(
        "rustup toolchain install nightly-next -c rustc-dev -c llvm-tools",
        &[],
        OutputMode::PassThrough
    )));
    assert!(events.contains(&ran(
        &format!("{} --root /home/u/.cargo", driver_install()),
        &[("RUSTUP_TOOLCHAIN", "nightly-next")],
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
