//! Calls on an optional builder that need a field unset or set.
//!
//! `to_optional` holds every field as optional. `build_field` and `build_from` need `port` unset,
//! and one block says so for both. `take_field` needs it set, which the other block says.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E133

use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{BuildField, HasBuilder, TakeField};
use cgp::extra::field::impls::ToOptional;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {
    pub name: String,
    pub port: u16,
}

#[derive(CgpData)]
pub struct Address {
    pub port: u16,
}

pub fn build_one() {
    let _ = App::builder()
        .to_optional()
        .build_field(PhantomData::<Symbol!("port")>, 80);
}

pub fn build_all() {
    let _ = App::builder()
        .to_optional()
        .build_from(Address { port: 80 });
}

pub fn take_one() {
    let _ = App::builder()
        .to_optional()
        .take_field(PhantomData::<Symbol!("port")>);
}

fn main() {}
