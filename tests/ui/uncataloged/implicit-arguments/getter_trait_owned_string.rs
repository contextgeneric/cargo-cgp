//! A getter trait whose owned return is `String`.
//!
//! `#[cgp_auto_getter]` copies an owned return through `copy_value`, which requires the trait's
//! declared return type to be `Copy`. That failure at the declaration does not depend on the
//! context below, whose `name: String` field the getter reads, or the `check_components!` entry.
//! The tool reads it as `[CGP-E071]`: the getter `name` returns `String` by value, and `String`
//! is not `Copy`. Its help says to return a reference, as `fn name(&self) -> &str`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> String;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
