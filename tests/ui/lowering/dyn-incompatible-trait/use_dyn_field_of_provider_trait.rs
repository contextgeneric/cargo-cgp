//! A `UseDyn` field that holds the provider trait instead of the trait `#[derive_dyn]` generates.
//!
//! `App`'s `greeter` field holds `Arc<dyn Greeter<App>>`. `Greeter`'s method takes its context as
//! an argument rather than a receiver, so the trait is not dyn compatible. rustc reports `E0038`
//! twice, each with a suggestion to give `greet` a `&self` argument, which does not compile. The
//! tool keeps both errors before its own error for the `UseDyn` bound
//! `dyn Greeter<App>: DynGreeter<App>`. That error's help says that the field must hold
//! `dyn DynGreeter<App>`, the trait `#[derive_dyn]` generates for `CanGreet`.
//!
//! CGP error class: dyn-incompatible generated trait (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/dyn-incompatible-trait.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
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
    pub greeter: Arc<dyn Greeter<App>>,
}

delegate_components! { App { GreeterComponent: UseDyn<Symbol!("greeter")>, } }
check_components! { App { GreeterComponent, } }
fn main() {}
