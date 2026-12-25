//! A hand-written entry whose only use of a parameter is a bound on the entry itself.
//!
//! `U` is the `Delegate` of the very impl that declares it, so the bound binds nothing, and rustc
//! reports `U`. The tool counts each associated-type bound as binding, this one included, so
//! `[CGP-E019]` finds no unbound parameter and rustc's `E0207` stays.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct Kiosk<T>(pub T);

// MISTAKE: the bound asks the entry for its own provider.
impl<T, U> DelegateComponent<GreeterComponent> for Kiosk<T>
where
    Kiosk<T>: DelegateComponent<GreeterComponent, Delegate = U>,
{
    type Delegate = U;
}

fn main() {}
