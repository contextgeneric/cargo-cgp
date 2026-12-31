//! An entry without the segment for `Style`, beside an entry that covers every shape in one style.
//!
//! `@DrawerComponent.Circle` lacks the segment, so it keys the style and not the shape. Writing it
//! as the generic key `@DrawerComponent.<Style> Style.Circle` would overlap
//! `@DrawerComponent.Bold`, which covers a bold circle too. The help therefore names the short key
//! as a similar one, and no key to write in its place.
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

        @DrawerComponent.Bold: DrawAny,
        @DrawerComponent.Circle: DrawAny,
    }
}

check_components! {
    App {
        DrawerComponent: (Thin, Circle),
    }
}

fn main() {}
