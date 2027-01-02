//! A hand-written blanket trait over `BuildField`, called on a builder whose field is already set.
//!
//! `AddDefaultConfig` is the program's own trait, implemented for every builder with
//! `BuildField<Symbol!("config"), Value = Config>`. `#[builder]` did not generate it, so it carries
//! no builder-step marker. `build_config` sets `config` first. The call-site anchor types the
//! receiver as the builder with `config` set, through `build_config`'s trait. The block leads with
//! ``[CGP-E003] field `config` of `App` is already set ``, through `AddDefaultConfig` and its
//! `BuildField` bound. No help names a builder step.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E118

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
