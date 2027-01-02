//! A `UseDyn<Symbol!("notifier")>` entry on a context that has no `notifier` field.
//!
//! `UseDyn` reads the dyn value from the field its tag names, so its provider impl requires
//! `App: HasField<Symbol!("notifier")>`. `App` declares only its `name`, so
//! `check_components!` on `NotifierComponent` fails on that bound.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Notifier)]
#[derive_dyn]
pub trait CanNotify {
    fn notify(&self, message: &str) -> String;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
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
