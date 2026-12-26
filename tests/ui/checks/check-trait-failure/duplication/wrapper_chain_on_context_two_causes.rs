//! An impl on a context whose bounds lead back to the context through a plain trait.
//!
//! `OpensApp` needs `Opens<App>`, whose impl asks `Vec<App>` for `CanServe`, which asks `App` for
//! `CanGreet`. `App` lacks the field `name` and the trait `Plain`. With two causes, the headline
//! names `App` without the word "context", although the chain has it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub trait Plain {}

#[cgp_impl(new GreetHello)]
#[uses(Plain)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("hello {name}");
    }
}

#[derive(HasField)]
pub struct App {}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub trait CanServe {}

impl<T> CanServe for Vec<T> where T: CanGreet {}

pub trait Opens<T> {}

impl<C> Opens<C> for C where Vec<C>: CanServe {}

pub trait OpensApp: Opens<App> {}

impl OpensApp for App {}

fn main() {}
