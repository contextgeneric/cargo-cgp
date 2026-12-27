//! A lookup that grows through a provider that also stands on the way to another mistake.
//!
//! `App` wires `CanShow` to the bundle `ShowParts`, which chooses the provider for each type. The
//! bundle is therefore a part of the lookup that grows from `Grow`, and it is asked again at every
//! step from the pair to `Loud`, whose provider reads a field that `App` lacks. The tool still
//! follows that way to its end, and reports the field. A note says that the lookup grows as well.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E110

use cgp::prelude::*;

pub struct Grow;

pub struct Loud;

pub struct ShowParts;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>, CanShow<Option<T>>)]
impl<T> Shower<T> {
    fn show(&self, _value: T) {}
}

#[cgp_impl(new ShowBoth)]
#[uses(CanShow<A>, CanShow<B>)]
impl<A, B> Shower<(A, B)> {
    fn show(&self, _value: (A, B)) {}
}

#[cgp_impl(new ShowPlain)]
impl Shower<u8> {
    fn show(&self, _value: u8) {}
}

#[cgp_impl(new ShowLoud)]
impl Shower<Loud> {
    fn show(&self, _value: Loud, #[implicit] volume: u8) {
        println!("at {volume}");
    }
}

delegate_components! {
    ShowParts {
        open ShowerComponent;

        @ShowerComponent.<A, B> (A, B): ShowBoth,
        @ShowerComponent.u8: ShowPlain,
        @ShowerComponent.Loud: ShowLoud,
        @ShowerComponent.Grow: ShowNested,
        @ShowerComponent.<T> Vec<T>: ShowNested,
        @ShowerComponent.<T> Option<T>: ShowNested,
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        ShowerComponent: ShowParts,
    }
}

check_components! {
    App {
        ShowerComponent: (Grow, (u8, (u8, (u8, Loud)))),
    }
}

fn main() {}
