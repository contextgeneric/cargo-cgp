//! A chain of builder steps that applies `?` to a fallible step and finalizes before every field is
//! built.
//!
//! `build_config` runs `parse_config`, which returns a `Result`, so the chain writes
//! `App::builder().build_config(text)?`. The chain never builds `database`, so the partial record
//! lacks a `finalize_build` method. The data-call anchor types the receiver of `finalize_build`
//! through the `?`, as the `Ok` type of `build_config`'s output, the builder with `config` set. The
//! block leads with ``[CGP-E050] field `database` of `App` is not set ``.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E119

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

pub struct Config {
    pub size: u32,
}

pub struct Database;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
    }
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanRaiseError<String>)]
#[builder(config => build_config)]
pub fn parse_config(&self, text: &str) -> Result<Config, Error> {
    let size = text
        .trim()
        .parse()
        .map_err(|_| Self::raise_error(format!("bad size in {text:?}")))?;
    Ok(Config { size })
}

fn load(text: &str) -> Result<App, String> {
    let app = App::builder().build_config(text)?.finalize_build();
    Ok(app)
}

fn main() {
    let _ = load("3");
}
