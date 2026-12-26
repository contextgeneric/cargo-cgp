//! An undeclared provider on contexts with parameters of several kinds, called with several
//! arguments.
//!
//! The parameters are a type, a lifetime with two types, one of them written twice, and a constant.
//! Each entry leaves its context unable to use the component, whatever the arguments are, so each
//! call overflows (`E0275`). Each overflow only follows from the `[CGP-E043]` on the entry. The
//! tool drops it only where the context reads as the entry writes it, so these stay.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E043

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct App<T>(pub T);

delegate_components! {
    <T> App<T> {
        GreeterComponent: GreetHi,
    }
}

pub fn greet_nested() {
    App(vec![(1_u8, "a")]).greet();
}

pub fn greet_closure(function: Box<dyn Fn(u8) -> Option<u8>>) {
    App(function).greet();
}

pub fn greet_symbol() {
    App(PhantomData::<Symbol!("a>, b")>).greet();
}

pub fn greet_in_generic<U>(app: App<U>) {
    app.greet();
}

pub struct View<'a, T, U>(pub &'a T, pub U);

delegate_components! {
    <'a, T, U> View<'a, Vec<T>, (U, T)> {
        GreeterComponent: GreetHi,
    }
}

pub fn greet_view(view: View<'_, Vec<u8>, (u16, u8)>) {
    view.greet();
}

pub struct Grid<const SIZE: usize>;

delegate_components! {
    <const SIZE: usize> Grid<SIZE> {
        GreeterComponent: GreetHi,
    }
}

pub fn greet_grid(grid: Grid<3>) {
    grid.greet();
}

fn main() {}
