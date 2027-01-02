//! An initializer step whose function needs wiring that the context lacks.
//!
//! `#[builder(config => init_config)]` on a function without a receiver makes an initializer, which
//! runs on `App` itself. `parse_config` imports `HasErrorType.Error` and uses
//! `CanRaiseError<String>`, and `App` wires no error type. `App::init_config(" 4")` fails with
//! rustc's `E0599`, whose note names `App: ErrorTypeProvider<App>` as required by
//! `App: InitConfig`. The tool keeps rustc's output, and nothing names
//! `ErrorTypeProviderComponent`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;

pub struct Config {
    pub size: u32,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanRaiseError<String>)]
#[builder(config => init_config)]
pub fn parse_config(text: &str) -> Result<Config, Error> {
    let size = text
        .trim()
        .parse()
        .map_err(|_| Self::raise_error(format!("bad size in {text:?}")))?;
    Ok(Config { size })
}

fn main() {
    let _ = App::init_config(" 4").map(|builder| -> App { builder.finalize_build() });
}
