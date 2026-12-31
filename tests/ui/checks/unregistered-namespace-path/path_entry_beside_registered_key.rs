//! An entry at a registered path, on a context that joins no namespace and wires another
//! registered component by its key.
//!
//! `ErrorRaiserComponent` registers the path `@cgp.core.error.raiser` in `DefaultNamespace`, which
//! `App` does not join, so no lookup reaches its entry there. Joining the namespace is no fix here:
//! `ErrorTypeProviderComponent` registers a path too, so the join would conflict with the entry
//! that wires it by its key. The help therefore names the missing entry alone.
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
        ErrorTypeProviderComponent: UseType<String>,
        @cgp.core.error.raiser: RaiseFrom,
    }
}

check_components! {
    App {
        ErrorRaiserComponent: String,
    }
}

fn main() {}
