//! A method of a component whose own bound fails for an argument, a context beside the receiver.
//!
//! `Host` is wired in full, and `visit` and `visit_any` ask their guest for `CanGreet`. `Guest`
//! lacks the field that its provider of `Greeter` reads, and `Stranger` has no provider at all. So
//! each block is about the guest, and names what it lacks for `CanGreet`. The component of the
//! called method is no cause, since the guest never needs it.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110 CGP-E113

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("Hello, {name}!");
    }
}

#[cgp_component(Visitor)]
pub trait CanVisit {
    fn visit<Other: CanGreet>(&self, guest: &Other);

    fn visit_any(&self, guest: &impl CanGreet);
}

#[cgp_impl(new GreetGuest)]
impl Visitor {
    fn visit<Other: CanGreet>(&self, guest: &Other) {
        guest.greet();
    }

    fn visit_any(&self, guest: &impl CanGreet) {
        guest.greet();
    }
}

pub struct Host;

delegate_components! {
    Host {
        VisitorComponent: GreetGuest,
    }
}

#[derive(HasField)]
pub struct Guest {
    pub age: u8,
}

delegate_components! {
    Guest {
        GreeterComponent: GreetByName,
    }
}

pub struct Stranger;

pub fn run(host: &Host, guest: &Guest, stranger: &Stranger) {
    host.visit(guest);
    host.visit_any(stranger);
}

fn main() {}
