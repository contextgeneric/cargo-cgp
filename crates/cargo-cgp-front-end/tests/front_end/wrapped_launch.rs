//! Tests for the cargo that `check` starts, managed and unmanaged, and for what the front end does
//! when a question before it has no answer. `expand` shares this launch.

// The mock's machine has the paths of a Unix system, which the launch joins and compares.
#![cfg(unix)]

use cargo_cgp_front_end::{
    CanReportError as _, CanRunFrontEnd as _, DYLIB_PATH_VAR, OutputMode, PINNED_TOOLCHAIN,
};

use crate::front_end::mock::{
    DENIED, DRIVER, Event, MockFrontEnd, NOT_FOUND, RUSTC, VERSION, driver_query, driver_record,
    fails, prints, ran, sysroot_query, version_query,
};

/// The search path of the dynamic loader, with `entries` in order.
fn dylib_path(entries: &[&str]) -> String {
    std::env::join_paths(entries)
        .expect("no entry holds the separator")
        .into_string()
        .expect("UTF-8")
}

// Property: a managed run asks for the toolchain's compiler, its sysroot, and the driver's
//   identity, in that order, and then starts cargo. The driver and cargo run under the pinned
//   toolchain, with its sysroot and its libraries in front of the user's own. Cargo gets the driver
//   as its wrapper, the toolchain's compiler in place of one that `RUSTC` names, the user's
//   arguments, and a target directory inside the project's own.
#[test]
fn a_managed_check_runs_cargo_under_the_pinned_toolchain() {
    let front_end = MockFrontEnd::healthy()
        .with_env(DYLIB_PATH_VAR, "/usr/lib")
        .with_env("RUSTC", "/usr/bin/rustc");
    assert_eq!(front_end.dispatch_line("check --workspace"), Ok(0));

    let libraries = dylib_path(&["/sysroot/lib", "/usr/lib"]);
    let pinned = ("RUSTUP_TOOLCHAIN", PINNED_TOOLCHAIN);
    let sysroot = ("CARGO_CGP_SYSROOT", "/sysroot");
    let libraries = (DYLIB_PATH_VAR, libraries.as_str());
    let rustc = format!("/sysroot/bin/rustc{}", std::env::consts::EXE_SUFFIX);
    assert_eq!(
        front_end.events(),
        [
            Event::LocatedSelf,
            ran(&version_query(PINNED_TOOLCHAIN), &[], OutputMode::Capture),
            ran(&sysroot_query(PINNED_TOOLCHAIN), &[], OutputMode::Capture),
            ran(
                &driver_query(),
                &[pinned, sysroot, libraries],
                OutputMode::Capture
            ),
            ran(
                "cargo metadata --no-deps --format-version 1",
                &[pinned],
                OutputMode::Capture
            ),
            ran(
                "cargo check --workspace --target-dir /work/target/cgp",
                &[
                    pinned,
                    sysroot,
                    libraries,
                    ("RUSTC", &rustc),
                    ("RUSTC_WORKSPACE_WRAPPER", DRIVER)
                ],
                OutputMode::PassThrough
            ),
        ]
    );
}

// Property: `CARGO_CGP_TOOLCHAIN` takes the pin's place in every question and in cargo's variables.
#[test]
fn a_managed_check_follows_the_toolchain_override() {
    let front_end = MockFrontEnd::healthy()
        .with_env("CARGO_CGP_TOOLCHAIN", "nightly-next")
        .with_program(&version_query("nightly-next"), prints("rustc next"))
        .with_program(&sysroot_query("nightly-next"), prints("/next"))
        .with_program(
            &driver_query(),
            prints(driver_record(VERSION, "rustc next")),
        );
    assert_eq!(front_end.dispatch_line("check"), Ok(0));

    let toolchains: Vec<_> = front_end
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Ran { line, envs, .. } if !line.starts_with("rustup") => {
                Some(envs.get("RUSTUP_TOOLCHAIN").cloned())
            }
            _ => None,
        })
        .collect();
    assert_eq!(toolchains, vec![Some("nightly-next".to_owned()); 3]);
}

// Property: an empty `CARGO_CGP_DRIVER` or `CARGO_CGP_TOOLCHAIN` counts as one that is not set, so
//   a script can clear either by emptying it.
#[test]
fn an_empty_override_is_none() {
    let front_end = MockFrontEnd::healthy()
        .with_env("CARGO_CGP_DRIVER", "")
        .with_env("CARGO_CGP_TOOLCHAIN", "");
    assert_eq!(front_end.dispatch_line("check"), Ok(0));
    assert_eq!(front_end.events(), {
        let unset = MockFrontEnd::healthy();
        assert_eq!(unset.dispatch_line("check"), Ok(0));
        unset.events()
    });
}

