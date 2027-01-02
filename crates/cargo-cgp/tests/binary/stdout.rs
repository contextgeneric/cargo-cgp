//! Tests for what the binary prints itself, on a stream whose reader has closed the pipe.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::{fs, io};

/// A working directory under the system temp directory, unique to this process, removed on drop so
/// a failing assertion still cleans up.
struct WorkDir(PathBuf);

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Property: a message that nobody reads is dropped, so the front end ends with the exit code of its
//   error, 1, and not with the 101 of a panic, as under `cargo cgp check 2>&1 | head -1`.
// Reaches: `bogus` is no subcommand, so the front end reports an error on stderr, whose read end is
//   closed before it starts.
#[test]
fn a_closed_stderr_keeps_the_exit_code() {
    let (reader, writer) = io::pipe().expect("creating a pipe");
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_cargo-cgp"))
        .arg("bogus")
        .stderr(writer)
        .status()
        .expect("running the front-end");
    assert_eq!(status.code(), Some(1));
}

/// A stdout whose reader is gone ends each of the front-end's answers quietly and successfully, as
/// `expand` already ends, rather than with `println!`'s panic. A user meets it by piping the help
/// into a reader that stops early, as `cargo cgp --help | head -1` does.
// Property: for each answer the front-end prints itself (the help, the version, and each
//   subcommand's help), a stdout closed before the front-end starts ends it with code 0 and no
//   panic on stderr.
// Reaches: the pipe's read end is closed before the front-end starts, so its first write fails;
//   none of these answers runs cargo, so the run needs no project.
#[test]
fn a_closed_stdout_ends_each_answer_quietly() {
    let dir = WorkDir(
        std::env::temp_dir().join(format!("cargo-cgp-front-end-stdout-{}", std::process::id())),
    );
    fs::create_dir_all(&dir.0).expect("creating the working directory");

    for args in [
        &["--help"][..],
        &["--version"][..],
        &[][..],
        &["expand", "--help"][..],
        &["setup", "--help"][..],
        &["update", "--help"][..],
    ] {
        let (reader, writer) = io::pipe().expect("creating a pipe");
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_cargo-cgp"))
            .args(args)
            .stdout(writer)
            .stderr(Stdio::piped())
            .current_dir(&dir.0)
            .output()
            .expect("running the front-end");
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(0), "{args:?}: {stderr}");
        assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
    }
}
