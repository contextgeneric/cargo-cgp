//! `MatchWithValueHandlers` applied to a struct.
//!
//! The headline names a bound of CGP's own on the struct's shape, and the chain ends at
//! `Scene: HasFieldHandlers<…>`. Nothing says that the matchers need an enum.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E101 CGP-E102 CGP-E117

use core::marker::PhantomData;

use cgp::extra::dispatch::MatchWithValueHandlers;
use cgp::extra::handler::{Computer, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Scene {
    pub width: f64,
}

pub struct ComputeArea;

#[cgp_provider]
impl<Context, Code> Computer<Context, Code, f64> for ComputeArea {
    type Output = f64;

    fn compute(_context: &Context, _code: PhantomData<Code>, value: f64) -> f64 {
        value
    }
}

pub struct App;

delegate_components! {
    App {
        ComputerComponent: MatchWithValueHandlers<ComputeArea>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), Scene),
    }
}

fn main() {}
