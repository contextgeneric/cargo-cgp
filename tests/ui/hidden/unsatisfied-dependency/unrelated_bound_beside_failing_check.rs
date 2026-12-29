//! A check that fails for a missing field, beside two bounds of plain Rust that the context does
//! not meet.
//!
//! `App` wires `GreeterComponent` and lacks the field that its provider reads, which the check
//! reports. The calls in `ordinary_bounds` have nothing to do with that component: `App` implements
//! neither `Display` nor `Clone`. rustc points at the definition of `App` for each, and that alone
//! makes no component a cause. So three errors have to show, and the two on the plain traits stay
//! as rustc writes them.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use core::fmt::Display;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[derive(HasField)]
pub struct App {
    pub port: u16,
}

delegate_components! {
    App {
        GreeterComponent: GreetName,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn show<T: Display>(_value: &T) {}

pub fn ordinary_bounds(app: App) {
    show(&app);
    let _ = vec![app].clone();
}

fn main() {}
