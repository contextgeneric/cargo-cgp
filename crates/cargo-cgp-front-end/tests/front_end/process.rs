//! Tests for running a program ([`cargo_cgp_front_end::RunOsProcess`]) and for the request that
//! names it.

use std::ffi::OsStr;

use cargo_cgp_front_end::ProcessRequest;

// Property: the value of a variable is the last one that the request sets, as a child process gets
//   it, and a variable that the request leaves alone has none.
#[test]
fn the_last_value_of_a_variable_counts() {
    let request = ProcessRequest::new("cargo")
        .env("A", "first")
        .env("B", "other")
        .env("A", "last");
    assert_eq!(request.env_value("A"), Some(OsStr::new("last")));
    assert_eq!(request.env_value("B"), Some(OsStr::new("other")));
    assert_eq!(request.env_value("C"), None);
}

#[cfg(unix)]
mod unix {
    use std::io::ErrorKind;

    use cargo_cgp_front_end::{CanRunProcess as _, OutputMode, ProcessOutput, ProcessRequest};

    use crate::front_end::support::OsFrontEnd;

    /// A shell that prints its first argument and the variable `SET` on stdout, and `err` on
    /// stderr, and then fails.
    fn failing_shell() -> ProcessRequest {
        let script = "echo \"$1 $SET\"; echo err >&2; exit 3";
        ProcessRequest::new("sh")
            .args(["-c", script, "sh", "first"])
            .env("SET", "earlier")
            .env("SET", "value")
    }

    // Property: a captured program that fails is an answer, with its code, its status in the
    //   operating system's words, and what it printed. It got its arguments and its variables.
    #[test]
    fn a_captured_program_answers_with_what_it_printed() {
        let output = OsFrontEnd.run_process(&failing_shell(), OutputMode::Capture);
        assert_eq!(
            output.expect("the shell starts"),
            ProcessOutput {
                success: false,
                code: 3,
                status: "exit status: 3".into(),
                stdout: b"first value\n".to_vec(),
                stderr: b"err\n".to_vec(),
            }
        );
    }

    // Property: a program that does not start is the operating system's error, whose kind tells a
    //   missing program from the others.
    #[test]
    fn a_missing_program_is_the_systems_own_error() {
        for mode in [OutputMode::Capture, OutputMode::PassThrough] {
            let request = ProcessRequest::new("cargo-cgp-no-such-program");
            let error = OsFrontEnd
                .run_process(&request, mode)
                .expect_err("no such program");
            assert_eq!(error.kind(), ErrorKind::NotFound, "{mode:?}");
        }
    }

    // Property: a program whose output passes through answers with its code and its status alone,
    //   whether it succeeds or fails, also when it printed something.
    #[test]
    fn a_passed_through_program_answers_with_its_status() {
        for (code, success) in [(0, true), (3, false)] {
            let script = format!("echo passed through; exit {code}");
            let request = ProcessRequest::new("sh").args(["-c", &script]);
            let output = OsFrontEnd.run_process(&request, OutputMode::PassThrough);
            assert_eq!(
                output.expect("the shell starts"),
                ProcessOutput {
                    success,
                    code,
                    status: format!("exit status: {code}"),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                }
            );
        }
    }
}
