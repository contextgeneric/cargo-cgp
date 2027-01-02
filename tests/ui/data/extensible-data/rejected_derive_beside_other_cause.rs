//! Two checks on an enum whose `#[derive(CgpData)]` was rejected, one of which also lacks a field.
//!
//! The tool drops the failure of `Mall`, whose only cause is the enum's missing `HasFields`. `App`
//! also lacks the field `name`, so its failure stays whole. One of its helps asks for the derive
//! that already failed.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110 CGP-E123

use cgp::core::field::traits::HasFields;
use cgp::prelude::*;

#[cgp_component(Drawer)]
pub trait CanDraw<Target> {
    fn draw(&self, target: &Target);
}

pub struct Circle;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rect { width: f64, height: f64 },
}

#[cgp_impl(new DrawWithName)]
impl<Target: HasFields> Drawer<Target> {
    fn draw(&self, _target: &Target, #[implicit] name: &str) {
        let _ = name;
    }
}

#[cgp_impl(new DrawFields)]
impl<Target: HasFields> Drawer<Target> {
    fn draw(&self, _target: &Target) {}
}

#[derive(HasField)]
pub struct App {
    pub title: String,
}

#[derive(HasField)]
pub struct Mall {
    pub title: String,
}

delegate_components! {
    App {
        DrawerComponent: DrawWithName,
    }
}

delegate_components! {
    Mall {
        DrawerComponent: DrawFields,
    }
}

check_components! {
    App {
        DrawerComponent: Shape,
    }
}

check_components! {
    Mall {
        DrawerComponent: Shape,
    }
}

fn main() {}
