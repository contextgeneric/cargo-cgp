//! A key that is a generic type, `<T> Wrap<T>`, beside the specific key `Wrap<u64>`.
//!
//! The two entries overlap at `Wrap<u64>`, in a context's wiring and in a namespace, with the
//! generic entry written first or second. A key with an open parameter has no wording outside a
//! path, so the tool keeps rustc's `E0119` on the lookup trait, and drops only its `IsProviderFor`
//! half.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

pub struct Wrap<T>(pub T);

pub struct First;

pub struct Second;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct App;

delegate_components! {
    App {
        <T> Wrap<T>: First,
        Wrap<u64>: Second,
    }
}

pub struct Shop;

delegate_components! {
    Shop {
        Wrap<u64>: Second,
        <T> Wrap<T>: First,
    }
}

cgp_namespace! {
    new GenericFirst {
        GreeterComponent: First,
        <T> Wrap<T>: First,
        Wrap<u64>: Second,
    }
}

cgp_namespace! {
    new GenericLast {
        GreeterComponent: First,
        Wrap<u64>: Second,
        <T> Wrap<T>: First,
    }
}

fn main() {}
