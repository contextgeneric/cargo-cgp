//! A hand-written blanket trait over `BuildField`, called on a builder whose field is already set.
//!
//! `AddDefaultConfig` is the program's own trait, implemented for every builder with
//! `BuildField<Symbol!("config"), Value = Config>`. `#[builder]` did not generate it, so it carries
//! no builder-step marker. `build_config` sets `config` first, so the call fails with rustc's
//! `E0599`. Its note names `UpdateField<Symbol!("config"), IsPresent>`'s `Mapper = IsNothing` as
//! unmet. The tool keeps rustc's output, only resugaring the tag.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use core::marker::PhantomData;

use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub struct Config {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
}

pub trait AddDefaultConfig {
    type Output;

    fn add_default_config(self) -> Self::Output;
}

impl<Builder> AddDefaultConfig for Builder
where
    Builder: BuildField<Symbol!("config"), Value = Config>,
{
    type Output = Builder::Output;

    fn add_default_config(self) -> Self::Output {
        self.build_field(
            PhantomData,
            Config {
                url: "db://default".to_owned(),
            },
        )
    }
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn main_config(&self) -> Config {
    Config {
        url: "db://main".to_owned(),
    }
}

fn main() {
    let _: App = App::builder()
        .build_config()
        .add_default_config()
        .finalize_build();
}
