//! A provider header whose derived component name is another struct of the program, checked on a
//! context with the check's own parameter.
//!
//! The header is `[CGP-E070]`. `App<T>` also lacks the field `name`, and the output does not say
//! so. The tool does not search for the causes of a check that holds a type parameter, so it takes
//! this one for a consequence of the header alone. The field shows once the header is fixed.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: GreetKey,
    provider: Greeter,
}]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreeterComponent;

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("{name}");
    }
}

pub struct App<T>(pub T);

delegate_components! {
    <T> App<T> {
        GreetKey: GreetByName,
    }
}

check_components! {
    <T> App<T> {
        GreetKey,
    }
}

fn main() {}
