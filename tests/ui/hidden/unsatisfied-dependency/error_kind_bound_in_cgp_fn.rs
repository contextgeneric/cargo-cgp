//! An `ErrorImplKind` bound that a `#[cgp_fn]` writes, outside any error raiser.
//!
//! `log_failure` takes every `E: ErrorImplKind`, and the call gives it a `ConfigError`, which does
//! not implement `core::error::Error`. The headline and the `help` name that trait, although the
//! bound is on the kind.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E132

use cgp::core::base::traits::ErrorImplKind;
use cgp::prelude::*;

#[cgp_fn]
pub fn log_failure<E: ErrorImplKind>(&self, _error: &E) {}

#[derive(Debug)]
pub struct ConfigError {
    pub line: u32,
}

pub struct App;

fn main() {
    App.log_failure(&ConfigError { line: 1 });
}
