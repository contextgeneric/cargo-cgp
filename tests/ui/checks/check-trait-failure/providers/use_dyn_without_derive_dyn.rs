//! `UseDyn` wired for a component that lacks `#[derive_dyn]`.
//!
//! `#[derive_dyn]` implements the provider trait for `UseDyn`, and `CanGreet` lacks the attribute.
//! `GreeterComponent: UseDyn<Symbol!("greeter")>` therefore names a provider that does not
//! implement `Greeter`. `check_components!` fails. The tool reports that
//! `UseDyn<Symbol!("greeter")>` is not a provider of `Greeter`. Its help adds `#[derive_dyn]` to
//! `CanGreet`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E115

use std::sync::Arc;

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Greeter)]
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
