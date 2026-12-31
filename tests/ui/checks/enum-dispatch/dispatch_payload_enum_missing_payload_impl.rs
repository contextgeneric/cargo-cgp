//! A dispatched payload whose provider requires a `#[cgp_auto_dispatch]` trait of an enum, one of
//! whose payloads lacks it.
//!
//! `App` wires `EncodeArea` for the payload `Group` of `Shape`, and `EncodeArea` requires
//! `Group: HasArea`. The macro implements `HasArea` for `Group` by calling each variant's payload,
//! and `Square` lacks it. The tool goes through both dispatches, of `encode` and of `area`, and
//! names the payload `Square`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E105 CGP-E130

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

pub struct Square;

#[derive(CgpData)]
pub enum Group {
    Circle(Circle),
    Square(Square),
}

#[derive(CgpData)]
pub enum Shape {
    Group(Group),
}

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> f64;
}

#[cgp_impl(new EncodeArea)]
impl<T: HasArea> Encoder<T> {
    fn encode(&self, value: &T) -> f64 {
        value.area()
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Group: EncodeArea,
        @EncoderComponent.Shape: UseDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: Shape,
    }
}

fn main() {}
