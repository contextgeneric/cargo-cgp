//! Two `#[cgp_auto_dispatch]` traits in one module that share the method names `area` and
//! `perimeter`, one attribute written by its path.
//!
//! The macro names each method's hidden walk after its trait and the method. The two traits' walks
//! therefore differ, and the module compiles. An enum dispatches both traits, each call written
//! with its trait, since a method call alone would be ambiguous. The program compiles clean, so the
//! snapshot of cargo-cgp's output is empty.

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

#[cgp::prelude::cgp_auto_dispatch]
pub trait HasScaledArea {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

pub struct Square {
    pub side: f64,
}

impl HasArea for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }

    fn perimeter(&self) -> f64 {
        4.0 * self.side
    }
}

impl HasScaledArea for Square {
    fn area(&self) -> f64 {
        4.0 * self.side * self.side
    }

    fn perimeter(&self) -> f64 {
        8.0 * self.side
    }
}

#[derive(CgpVariant)]
pub enum Shape {
    Square(Square),
}

fn main() {
    let shape = Shape::Square(Square { side: 2.0 });
    assert_eq!(HasArea::area(&shape), 4.0);
    assert_eq!(HasScaledArea::area(&shape), 16.0);
    assert_eq!(HasArea::perimeter(&shape), 8.0);
    assert_eq!(HasScaledArea::perimeter(&shape), 16.0);
}
