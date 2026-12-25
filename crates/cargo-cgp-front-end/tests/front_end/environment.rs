//! Tests for reading a variable as text ([`cargo_cgp_front_end::CanReadEnvText`]).

use std::ffi::OsString;

use cargo_cgp_front_end::{CanReadEnv, CanReadEnvText as _};

/// A context whose only variable is `SET`.
struct OneVariable(OsString);

impl CanReadEnv for OneVariable {
    fn env_var(&self, name: &str) -> Option<OsString> {
        (name == "SET").then(|| self.0.clone())
    }
}

// Property: a variable that is set to text gives that text, an empty one included, and one that is
//   not set gives the default.
#[test]
fn a_set_variable_wins_over_the_default() {
    assert_eq!(
        OneVariable("value".into()).env_text_or("SET", "rustc"),
        "value"
    );
    assert_eq!(OneVariable("".into()).env_text_or("SET", "rustc"), "");
    assert_eq!(
        OneVariable("value".into()).env_text_or("OTHER", "rustc"),
        "rustc"
    );
}

// Property: a value that is not valid Unicode gives the default.
#[cfg(unix)]
#[test]
fn a_value_that_is_not_unicode_gives_the_default() {
    use std::os::unix::ffi::OsStringExt;

    let value = OsString::from_vec(vec![b'r', 0xff]);
    assert_eq!(OneVariable(value).env_text_or("SET", "rustc"), "rustc");
}
