//! Definitions inside the body of a provider's method. The provider and the one inside it lack the
//! `HasAge` of their component, and a `#[cgp_fn]` inside needs `HasAge` for a type that it writes.
//!
//! Each provider gets a `[CGP-E036]` of its own, which explains the errors in its own body alone.
//! The function's `E0277` stays as rustc wrote it, on the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

pub struct Aged<T: HasAge>(pub T);

#[cgp_component(Greeter)]
#[extend(HasAge)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetOuter)]
impl Greeter {
    fn greet(&self) {
        #[cgp_impl(new GreetInner)]
        impl Greeter {
            fn greet(&self) {
                let _in_inner: Option<Aged<Self>> = None;
            }
        }

        #[cgp_fn]
        fn helper(&self) -> bool {
            let in_function: Option<Aged<Self>> = None;
            in_function.is_none()
        }

        let _in_outer: Option<Aged<Self>> = None;
    }
}

fn main() {}
