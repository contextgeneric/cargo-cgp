//! A builder step on a tuple struct that reads a field by its position before it is set.
//!
//! `build_name` reads the field `0` of `Server` through a getter wired to `Index<0>`, and the
//! builder does not hold it. The block leads with ``[CGP-E051] field `0` of `Server` is not set ``.
//! No `help` names `build_port`, since the tool looks for a step by a field's name alone.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E051 CGP-E101 CGP-E102 CGP-E104 CGP-E119

use cgp::core::field::impls::UseField;
use cgp::core::field::traits::HasBuilder;
use cgp::core::field::types::Index;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Server(pub u16, pub String);

#[cgp_getter]
pub trait HasPort {
    fn port(&self) -> &u16;
}

delegate_components! {
    Server {
        PortGetterComponent: UseField<Index<0>>,
    }
}

#[cgp_fn]
#[builder(0 => build_port)]
pub fn default_port(&self) -> u16 {
    8080
}

#[cgp_fn]
#[uses(HasPort)]
#[builder(1 => build_name)]
pub fn name_by_port(&self) -> String {
    format!("server-{}", self.port())
}

fn main() {
    let _ = Server::builder().build_name();
}
