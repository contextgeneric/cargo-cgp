//! Builder steps whose functions read a field that the struct does not declare.
//!
//! `build_url` reads `prot`, a slip of `port`, and `build_name` reads `region`, which is like no
//! field of `App`. Each block leads with the missing field on `App`, and not on the generated type
//! of its builder. The first has a `help` with the similar field. Neither asks to add the field,
//! since the builder would still not hold it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E110

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {
    pub port: u16,
    pub url: String,
    pub name: String,
}

#[cgp_fn]
#[builder(url => build_url)]
pub fn local_url(&self, #[implicit] prot: &u16) -> String {
    format!("http://localhost:{prot}")
}

#[cgp_fn]
#[builder(name => build_name)]
pub fn regional_name(&self, #[implicit] region: &str) -> String {
    format!("app-{region}")
}

fn main() {
    let _ = App::builder().build_url();
    let _ = App::builder().build_name();
}
