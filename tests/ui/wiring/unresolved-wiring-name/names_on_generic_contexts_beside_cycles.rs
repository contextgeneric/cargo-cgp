//! Names that do not resolve on contexts with parameters, beside contexts of the same type or of a
//! similar name that are wired to a cycle.
//!
//! `List<Vec<T>>` has an undeclared provider, and `List<u32>` and `ListStore<Vec<u8>>` lead back to
//! themselves. `Shop<T>` has a misspelled key, and `Shop<u32>` wires the component itself.
//! `Robot<Vec<T>>` has the same misspelled key, and `Robot<Vec<u32>>` joins a namespace. Each cycle
//! has a cause of its own, so each has to stay reported, as `[CGP-E020]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E020 CGP-E042 CGP-E043

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetAgain)]
#[uses(CanGreet)]
impl Greeter {
    fn greet(&self) {
        self.greet();
    }
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct List<T>(pub T);

delegate_components! {
    <T> List<Vec<T>> {
        GreeterComponent: GreetHi,
    }
}

delegate_components! {
    List<u32> {
        GreeterComponent: GreetAgain,
    }
}

pub fn greet_list(list: List<u32>) {
    list.greet();
}

pub struct ListStore<T>(pub T);

delegate_components! {
    <T> ListStore<T> {
        GreeterComponent: GreetAgain,
    }
}

pub fn greet_store(store: ListStore<Vec<u8>>) {
    store.greet();
}

pub struct Shop<T>(pub T);

delegate_components! {
    <T> Shop<T> {
        GreeterComponet: GreetHello,
    }
}

delegate_components! {
    Shop<u32> {
        GreeterComponent: GreetAgain,
    }
}

pub fn greet_shop(shop: Shop<u32>) {
    shop.greet();
}

cgp_namespace! {
    new GreetingNamespace {
        GreeterComponent: GreetAgain,
    }
}

pub struct Robot<T>(pub T);

delegate_components! {
    <T> Robot<Vec<T>> {
        GreeterComponet: GreetHello,
    }
}

delegate_components! {
    Robot<Vec<u32>> {
        namespace GreetingNamespace;
    }
}

pub fn greet_robot(robot: Robot<Vec<u32>>) {
    robot.greet();
}

fn main() {}
