//! Bounds of plain Rust that a context does not meet, where the context wires a component that
//! fails and that nothing uses.
//!
//! Wiring is lazy, so `App` may wire `GreeterComponent` without the field that its provider reads.
//! That is no error until something needs the component. Each function here needs a plain trait of
//! `App` instead, and rustc points at the definition of `App` for each. The component is not the
//! cause of any, so the tool leaves the errors alone.
//!
//! CGP error class: none; plain Rust the tool passes through.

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

pub trait Encode {}

pub trait IntoReply {}

pub struct Json<T>(pub T);

impl<T: Encode> IntoReply for Json<T> {}

pub fn method_with_a_bound(app: App) {
    let _ = vec![app].clone();
}

fn show<T: Display>(_value: &T) {}

pub fn argument_with_a_bound(app: App) {
    show(&app);
}

fn reply(_value: impl IntoReply) {}

pub fn argument_that_holds_the_context(app: App) {
    reply(Json(app));
}

pub fn returned_value(app: App) -> impl IntoReply {
    Json(app)
}

fn main() {}
