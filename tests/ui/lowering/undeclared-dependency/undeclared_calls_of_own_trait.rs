//! Providers that call a method of the trait that they implement, on the context.
//!
//! `self.start()` asks the context for its provider of the component. With `#[uses(CanRun)]`, a
//! context that wires `RunAll` would lead back to `RunAll` itself, and its check fails for a cycle.
//! So the `[CGP-E030]` has no `help` where the call is for the types of the header: without a
//! parameter, with the same type, and by a path. The provider can call itself in place of the
//! context, as `<RunAll as Runner<Self>>::start(self)`.
//!
//! The help stays for a call with another type, which another provider can serve, and where the
//! tool cannot read the type of an argument.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_component(Runner)]
pub trait CanRun {
    fn start(&self);

    fn run(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<T: ?Sized> {
    fn show_line(&self, value: &T);

    fn show(&self, value: &T);
}

#[cgp_impl(new RunAll)]
impl Runner {
    fn start(&self) {}

    fn run(&self) {
        // MISTAKE: the context is asked for the component that this provider serves.
        self.start();
    }
}

#[cgp_impl(new RunByPath)]
impl Runner {
    fn start(&self) {}

    fn run(&self) {
        // MISTAKE: the same, by a path.
        Self::start(self);
    }
}

#[cgp_impl(new ShowByte)]
impl Shower<u8> {
    fn show_line(&self, _value: &u8) {}

    fn show(&self, value: &u8) {
        // MISTAKE: the same, for the type of the header.
        self.show_line(value);
    }
}

#[cgp_impl(new ShowList)]
impl<T> Shower<Vec<T>> {
    fn show_line(&self, _value: &Vec<T>) {}

    fn show(&self, value: &Vec<T>) {
        // MISTAKE: the same, for a type with a parameter.
        self.show_line(value);
    }
}

#[cgp_impl(new ShowText)]
impl Shower<String> {
    fn show_line(&self, value: &String) {
        // MISTAKE: `CanShow<str>` is a dependency on another provider.
        self.show(value.as_str());
    }

    fn show(&self, _value: &String) {}
}

#[cgp_impl(new ShowEach)]
impl<T> Shower<Option<T>> {
    fn show_line(&self, _value: &Option<T>) {}

    fn show(&self, value: &Option<T>) {
        // MISTAKE: `CanShow<T>` is a dependency on another provider.
        value.iter().for_each(|item| self.show_line(item));
    }
}

fn main() {}
