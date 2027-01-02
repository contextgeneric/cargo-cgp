//! A hand-written entry whose only use of a parameter is a bound on the entry itself.
//!
//! `U` is the `Delegate` of the very impl that declares it, so the bound binds nothing. The tool
//! leaves such a bound out, as the compiler does, and the `[CGP-E019]` names `U`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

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
