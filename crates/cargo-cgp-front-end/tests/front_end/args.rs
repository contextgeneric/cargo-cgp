//! Tests for process-argument normalization ([`cargo_cgp_front_end::strip_subcommand`]).

use cargo_cgp_front_end::strip_subcommand;

use crate::front_end::support::OsFrontEnd;

fn strip(args: &[&str]) -> Vec<String> {
    strip_subcommand(args.iter().map(|s| s.to_string()), "cgp")
}

#[test]
fn strips_inserted_subcommand() {
    assert_eq!(strip(&["cargo-cgp", "cgp", "check"]), ["check"]);
}

#[test]
fn handles_direct_invocation() {
    assert_eq!(strip(&["cargo-cgp", "check"]), ["check"]);
}

#[test]
fn keeps_a_later_matching_token() {
    assert_eq!(strip(&["cargo-cgp", "check", "cgp"]), ["check", "cgp"]);
}

#[test]
fn empty_when_only_program_name() {
    assert!(strip(&["cargo-cgp"]).is_empty());
}

// Property: arguments that are all valid Unicode are given as they are, in order.
#[test]
fn unicode_arguments_pass_through() {
    use std::ffi::OsString;

    use cargo_cgp_front_end::CanDecodeArgs;

    let args =
        OsFrontEnd::utf8_args([OsString::from("cargo-cgp"), OsString::from("check")]).unwrap();
    assert_eq!(args, ["cargo-cgp", "check"]);
}

// Property: the report counts the arguments from the program's own name, which is argument 0, and
//   quotes the first that is not valid Unicode with its bad bytes escaped.
#[cfg(unix)]
#[test]
fn a_non_unicode_argument_is_an_error_naming_it() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    use cargo_cgp_front_end::{CanDecodeArgs, CanReportError as _};

    let error = OsFrontEnd::utf8_args([
        OsString::from("cargo-cgp"),
        OsString::from("check"),
        OsString::from_vec(b"--manifest-path=\xff".to_vec()),
        OsString::from_vec(b"\xfe".to_vec()),
    ])
    .expect_err("a non-Unicode argument is rejected, not a panic");
    assert_eq!(
        OsFrontEnd.error_report(&error),
        r#"error: argument 2 is not valid Unicode: "--manifest-path=\xFF""#
    );
}
