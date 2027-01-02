//! Two `#[prefix]` attributes registering one component into one namespace.
//!
//! `[CGP-E014]` names the namespace and both redirect paths, with a caret on each path.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E014

use cgp::prelude::*;

cgp_namespace! {
    new AppNamespace
}

#[cgp_component(Greeter)]
#[prefix(@app in AppNamespace)]
#[prefix(@other in AppNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

fn main() {}
