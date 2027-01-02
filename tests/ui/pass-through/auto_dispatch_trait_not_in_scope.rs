//! A `#[cgp_auto_dispatch]` method called where its trait is not in scope.
//!
//! Concern: rustc reports a trait out of scope with the same "no method named" `E0599` that a
//! missing data derive gives, and the tool reads that shape through a `#[cgp_auto_dispatch]`
//! trait. Here the enum derives `CgpData` and its payload implements the trait, so the error is
//! only the missing import, which rustc's help names.
//!
//! Handled: the anchor seeds `Shape: HasArea` only when it fails, and it holds here, so the tool
//! must leave the error exactly as rustc prints it.
//!
//! CGP error class: none; plain Rust the tool passes through.

mod shapes {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Shape {
        Circle(Circle),
    }

    pub struct Circle;

    #[cgp_auto_dispatch]
    pub trait HasArea {
        fn area(&self) -> f64;
    }

    impl HasArea for Circle {
        fn area(&self) -> f64 {
            3.0
        }
    }
}

fn main() {
    let _ = shapes::Shape::Circle(shapes::Circle).area();
}
