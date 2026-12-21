//! A `UseDyn` entry whose field holds the dyn value of another component.
//!
//! `UseDyn<Symbol!("notifier")>` requires the field to dereference to a `DynNotifier<App>`, but
//! `App`'s `notifier` field holds a `Box<dyn DynGreeter<App>>`, the dyn-compatible trait of
//! `CanGreet`. `check_components!` on `NotifierComponent` fails on the `UseDyn` impl's bound
//! `dyn DynGreeter<App>: DynNotifier<App>`. The help says that the field must hold
//! `dyn DynNotifier<App>`, the trait `#[derive_dyn]` generates for `CanNotify`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Notifier)]
#[derive_dyn]
pub trait CanNotify {
    fn notify(&self, message: &str) -> String;
}

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self, name: &str) -> String;
}

#[derive(HasField)]
pub struct App {
    pub notifier: Box<dyn DynGreeter<App>>,
}

delegate_components! {
    App {
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}

check_components! {
    App {
        NotifierComponent,
    }
}

fn main() {}
