//! A bare owned `#[implicit]` `Option<String>` argument read through `CopyField`.
//!
//! A bare owned implicit argument reads through `CopyField`, which requires the field's type to be
//! `Copy`. `Option<String>` is `Copy` only when `String` is, so the provider check fails on
//! `String: Copy`. The tool names that bound without saying to read the field as `Option<&str>` or
//! to clone it with `#[implicit(CloneField)]`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E104 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetNick)]
impl Greeter {
    fn greet(&self, #[implicit] nick: Option<String>) -> String {
        nick.unwrap_or_default()
    }
}

#[derive(HasField)]
pub struct App {
    pub nick: Option<String>,
}
delegate_components! { App { GreeterComponent: GreetNick, } }
check_components! { App { GreeterComponent, } }
fn main() {}
