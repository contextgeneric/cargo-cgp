#![feature(prelude_import)]
//! An `ErrorImplKind` bound that a `#[cgp_fn]` writes, outside any error raiser.
//!
//! `log_failure` takes every `E: ErrorImplKind`, and the call gives it a `ConfigError`, which does
//! not implement `core::error::Error`. The headline and the chain name the bound on the kind, and
//! not the trait that the type lacks.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::base::traits::ErrorImplKind;
use cgp::prelude::*;
///The trait for the `log_failure` operation.
pub trait LogFailure<E: ErrorImplKind> {
    ///The `log_failure` operation.
    fn log_failure(&self, _error: &E);
}
impl<__Context__, E: ErrorImplKind> LogFailure<E> for __Context__ {
    fn log_failure(&self, _error: &E) {}
}
pub struct ConfigError {
    pub line: u32,
}
#[automatically_derived]
impl ::core::fmt::Debug for ConfigError {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(
            f,
            "ConfigError line",
            &&self.line,
        )
    }
}
pub struct App;
fn main() {
    App.log_failure(&ConfigError { line: 1 });
}
