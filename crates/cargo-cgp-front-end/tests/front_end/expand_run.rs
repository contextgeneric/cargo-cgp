//! Tests for running `expand`: the cargo that it starts, the expansion that it prints, and each
//! failure. `expand.rs` tests its helpers alone.

// The mock's machine has the paths of a Unix system, which the launch joins and compares.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use cargo_cgp_front_end::expand_help_text;

use crate::front_end::mock::{Event, MockFrontEnd, NOT_FOUND, fails, prints};

/// The file that the wrapped cargo was told to write the expansion to, from its line, and the line
/// with `<file>` in its place.
fn cargo_line(front_end: &MockFrontEnd) -> (PathBuf, String) {
    let line = front_end.programs().pop().expect("cargo ran");
    let flag = "--cgp-expand=";
    let start = line.find(flag).expect("the flag with the file") + flag.len();
    let end = line[start..]
        .find(' ')
        .map_or(line.len(), |length| start + length);
    let file = line[start..end].to_owned();
    (file.clone().into(), line.replace(&file, "<file>"))
}

// Property: `expand` starts `cargo rustc` with the user's arguments, the `check` profile, and the
//   driver's two flags after the separator. It then prints what the driver wrote to the file that
//   it named, as it stands, and removes the directory of that file.
#[test]
fn an_expansion_is_read_from_the_named_file_and_printed() {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(
        front_end.dispatch_line("expand --lib --item shapes::Rectangle"),
        Ok(0)
    );

    let (file, line) = cargo_line(&front_end);
    assert_eq!(
        line,
        "cargo rustc --lib --profile check --target-dir /work/target/cgp -- --cgp-expand=<file> \
         --cgp-expand-item=shapes::Rectangle"
    );
    assert!(
        front_end
            .events()
            .contains(&Event::ReadExpansion(file.clone()))
    );
    assert_eq!(front_end.answers(), ["struct App;\n"]);
    assert_eq!(front_end.messages(), [""; 0]);
    assert!(
        !file.parent().is_some_and(Path::exists),
        "the directory goes with the run"
    );
}

// Property: a profile that the user chose is the only one that cargo gets.
#[test]
fn a_chosen_profile_replaces_the_check_profile() {
    let front_end = MockFrontEnd::healthy();
    assert_eq!(front_end.dispatch_line("expand --release"), Ok(0));
    assert_eq!(
        cargo_line(&front_end).1,
        "cargo rustc --release --target-dir /work/target/cgp -- --cgp-expand=<file>"
    );
}

// Property: an expansion is printed also when cargo failed, whose exit code is kept.
#[test]
fn an_expansion_with_errors_is_printed_with_cargos_exit_code() {
    let front_end = MockFrontEnd::healthy().with_program("cargo rustc", fails(101, ""));
    assert_eq!(front_end.dispatch_line("expand"), Ok(101));
    assert_eq!(front_end.answers(), ["struct App;\n"]);
}

// Property: without an expansion, `expand` prints nothing on stdout, says on stderr that nothing
//   came back, and fails, also when cargo succeeded.
#[test]
fn a_run_without_an_expansion_says_so_and_fails() {
    for (run, code) in [(prints(""), 1), (fails(101, ""), 101)] {
        let mut front_end = MockFrontEnd::healthy().with_program("cargo rustc", run);
        front_end.expansion = None;
        assert_eq!(front_end.dispatch_line("expand"), Ok(code));
        assert_eq!(front_end.answers(), [""; 0]);
        assert_eq!(
            front_end.messages(),
            ["error: no expansion was produced; see the errors above"]
        );
    }
}

// Property: a request for help is answered without running a program, and an answer that cannot be
//   written is an error with the write's own as the cause.
#[test]
fn help_is_answered_without_running_anything() {
    let mut front_end = MockFrontEnd::healthy();
    assert_eq!(front_end.dispatch_line("expand --lib --help"), Ok(0));
    assert_eq!(
        front_end.events(),
        [Event::Answer(format!("{}\n", expand_help_text()))]
    );

    front_end.stdout_works = false;
    assert_eq!(
        front_end.dispatch_line("expand --help"),
        Err("error: failed to write the help to stdout\n\n\
             Caused by:\n  No space left on device"
            .to_owned())
    );
}

// Property: a mistake in `--item`, and a directory that cannot be created, stop the run before it
//   runs a program or prints anything.
#[test]
fn a_run_that_cannot_begin_runs_nothing() {
    let mut front_end = MockFrontEnd::healthy();
    assert_eq!(
        front_end.dispatch_line("expand --item"),
        Err("error: `--item` needs the path of a module or item to expand".to_owned())
    );

    front_end.has_temp_dir = false;
    assert_eq!(
        front_end.dispatch_line("expand"),
        Err(
            "error: failed to create a private directory for the expansion\n\n\
             Caused by:\n  No space left on device"
                .to_owned()
        )
    );
    assert_eq!(front_end.events(), []);
}

// Property: a cargo that does not start, and an expansion that cannot be written, are errors with
//   the operating system's own as the cause.
#[test]
fn a_run_that_breaks_off_names_the_step() {
    let front_end = MockFrontEnd::healthy().with_program("cargo rustc", NOT_FOUND);
    assert_eq!(
        front_end.dispatch_line("expand"),
        Err("error: failed to run `cargo rustc` (is cargo on PATH?)\n\n\
             Caused by:\n  No such file or directory"
            .to_owned())
    );

    let mut front_end = MockFrontEnd::healthy();
    front_end.stdout_works = false;
    assert_eq!(
        front_end.dispatch_line("expand"),
        Err("error: failed to write the expansion to stdout\n\n\
             Caused by:\n  No space left on device"
            .to_owned())
    );
}
