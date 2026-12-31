//! An entry at a registered path, on a context that joins no namespace and opens another
//! registered component.
//!
//! `ErrorTypeProviderComponent` registers a path in `DefaultNamespace`, which `App` does not join,
//! so no lookup reaches its entry there. Joining the namespace is no fix here:
//! `ErrorRaiserComponent` registers a path too, so the join would conflict with the `open`
//! statement, which wires the component by its key. The help therefore names the missing entry
//! alone.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        open ErrorRaiserComponent;

        @ErrorRaiserComponent.String: RaiseFrom,
        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
    }
}

check_components! {
    App {
        ErrorTypeProviderComponent,
    }
}

fn main() {}
