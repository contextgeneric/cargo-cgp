//! A builder step whose function needs an ordinary trait of its context.
//!
//! `local_url` uses the program's own trait `Local`, which `App` implements. The step runs the
//! function on the builder of `App`, and the builder does not implement the trait. The block names
//! the generated type `__PartialApp` with a marker for each field.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E117

use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;

pub trait Local<Scheme> {
    fn host(&self) -> String {
        "localhost".to_owned()
    }
}

pub struct Http;

#[derive(CgpData)]
pub struct App {
    pub port: u16,
    pub url: String,
}

impl Local<Http> for App {}

#[cgp_fn]
#[uses(Local<Http>)]
#[builder(url => build_url)]
pub fn local_url(&self, #[implicit] port: &u16) -> String {
    format!("http://{}:{port}", self.host())
}

fn main() {
    let _ = App::builder()
        .build_field(PhantomData::<Symbol!("port")>, 80)
        .build_url();
}
