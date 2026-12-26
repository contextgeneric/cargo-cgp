//! Two dispatched traits of one name, and a payload that implements one of them.
//!
//! `Square` implements `imperial::HasArea` and not `metric::HasArea`, which the call needs. The
//! message says that `Square` does not implement `HasArea`, although it implements one of the two.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

use cgp::prelude::*;

pub mod metric {
    use cgp::prelude::*;

    #[cgp_auto_dispatch]
    pub trait HasArea {
        fn area(&self) -> f64;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_auto_dispatch]
    pub trait HasArea {
        fn area(&self) -> u32;
    }
}

pub struct Circle;

pub struct Square;

impl metric::HasArea for Circle {
    fn area(&self) -> f64 {
        1.0
    }
}

impl imperial::HasArea for Circle {
    fn area(&self) -> u32 {
        1
    }
}

impl imperial::HasArea for Square {
    fn area(&self) -> u32 {
        1
    }
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

fn main() {
    use metric::HasArea;

    Shape::Square(Square).area();
}
