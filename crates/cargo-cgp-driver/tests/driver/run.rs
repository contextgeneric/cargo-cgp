//! Tests that run the built driver binary, for the behavior of its entrypoint and of the emitter
//! that it installs.

/// A non-Unicode argument is reported as rustc reports one, not a panic. rustc's own ICE hook reads
/// `env::args` when `RUST_BACKTRACE` is unset, so the case is run with it unset.
#[cfg(unix)]
#[test]
fn a_non_unicode_argument_is_an_error() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::process::Command;

    let output = Command::new(env!("CARGO_BIN_EXE_cargo-cgp-driver"))
        .arg("/toolchain/bin/rustc")
        .arg(OsString::from_vec(b"--cfg=\xff".to_vec()))
        .env_remove("RUST_BACKTRACE")
        .current_dir(std::env::temp_dir())
        .output()
        .expect("running the driver");
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("argument 2 is not valid Unicode"),
        "{stderr}"
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
}

/// A stdout whose reader is gone ends the driver quietly, rather than by a `println!` panic that
/// prints an ICE report and leaves a `rustc-ice-*.txt` file in the working directory. A user meets
/// it by piping a direct invocation into a reader that stops early, as
/// `cargo-cgp-driver <rustc> -vV | head -1` does.
// Property: for each invocation that writes to stdout, a closed stdout ends the process with no panic
//   on stderr and no ICE file in the working directory: wrapper mode's `-vV` with rustc's code for a
//   failed print, 1, and direct mode's `--version` with 0, as the front-end's `expand` ends.
// Reaches: the pipe's read end is closed before the driver starts, so its first write fails; in
//   wrapper mode that is rustc's own print, which `is_closed_stdout_panic`'s tests cover the
//   later `println!` of (`containment.rs`), since a reader closing midway is a race.
#[cfg(unix)]
#[test]
fn a_closed_stdout_ends_the_driver_quietly() {
    use std::fs;
    use std::process::{Command, Stdio};

    /// The working directory, removed on drop so a failing assertion still cleans up.
    struct WorkDir(std::path::PathBuf);
    impl Drop for WorkDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let work = WorkDir(
        std::env::temp_dir().join(format!("cargo-cgp-closed-stdout-{}", std::process::id())),
    );
    let dir = &work.0;
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).expect("creating the working directory");

    for (args, code) in [
        (&["/toolchain/bin/rustc", "-vV"][..], 1),
        (&["--version"][..], 0),
    ] {
        let (reader, writer) = std::io::pipe().expect("creating a pipe");
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_cargo-cgp-driver"))
            .args(args)
            .stdout(writer)
            .stderr(Stdio::piped())
            .current_dir(dir)
            .output()
            .expect("running the driver");
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(code), "{args:?}: {stderr}");
        assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
    }
    let leftovers: Vec<_> = fs::read_dir(dir)
        .expect("reading the working directory")
        .map(|entry| entry.expect("a directory entry").file_name())
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

/// Run the driver as cargo's wrapper does, on `source` from its standard input, and return what it
/// writes to stderr.
fn compile(source: &str, flags: &[&str]) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut driver = Command::new(env!("CARGO_BIN_EXE_cargo-cgp-driver"))
        .args([
            "/toolchain/bin/rustc",
            "-",
            "--crate-type=lib",
            "--emit=metadata",
        ])
        .args(flags)
        .current_dir(env!("CARGO_TARGET_TMPDIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("running the driver");
    let mut stdin = driver.stdin.take().expect("stdin is piped");
    stdin
        .write_all(source.as_bytes())
        .expect("writing the source");
    drop(stdin);
    let output = driver.wait_with_output().expect("waiting for the driver");
    String::from_utf8(output.stderr).expect("the driver writes UTF-8")
}

// Concern: each output format has an emitter of its own, which buffers every diagnostic until it is
//   dropped. Cargo asks for JSON alone, so no UI fixture would show that the emitter for
//   human-readable output is not installed or loses what it holds.
// Property: for each output format, a direct run prints an error of the analysis once, in that
//   format and with the tool's edit.
// Sample: a trait with more implementors than rustc lists needs no CGP. The tool cuts the list back
//   to rustc's length, which the `--verbose` that the driver passes lifts.
#[test]
fn each_output_format_prints_the_edited_error() {
    let source = "pub trait Area {}
        impl Area for u8 {} impl Area for u16 {} impl Area for u32 {} impl Area for u64 {}
        impl Area for i8 {} impl Area for i16 {} impl Area for i32 {} impl Area for i64 {}
        impl Area for f32 {} impl Area for f64 {}
        pub fn measure<T: Area>(_: T) {}
        pub fn run() { measure(\"wide\") }";
    let header = "error[E0277]: the trait bound `&str: Area` is not satisfied";
    for (flag, opening) in [
        ("--color=never", header),
        ("--error-format=json", r#"{"$message_type":"diagnostic","#),
    ] {
        let stderr = compile(source, &[flag]);
        assert!(stderr.starts_with(opening), "{flag}: {stderr}");
        // The JSON form carries the human-readable one as its rendered text.
        assert_eq!(stderr.matches(header).count(), 1, "{flag}: {stderr}");
        assert!(stderr.contains("and 2 others"), "{flag}: {stderr}");
    }
}
