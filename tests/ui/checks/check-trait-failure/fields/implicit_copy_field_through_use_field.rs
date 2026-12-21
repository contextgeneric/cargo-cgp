//! A `CopyField` over `UseField`, reading a field that the argument does not name.
//!
//! `#[implicit(CopyField<UseField<Symbol!("full_name")>>)] name: String` copies the `full_name`
//! field, a `String`, so the provider check fails on `String: Copy`. The tool names that bound
//! through the getter's `ValueGetter`, whose type in the tree names the `full_name` field.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E104 CGP-E117

use cgp::core::field::impls::{CopyField, UseField};
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetFullName)]
impl Greeter {
    fn greet(&self, #[implicit(CopyField<UseField<Symbol!("full_name")>>)] name: String) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub full_name: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetFullName,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