// Property: an unmanaged run neither asks rustup nor tries the driver, and forces no toolchain,
//   also when `CARGO_CGP_TOOLCHAIN` is set. It takes the sysroot of the compiler that `RUSTC`
//   names, or of `rustc`.
#[test]
fn an_unmanaged_check_trusts_the_environments_toolchain() {
    for (rustc, set) in [("rustc", false), ("/nix/bin/rustc", true)] {
        let question = format!("{rustc} --print sysroot");
        let mut front_end = MockFrontEnd::healthy()
            .with_env("CARGO_CGP_NO_MANAGE", "")
            .with_env("CARGO_CGP_TOOLCHAIN", "nightly-next")
            .with_program(&question, prints("/ambient\n"));
        if set {
            front_end = front_end.with_env("RUSTC", rustc);
        }
        assert_eq!(front_end.dispatch_line("check"), Ok(0));
        assert_eq!(
            front_end.events(),
            [
                Event::LocatedSelf,
                ran(&question, &[], OutputMode::Capture),
                ran(
                    "cargo metadata --no-deps --format-version 1",
                    &[],
                    OutputMode::Capture
                ),
                ran(
                    "cargo check --target-dir /work/target/cgp",
                    &[
                        ("CARGO_CGP_SYSROOT", "/ambient"),
                        (DYLIB_PATH_VAR, &dylib_path(&["/ambient/lib"])),
                        ("RUSTC_WORKSPACE_WRAPPER", DRIVER)
                    ],
                    OutputMode::PassThrough
                ),
            ]
        );
    }
}

// Property: an unmanaged run whose compiler does not answer stops before cargo, and its report
//   names that compiler.
#[test]
fn an_unmanaged_check_names_the_compiler_that_failed() {
    for (run, expected) in [
        (
            NOT_FOUND,
            "error: failed to run `/nix/bin/rustc --print sysroot`\n\n\
             Caused by:\n  No such file or directory",
        ),
        (
            fails(1, ""),
            "error: `/nix/bin/rustc --print sysroot` failed (exit status: 1)",
        ),
    ] {
        let question = "/nix/bin/rustc --print sysroot";
        let front_end = MockFrontEnd::healthy()
            .with_env("CARGO_CGP_NO_MANAGE", "1")
            .with_env("RUSTC", "/nix/bin/rustc")
            .with_program(question, run);
        assert_eq!(front_end.dispatch_line("check"), Err(expected.to_owned()));
        assert_eq!(front_end.programs(), [question]);
    }
}

// Property: the leading `cgp` that cargo inserts changes nothing about a run, and the arguments
//   after the subcommand reach cargo.
#[test]
fn a_check_through_cargo_is_the_check_run_directly() {
    let through_cargo = MockFrontEnd::healthy();
    let direct = MockFrontEnd::healthy();
    for (front_end, line) in [
        (&through_cargo, "cargo-cgp cgp check -p cgp"),
        (&direct, "cargo-cgp check -p cgp"),
    ] {
        let args = line.split(' ').map(Into::into).collect();
        let code = front_end
            .run(args)
            .map_err(|error| front_end.error_report(&error));
        assert_eq!(code, Ok(0), "{line}");
    }
    assert_eq!(through_cargo.events(), direct.events());
    assert_eq!(
        direct.programs().last().map(String::as_str),
        Some("cargo check -p cgp --target-dir /work/target/cgp")
    );
}

// Property: the exit code of a check is cargo's.
#[test]
fn a_failed_check_keeps_cargos_exit_code() {
    let front_end = MockFrontEnd::healthy().with_program("cargo check", fails(101, ""));
    assert_eq!(front_end.dispatch_line("check"), Ok(101));
}

// Property: a cargo that does not start is an error with the operating system's own as the cause.
#[test]
fn a_cargo_that_does_not_start_is_an_error() {
    let front_end = MockFrontEnd::healthy().with_program("cargo check", NOT_FOUND);
    assert_eq!(
        front_end.dispatch_line("check"),
        Err("error: failed to run `cargo check` (is cargo on PATH?)\n\n\
             Caused by:\n  No such file or directory"
            .to_owned())
    );
}

// Property: a front end that cannot find itself stops before it runs anything, unless
//   `CARGO_CGP_DRIVER` names the driver, and then it does not ask.
#[test]
fn the_front_ends_own_path_is_needed_only_without_an_override() {
    let mut front_end = MockFrontEnd::healthy();
    front_end.exe = None;
    assert_eq!(
        front_end.dispatch_line("check"),
        Err(
            "error: failed to locate the running cargo-cgp executable\n\n\
             Caused by:\n  no such process"
                .to_owned()
        )
    );
    assert_eq!(front_end.events(), [Event::LocatedSelf]);

    let mut front_end = MockFrontEnd::healthy()
        .with_env("CARGO_CGP_DRIVER", "/opt/driver")
        .with_program(
            "/opt/driver --version",
            prints(driver_record(VERSION, RUSTC)),
        );
    front_end.exe = None;
    assert_eq!(front_end.dispatch_line("check"), Ok(0));
    assert!(!front_end.events().contains(&Event::LocatedSelf));
    assert_eq!(wrapper_of_cargo(&front_end), "/opt/driver");
}

