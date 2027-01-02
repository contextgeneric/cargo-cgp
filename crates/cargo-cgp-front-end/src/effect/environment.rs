//! Reading the front end's own environment variables.

use std::env;
use std::ffi::OsString;

use cgp::prelude::*;

/// Reading a variable of the front end's own environment.
#[cgp_component(EnvReader)]
pub trait CanReadEnv {
    /// The value of the variable `name`, or `None` when it is not set.
    fn env_var(&self, name: &str) -> Option<OsString>;
}

/// Reads the process's own environment.
#[cgp_impl(new ReadOsEnv)]
impl EnvReader {
    fn env_var(&self, name: &str) -> Option<OsString> {
        env::var_os(name)
    }
}

/// The value of the variable `name`, or `None` when it is not set or is empty.
#[cgp_fn(CanReadOverride)]
#[uses(CanReadEnv)]
pub fn override_var(&self, name: &str) -> Option<OsString> {
    self.env_var(name).filter(|value| !value.is_empty())
}

/// The value of the variable `name` as text, or `default` when it is not set or is not valid
/// Unicode.
#[cgp_fn(CanReadEnvText)]
#[uses(CanReadEnv)]
pub fn env_text_or(&self, name: &str, default: &str) -> String {
    self.env_var(name)
        .and_then(|value| value.into_string().ok())
        .unwrap_or_else(|| default.to_owned())
}
