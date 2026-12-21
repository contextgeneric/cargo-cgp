//! Two untyped `.raise_error()` calls chained in one `#[handle_error]` body.
//!
//! `parse_level` raises a `ParseFloatError` and then a `ParseIntError`, each through an untyped
//! `.raise_error()`, and nothing declares either source. rustc reports an `E0277` on
//! `__Context__: CanRaiseErrorWithContext<_>` at each call. The detector reads a call's source from
//! the `match` that overlaps it, so the outer call could take the inner call's source. The tool
//! rewords both as `[CGP-E081]`, and each help names its own call's source: `ParseFloatError` for
//! the inner call, and `E` for the outer one, whose receiver the tool does not read through the
//! inner raise.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_level(&self, raw: &str) -> Result<u8, Error> {
    let level = raw
        .parse::<f64>()
        .raise_error()?
        .to_string()
        .parse::<u8>()
        .raise_error()?;
    Ok(level)
}

fn main() {}