// Property: a driver from `CARGO_CGP_DRIVER` that does not match stops the run with the reason
//   alone. `setup` installs another driver, and the variable would still win.
#[test]
fn a_refused_driver_from_the_override_does_not_name_setup() {
    for (run, expected) in [
        (NOT_FOUND, "No such file or directory".to_owned()),
        (
            prints(driver_record("0.0.1", RUSTC)),
            format!(
                "is version 0.0.1, but this cargo-cgp is {VERSION} (the two are out of lockstep)"
            ),
        ),
    ] {
        let front_end = MockFrontEnd::healthy()
            .with_env("CARGO_CGP_DRIVER", "/opt/driver")
            .with_program("/opt/driver --version", run);
        let report = front_end
            .dispatch_line("check")
            .expect_err("the driver does not match");
        assert!(report.ends_with(&expected), "{report}");
        assert!(
            report.contains("the cargo-cgp-driver at /opt/driver (from CARGO_CGP_DRIVER)"),
            "{report}"
        );
    }
}

// Property: a driver that is only on `PATH` is the one that is checked and that cargo runs.
#[test]
fn a_driver_on_path_serves_when_none_is_beside_the_front_end() {
    let on_path = "/usr/bin/cargo-cgp-driver";
    let mut front_end = MockFrontEnd::healthy()
        .with_env("PATH", "/usr/bin")
        .with_program(
            &format!("{on_path} --version"),
            prints(driver_record(VERSION, RUSTC)),
        );
    front_end.files = vec![on_path.into()];
    assert_eq!(front_end.dispatch_line("check"), Ok(0));
    assert_eq!(front_end.programs()[2], format!("{on_path} --version"));
    assert_eq!(wrapper_of_cargo(&front_end), on_path);
}

/// The wrapper that the wrapped cargo got. It panics when the start of that cargo is not the last
/// event.
fn wrapper_of_cargo(front_end: &MockFrontEnd) -> String {
    match front_end.events().pop() {
        Some(Event::Ran { line, envs, .. }) if line.starts_with("cargo check") => {
            envs["RUSTC_WORKSPACE_WRAPPER"].clone()
        }
        other => panic!("cargo runs last, not {other:?}"),
    }
}

// Property: a wrapper of the user's own gives way to the driver with one warning, printed before
//   cargo starts, and the run goes on. The driver itself in that variable gives none.
#[test]
fn a_replaced_wrapper_is_warned_about_before_cargo_starts() {
    let front_end = MockFrontEnd::healthy().with_env("RUSTC_WORKSPACE_WRAPPER", "clippy-driver");
    assert_eq!(front_end.dispatch_line("check"), Ok(0));
    let warning = "warning: RUSTC_WORKSPACE_WRAPPER is set to `clippy-driver`; cargo-cgp replaces it \
                   with its driver for this run, so that wrapper does not run";
    assert_eq!(front_end.messages(), [warning]);
    // `wrapper_of_cargo` checks that cargo is the last event, so the warning came before it.
    assert_eq!(wrapper_of_cargo(&front_end), DRIVER);

    let front_end = MockFrontEnd::healthy().with_env("RUSTC_WORKSPACE_WRAPPER", DRIVER);
    assert_eq!(front_end.dispatch_line("check"), Ok(0));
    assert_eq!(front_end.messages(), [""; 0]);
}

// Property: when cargo cannot name the project's target directory, the run says nothing about it
//   and builds into the relative `target/cgp`.
#[test]
fn an_unknown_target_directory_falls_back_in_silence() {
    for run in [
        DENIED,
        fails(101, "error: no manifest\n"),
        prints("no JSON"),
    ] {
        let front_end = MockFrontEnd::healthy().with_program("cargo metadata", run.clone());
        assert_eq!(front_end.dispatch_line("check"), Ok(0), "{run:?}");
        assert_eq!(front_end.messages(), [""; 0], "{run:?}");
        assert_eq!(
            front_end.programs().last().map(String::as_str),
            Some("cargo check --target-dir target/cgp"),
            "{run:?}"
        );
    }
}

// Property: with a `build.build-dir` of the project's own, the check builds in a subdirectory of
//   that one too, so that it does not wait for the lock of a build there.
#[test]
fn a_configured_build_directory_gets_a_subdirectory_too() {
    let front_end = MockFrontEnd::healthy().with_program(
        "cargo metadata",
        prints(r#"{"target_directory":"/work/target","build_directory":"/fast/build"}"#),
    );
    assert_eq!(front_end.dispatch_line("check"), Ok(0));
    assert_eq!(
        front_end.programs().last().map(String::as_str),
        Some(
            "cargo check --target-dir /work/target/cgp --config build.build-dir=\"/fast/build/cgp\""
        )
    );
}

// Property: a target directory that the user chose is kept, and cargo is not asked for another.
#[test]
fn a_forwarded_target_directory_is_not_looked_up() {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(front_end.dispatch_line("check --target-dir out"), Ok(0));
    assert_eq!(
        front_end.programs()[3..],
        ["cargo check --target-dir out"],
        "cargo follows the preflight's three questions"
    );
}
