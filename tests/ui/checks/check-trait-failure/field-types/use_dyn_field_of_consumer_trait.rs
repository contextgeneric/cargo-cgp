//! A `UseDyn` field that holds the consumer trait instead of the trait `#[derive_dyn]` generates.
//!
//! `UseDyn<Symbol!("greeter")>` requires the field to dereference to a `DynGreeter<App>`. `App`'s
//! `greeter` field holds `Arc<dyn CanGreet>` instead. `check_components!` on `GreeterComponent`
//! fails on the `UseDyn` impl's bound `dyn CanGreet: DynGreeter<App>`. The tool names the bound.
//! Its help says that the field must hold `dyn DynGreeter<App>`, the trait `#[derive_dyn]`
//! generates for `CanGreet`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use std::sync::Arc;

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[derive(HasField)]
pub struct App {
    pub greeter: Arc<dyn CanGreet>,
}

delegate_components! { App { GreeterComponent: UseDyn<Symbol!("greeter")>, } }
check_components! { App { GreeterComponent, } }
fn main() {}
