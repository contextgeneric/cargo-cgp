//! Checks on an enum whose `#[derive(CgpData)]` was rejected, and on another enum of its name
//! without the derive.
//!
//! `App` checks both, and the tool drops its failure on `shapes::Shape` alone, which the derive's
//! error explains. `Mall` draws over `tiles::Shape`, so its check lacks a trait on each enum. That
//! failure stays whole, since the derive's error explains one of its two causes.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E123

use cgp::core::field::traits::HasFields;
use cgp::prelude::*;

pub mod shapes {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Shape {
        Circle(f64),
        Rect { width: f64, height: f64 },
    }
}

pub mod tiles {
    pub enum Shape {
        Circle(f64),
    }
}

#[cgp_component(Drawer)]
pub trait CanDraw<Target> {
    fn draw(&self, target: &Target);
}

#[cgp_impl(new DrawFields)]
impl<Target: HasFields> Drawer<Target> {
    fn draw(&self, _target: &Target) {}
}

#[cgp_impl(new DrawOver<Frame>)]
impl<Frame: HasFields, Target: HasFields> Drawer<Target> {
    fn draw(&self, _target: &Target) {}
}

pub struct App;

pub struct Mall;

delegate_components! {
    App {
        DrawerComponent: DrawFields,
    }
}

delegate_components! {
    Mall {
        DrawerComponent: DrawOver<tiles::Shape>,
    }
}

check_components! {
    App {
        DrawerComponent: [
            shapes::Shape,
            tiles::Shape,
        ],
    }
}

check_components! {
    Mall {
        DrawerComponent: shapes::Shape,
    }
}

fn main() {}
