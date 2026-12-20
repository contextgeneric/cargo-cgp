//! A `UseDyn` entry whose field holds a `u32`, which does not dereference to anything.
//!
//! `UseDyn<Symbol!("greeter")>` requires the field's value to dereference to a `DynGreeter<App>`.
//! `App`'s `greeter` field holds a `u32`, so `check_components!` on `GreeterComponent` fails on
//! the `UseDyn` impl's bound `u32: Deref`. The tool keeps rustc's headline, which states that
//! bound. It gives no help, since the bound's trait is not the dyn trait the field must hold.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E117

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[derive(HasField)]
pub struct App {
    pub greeter: u32,
}

delegate_components! { App { GreeterComponent: UseDyn<Symbol!("greeter")>, } }
check_components! { App { GreeterComponent, } }
fn main() {}
