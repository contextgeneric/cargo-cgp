//! Tests for the replaced-wrapper warning
//! ([`cargo_cgp_front_end::launch::workspace_wrapper_warning`]).

use std::ffi::OsStr;
use std::path::Path;

use cargo_cgp_front_end::launch::workspace_wrapper_warning;

const DRIVER: &str = "/home/u/.cargo/bin/cargo-cgp-driver";

#[test]
fn a_users_wrapper_is_named_in_the_warning() {
    let warning =
        workspace_wrapper_warning(Some(OsStr::new("/usr/bin/my-wrapper")), Path::new(DRIVER))
            .expect("a wrapper of the user's own is replaced");
    assert_eq!(
        warning,
        "warning: RUSTC_WORKSPACE_WRAPPER is set to `/usr/bin/my-wrapper`; cargo-cgp replaces it \
         with its driver for this run, so that wrapper does not run"
    );
}

#[test]
fn nothing_to_replace_gives_no_warning() {
    let driver = Path::new(DRIVER);
    assert_eq!(workspace_wrapper_warning(None, driver), None);
    assert_eq!(
        workspace_wrapper_warning(Some(OsStr::new("")), driver),
        None
    );
    // A front-end run inside another one sees its own driver there already.
    assert_eq!(
        workspace_wrapper_warning(Some(OsStr::new(DRIVER)), driver),
        None
    );
}
