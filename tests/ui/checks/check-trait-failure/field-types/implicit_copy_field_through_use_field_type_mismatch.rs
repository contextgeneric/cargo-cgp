//! A `CopyField` over `UseField` whose field's type is not the argument's.
//!
//! `#[implicit(CopyField<UseField<Symbol!("height_cm")>>)] height: f64` copies the `height_cm`
//! field, an `i32`. `CopyField`'s `ValueGetter::Value` therefore resolves to `i32` where `f64` is
//! required, an `E0271`. The argument's name is not the field's, so the tool names the mismatch on
//! the `Value` of `ValueGetter` on `CopyField<UseField<…>>`, under `[CGP-E005]`. `App` also has a
//! `height` field, which the getter does not read. The tool leaves it out, although the argument's
//! name gives it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::core::field::impls::{CopyField, UseField};
use cgp::prelude::*;

#[cgp_component(HeightReader)]
pub trait CanReadHeight {
    fn height(&self) -> f64;
}

#[cgp_impl(new ReadHeightCm)]
impl HeightReader {
    fn height(&self, #[implicit(CopyField<UseField<Symbol!("height_cm")>>)] height: f64) -> f64 {
        height
    }
}

#[derive(HasField)]
pub struct App {
    pub height_cm: i32,
    pub height: u8,
}

delegate_components! {
    App {
        HeightReaderComponent: ReadHeightCm,
    }
}

check_components! {
    App {
        HeightReaderComponent,
    }
}

fn main() {}
