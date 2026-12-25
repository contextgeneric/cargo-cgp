//! Log fields of two concrete types that are not `LogValue`s: one with both formatting traits, one
//! with neither.
//!
//! `Version` implements `Display` and derives `Debug`, so it can be logged as `%version` or
//! `?version`. `Token` implements neither, so no shorthand logs it. Each `log_info!` call fails
//! with rustc's `E0277`, and the tool rewords both as `[CGP-E083]`. The help for `version` names
//! both shorthands, and `token` gets no help.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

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
