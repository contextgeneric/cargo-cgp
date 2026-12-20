//! Log fields of two concrete types that are not `LogValue`s: one with both formatting traits, one
//! with neither.
//!
//! `Version` implements `Display` and derives `Debug`, so it can be logged as `%version` or
//! `?version`. `Token` implements neither, so no shorthand logs it. Each `log_info!` call fails
//! with rustc's `E0277`, which lists the trait's other implementors, and the tool passes both
//! through.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use core::fmt;

use cgp::prelude::*;

#[derive(Debug)]
pub struct Version {
    pub major: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}", self.major)
    }
}

pub struct Token {
    pub secret: u64,
}

#[cgp_fn]
#[handle_log]
pub fn log_version(&self, version: &Version) {
    log_info!(version = version; "version");
}

#[cgp_fn]
#[handle_log]
pub fn log_token(&self, token: &Token) {
    log_info!(token = token; "token");
}

fn main() {}
