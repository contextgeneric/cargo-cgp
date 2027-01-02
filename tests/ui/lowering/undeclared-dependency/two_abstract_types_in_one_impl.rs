//! Two abstract types used in one provider, neither of them imported with `#[use_type]`.
//!
//! rustc reports an `E0220` for each type. The tool reports a second use of one type in an impl
//! once, as `self_error_used_twice` shows. These are two types, which need two imports, so each one
//! gets its own `[CGP-E035]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

#[cgp_type]
pub trait HasGreetingType {
    type Greeting;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {
        let _name: Option<Self::Name> = None;
        let _greeting: Option<Self::Greeting> = None;
    }
}

fn main() {}
