//! A bare owned `#[implicit]` `String` argument read through `CopyField`.
//!
//! A bare owned implicit argument reads through `CopyField`, whose `ValueGetter` impl requires the
//! context's concrete field type to be `Copy`. `App` has the `name: String` field that the argument
//! names. The provider check therefore fails at `CopyField`'s impl. The tool leads with
//! `[CGP-E131]`: the field `name` of `App` is read by value, and `String` is not `Copy`. Its help
//! says to borrow the field as `name: &str`, or to clone it with `#[implicit(CloneField)]` and the
//! import.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E131

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetOwned)]
impl Greeter {
    fn greet(&self, #[implicit] name: String) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetOwned,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
