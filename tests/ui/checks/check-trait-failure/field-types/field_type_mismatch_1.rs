//! A field whose name matches but whose type does not, read *directly* by a provider:
//! the shorter-chain counterpart of [`field_type_mismatch`](field_type_mismatch.rs). `RectangleArea`
//! takes `height` as a bare owned `#[implicit]` argument of type `f64`, so the argument reads
//! through `CopyField` and requires `CopyField: ValueGetter<Self, Symbol!("height"), Value = f64>`.
//! `Rectangle` derives `HasField` with `height: i32`, so the field exists but `CopyField`'s
//! `ValueGetter::Value` resolves to `i32` where `f64` is required, an `E0271` type mismatch.
//!
//! With no getter trait in between, the failing projection sits directly on the provider's
//! `IsProviderFor`, so the resolved chain is
//! `CanCalculateArea → AreaCalculator/RectangleArea → CopyField/ValueGetter height`. The tool
//! reports the mismatch as `[CGP-E005]` for the `ValueGetter` associated type, keeping the
//! `E0271` Rust code, until `cargo-cgp` reshapes the `ValueGetter` chain.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator
{
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: i32,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}

fn main() {}
