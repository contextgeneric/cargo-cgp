//! A generic function that calls a consumer method without its bound, beside a trait of one name.
//!
//! `run` needs `C: metric::CanMeasure`, and `imperial` declares another `CanMeasure`. The message
//! and its `help` name the bound to add without its module.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E129

pub mod metric {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    pub trait CanMeasure {
        fn measure(&self) -> f64;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    pub trait CanMeasure {
        fn gauge(&self) -> u32;
    }
}

pub use metric::{CanMeasure, Measurer};

pub fn run<C>(context: &C) -> f64 {
    context.measure()
}

fn main() {}
