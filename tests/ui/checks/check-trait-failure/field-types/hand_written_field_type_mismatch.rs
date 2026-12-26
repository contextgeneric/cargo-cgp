//! A context that implements `HasField` by hand, for fields that two providers read as another
//! type.
//!
//! `Square` gives `height` and `width` from its `side`, as an `i32`. `ReadHeight` reads the first
//! by value as an `f64`, and `ReadWidth` the second by reference. The struct declares neither
//! field. The tool names the getter `CopyField` for the first, and says that the second has the
//! type `_`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//@quality: usability
//@codes: CGP-E004 CGP-E005 CGP-E101 CGP-E102 CGP-E112 CGP-E116

use core::marker::PhantomData;

use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[cgp_component(HeightReader)]
pub trait CanReadHeight {
    fn read_height(&self) -> f64;
}

#[cgp_component(WidthReader)]
pub trait CanReadWidth {
    fn read_width(&self) -> f64;
}

#[cgp_impl(new ReadHeight)]
impl HeightReader {
    fn read_height(&self, #[implicit] height: f64) -> f64 {
        height
    }
}

#[cgp_impl(new ReadWidth)]
impl WidthReader {
    fn read_width(&self, #[implicit] width: &f64) -> f64 {
        *width
    }
}

pub struct Square {
    pub side: i32,
}

impl HasField<Symbol!("height")> for Square {
    type Value = i32;

    fn get_field(&self, _tag: PhantomData<Symbol!("height")>) -> &i32 {
        &self.side
    }
}

impl HasField<Symbol!("width")> for Square {
    type Value = i32;

    fn get_field(&self, _tag: PhantomData<Symbol!("width")>) -> &i32 {
        &self.side
    }
}

delegate_components! {
    Square {
        HeightReaderComponent: ReadHeight,
        WidthReaderComponent: ReadWidth,
    }
}

check_components! {
    Square {
        HeightReaderComponent,
        WidthReaderComponent,
    }
}

fn main() {}
