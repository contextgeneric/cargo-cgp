//! `?` on foreign errors whose source a supertrait, an associated type, or a `where` clause
//! declares, and magic calls on the error of a type parameter's `FromStr`.
//!
//! The tool looks for the source among the bounds that the function states itself. It finds the one
//! in the `where` clause of `declared_by_where_clause`. It does not look through the supertrait of
//! `CanReportPort`, and it does not resolve `<u16 as FromStr>::Err`. The help for those two names
//! the type, which compiles too.
//!
//! The error of `raw.parse::<T>()` is no type that the tool reads, so the `?` and the
//! `.wrap_error()` on it keep rustc's error, and the help for `.raise_error()` writes `E`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080 CGP-E081

use core::num::ParseIntError;
use core::str::FromStr;

use cgp::prelude::*;

#[cgp_component(PortReporter)]
pub trait CanReportPort: CanRaiseErrorWithContext<ParseIntError> {
    fn report_port(&self);
}

#[cgp_fn]
#[handle_error]
#[uses(CanReportPort)]
pub fn declared_by_supertrait(&self, raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn declared_by_associated_type(&self, raw: &str) -> Result<u16, Error>
where
    Self: CanRaiseErrorWithContext<<u16 as FromStr>::Err>,
{
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn declared_by_where_clause(&self, raw: &str) -> Result<u16, Error>
where
    Self: CanRaiseErrorWithContext<ParseIntError>,
{
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn parse_any<T: FromStr>(&self, raw: &str) -> Result<T, Error> {
    Ok(raw.parse::<T>()?)
}

#[cgp_fn]
#[handle_error]
pub fn raise_any<T: FromStr>(&self, raw: &str) -> Result<T, Error> {
    raw.parse::<T>().raise_error()
}

#[cgp_fn]
#[handle_error]
pub fn wrap_any<T: FromStr>(&self, raw: &str) -> Result<T, Error> {
    raw.parse::<T>().wrap_error("any")
}

fn main() {}
