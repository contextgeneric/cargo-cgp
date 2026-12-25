//! An entry without the segment for `Style`, where another table keys the same shape under a
//! concrete `Style`.
//!
//! `App` and `Canvas<u8>` each wire `@DrawerComponent.Circle`, which lacks the segment. A generic
//! key `@DrawerComponent.<Style> Style.Circle` would overlap an entry
//! `@DrawerComponent.Bold.Circle` of the same table. `Other` wires that entry, which does not touch
//! `App`, so the `help` for `App` writes the generic key. `Canvas<u16>` wires it too, and the
//! `help` for `Canvas<u8>` names only the similar key. That one is too careful: the entries of
//! every table of the struct `Canvas` count, whatever its arguments.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E103 CGP-E113

use std::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Drawer)]
pub trait CanDraw<Style, Shape> {
    fn draw(&self, style: PhantomData<Style>, shape: Shape);
}

#[cgp_impl(new DrawAny)]
impl<Style, Shape> Drawer<Style, Shape> {
    fn draw(&self, _style: PhantomData<Style>, _shape: Shape) {}
}

pub struct Thin;
pub struct Bold;
pub struct Circle;

pub struct App;

delegate_components! {
    App {
        open DrawerComponent;

        @DrawerComponent.Circle: DrawAny,
    }
}

pub struct Other;

delegate_components! {
    Other {
        open DrawerComponent;

        @DrawerComponent.Bold.Circle: DrawAny,
    }
}

pub struct Canvas<T>(pub PhantomData<T>);

delegate_components! {
    Canvas<u8> {
        open DrawerComponent;

        @DrawerComponent.Circle: DrawAny,
    }
}

delegate_components! {
    Canvas<u16> {
        open DrawerComponent;

        @DrawerComponent.Bold.Circle: DrawAny,
    }
}

check_components! {
    App {
        DrawerComponent: (Thin, Circle),
    }
}

check_components! {
    Canvas<u8> {
        DrawerComponent: (Thin, Circle),
    }
}

fn main() {}
