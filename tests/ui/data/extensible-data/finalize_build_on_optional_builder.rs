//! `finalize_build` called on an optional builder.
//!
//! `set` fills both fields, and the builder still holds each as optional, which `finalize_build`
//! does not take. The block says that the fields are not set, and its `help` names `build_port`,
//! which cannot run on this builder.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E119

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
