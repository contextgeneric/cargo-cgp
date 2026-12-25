//! `UseDyn` on a tuple field that holds the consumer trait's object.
//!
//! `UseDyn<Index<0>>` requires the field's value to dereference to a `DynGreeter<App>`, the trait
//! `#[derive_dyn]` generates, and the field holds a `dyn CanGreet`. The tool reports the bound. It
//! gives no help on what the field must hold, since the tag spells no name.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use std::sync::Arc;

use cgp::core::component::UseDyn;
use cgp::core::field::types::Index;
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[derive(HasField)]
pub struct App(pub Arc<dyn CanGreet>);

delegate_components! {
    App {
        GreeterComponent: UseDyn<Index<0>>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
