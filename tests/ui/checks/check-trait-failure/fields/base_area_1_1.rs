//! A missing field read *directly* by a provider through the owned `#[implicit]` default getter:
//! the counterpart of [`base_area_1`](base_area_1.rs). The repository README quotes this program
//! and its output.
//!
//! Where `base_area_1` reads its fields through a `#[cgp_auto_getter]` getter trait
//! (`HasRectangleFields`), `RectangleArea` here takes the `width`/`height` values as bare owned
//! `#[implicit]` arguments, so the unmet `HasField<Symbol!("height")>` bound sits behind the
//! default `CopyField` and `UseContext` getter chain on the provider's `IsProviderFor` rather than
//! behind a getter trait. The resolved dependency chain thus runs
//! `CanCalculateArea → AreaCalculator/RectangleArea → CopyField → UseContext → HasField height`,
//! with no `#[cgp_auto_getter]` trait in between, which is the distinction this fixture pins
//! against `base_area_1`.
//!
//! `Rectangle` derives `HasField` but carries only `width`, so the one near-miss field makes rustc
//! report the unmet bound through its two-line "similar impl" shape, with the missing field name
//! written as a nested `Symbol<6, Chars<'h', …>>`. The driver resolves it to the plain
//! `[CGP-E001]` "missing field `height`" form; the `--verbose` elision guard from `base_area_1`
//! still applies to the untransformed baseline.
//!
//! CGP error class:
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md.

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    // missing height field to trigger error
    // pub height: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent:
            RectangleArea,
    }
}

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}

fn main() {}
