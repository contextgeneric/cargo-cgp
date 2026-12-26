//! `finalize_build` called on an optional builder.
//!
//! `set` fills both fields, and the builder still holds each as optional, which `finalize_build`
//! does not take. The block says that the fields are held as optional and have to be set. No `help`
//! names `build_port`, which cannot run on this builder. The program compiles with
//! `finalize_optional` in its place, which returns a `Result`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E133

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::field::impls::{SetOptional, ToOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {
    pub port: u16,
    pub name: String,
}

#[cgp_fn]
#[builder(port => build_port)]
pub fn default_port(&self) -> u16 {
    8080
}

fn main() {
    let _: App = App::builder()
        .to_optional()
        .set(PhantomData::<Symbol!("port")>, 80)
        .set(PhantomData::<Symbol!("name")>, "main".to_owned())
        .finalize_build();
}
