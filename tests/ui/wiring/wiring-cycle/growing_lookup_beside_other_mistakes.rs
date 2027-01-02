//! A lookup that grows in two branches, before two mistakes that have nothing to do with it.
//!
//! A pair is shown by showing both of its types. `Grow` leads to a lookup that grows. After it,
//! `u8` has no entry in the wiring of `App`, and the provider of `Loud` reads a field that `App`
//! lacks. The tool reports both, though the lookup that grows comes first and doubles at every
//! step. A note says that the lookup grows as well.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E110 CGP-E113

use cgp::prelude::*;

pub struct Grow;

pub struct Loud;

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

#[cgp_impl(new ShowLoud)]
impl Shower<Loud> {
    fn show(&self, _value: Loud, #[implicit] volume: u8) {
        println!("at {volume}");
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.<A, B> (A, B): ShowBoth,
        @ShowerComponent.Loud: ShowLoud,
        @ShowerComponent.Grow: ShowNested,
        @ShowerComponent.<T> Vec<T>: ShowNested,
        @ShowerComponent.<T> Option<T>: ShowNested,
    }
}

check_components! {
    App {
        ShowerComponent: (Grow, (u8, Loud)),
    }
}

fn main() {}
