#![feature(prelude_import)]
//! `?` on a foreign error inside a `#[cgp_module]` function under `#[handle_error]`.
//!
//! The module's `parse_port` declares `ParseIntError` in the module's `#[handle_error]`, but
//! applies `?` to the `Result<u16, ParseIntError>` directly. The module lowers its functions into
//! one blanket impl, as `#[cgp_fn]` does for one function. rustc reports `E0277`, "`?` couldn't
//! convert the error", naming the generated `__Context__`, and the tool passes it through.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod ports {
    use core::num::ParseIntError;
    ///The trait for the `ports` module.
    pub trait Ports: HasErrorType {
        ///The `parse_port` operation.
        fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
    }
    impl<__Context__> Ports for __Context__
    where
        Self: CanRaiseErrorWithContext<ParseIntError>,
        Self: HasErrorType,
    {
        fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
            let port = raw.parse::<u16>()?;
            Ok(port)
        }
    }
}
pub use ports::*;
fn main() {}
