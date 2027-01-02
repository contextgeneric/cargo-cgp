//! `UseDynDispatch` wired for an `Arc`, where a method takes the dispatched value by `&mut`.
//!
//! `update` takes `&mut Value`, so `UseDynDispatch` needs a pointer with `DerefMut`, such as a
//! `Box`. An `Arc` gives shared access alone. The entry compiles, and `check_components!` fails on
//! the bound `Arc<dyn DynDispatchUpdater<App>>: DerefMut`, which the tool and rustc both name.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E103 CGP-E117

use std::sync::Arc;

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Updater)]
#[derive_dyn_dispatch]
pub trait CanUpdate<Value> {
    fn update(&self, #[dispatch] value: &mut Value);
}

pub struct App;

delegate_components! {
    App {
        open UpdaterComponent;

        @UpdaterComponent.Arc<dyn DynDispatchUpdater<App>>: UseDynDispatch,
    }
}

check_components! { App { UpdaterComponent: Arc<dyn DynDispatchUpdater<App>> } }

fn main() {}
