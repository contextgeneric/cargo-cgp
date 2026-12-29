//! Tests for building the dynamic-library search path ([`cargo_cgp_front_end::CanJoinDylibPath`]).

use std::ffi::OsString;
use std::path::Path;

use cargo_cgp_front_end::CanJoinDylibPath;
#[cfg(unix)]
use cargo_cgp_front_end::{CanReportError as _, DYLIB_PATH_VAR};

use crate::front_end::support::OsFrontEnd;

// Property: the given directory comes first, and the existing entries follow in their order.
#[test]
fn the_sysroot_library_comes_first() {
    let existing = std::env::join_paths(["/usr/lib", "/opt/lib"]).unwrap();
    let joined = OsFrontEnd::dylib_search_path(Path::new("/sysroot/lib"), Some(&existing)).unwrap();

    let entries: Vec<_> = std::env::split_paths(&joined).collect();
    assert_eq!(
        entries,
        [
            Path::new("/sysroot/lib"),
            Path::new("/usr/lib"),
            Path::new("/opt/lib")
        ]
    );
}

// Property: without existing entries, the search path is the given directory alone.
#[test]
fn an_unset_search_path_holds_the_sysroot_library_alone() {
    let joined = OsFrontEnd::dylib_search_path(Path::new("/sysroot/lib"), None).unwrap();
    assert_eq!(joined, OsString::from("/sysroot/lib"));
}

// Property: a directory that cannot be one entry of the list is an error that names it.
#[cfg(unix)]
#[test]
fn a_directory_holding_the_separator_is_an_error() {
    // A path with `:` in it cannot be one entry of a `:`-separated list.
    let error = OsFrontEnd::dylib_search_path(Path::new("/home/a:b/sysroot/lib"), None)
        .expect_err("an unjoinable directory is reported, not a panic");
    assert_eq!(
        OsFrontEnd.error_report(&error),
        format!(
            "error: the toolchain library directory /home/a:b/sysroot/lib cannot be added to \
             {DYLIB_PATH_VAR}\n\n\
             Caused by:\n  path segment contains separator `:`"
        )
    );
}
