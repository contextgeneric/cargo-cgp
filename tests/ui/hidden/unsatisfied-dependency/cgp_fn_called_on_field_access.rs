//! The method of a `#[cgp_fn]` called on a field access, where the context wires a second component
//! that fails.
//!
//! `salute` needs `CanGreet`, whose provider reads the field `name`, which `App` lacks. The
//! provider of `CanStop` reads the missing field `reason`, and the program does not need it. The
//! call-site anchor does not type a field access. The use-site anchors read the notes of the error,
//! and `Salute` is no component. It is the trait that has the called method, so the block names it
//! and the field `name` alone.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E110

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

#[cgp_component(Stopper)]
pub trait CanStop {
    fn stop(&self) -> String;
}

#[cgp_impl(new StopForReason)]
impl Stopper {
    fn stop(&self, #[implicit] reason: &str) -> String {
        reason.to_owned()
    }
}

#[cgp_fn]
#[uses(CanGreet)]
pub fn salute(&self) -> String {
    self.greet()
}

#[derive(HasField)]
pub struct App {
    pub port: u16,
}

delegate_components! {
    App {
        GreeterComponent: GreetName,
        StopperComponent: StopForReason,
    }
}

pub struct Holder {
    pub app: App,
}

pub fn run(holder: &Holder) -> String {
    holder.app.salute()
}

fn main() {}
