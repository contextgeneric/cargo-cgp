//! Magic methods of a `#[handle_error]` body called inside a closure in that body.
//!
//! `parse_all` calls an untyped `.raise_error()` inside a closure, and nothing declares the source
//! type. rustc reports `E0277` on `__Context__: CanRaiseErrorWithContext<_>`. The tool rewords it
//! as `[CGP-E081]`, which names `parse_all`, the function whose attribute lists the sources. The
//! closure's parameter `raw` has no written type, so the tool does not read the receiver. The help
//! therefore writes the source as `E`. `wrap_all` calls `.wrap_error()` on a foreign error inside
//! such a closure. The tool keeps rustc's `E0308` there, since it does not read that receiver's
//! type either.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_all(&self, raws: &[&str]) -> Result<Vec<u16>, Error> {
    raws.iter()
        .map(|raw| -> Result<u16, Error> { raw.parse::<u16>().raise_error() })
        .collect()
}

#[cgp_fn]
#[handle_error(core::num::ParseIntError)]
pub fn wrap_all(&self, raws: &[&str]) -> Result<Vec<u16>, Error> {
    raws.iter()
        .map(|raw| -> Result<u16, Error> { raw.parse::<u16>().wrap_error("port") })
        .collect()
}

fn main() {}
