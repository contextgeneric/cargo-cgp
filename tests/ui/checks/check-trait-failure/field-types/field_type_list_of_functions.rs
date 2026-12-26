//! Fields of another type than a provider requires, where the required types are lists that hold a
//! function type.
//!
//! The tool writes a type-level list back as the `Product![…]` of the program. It takes the `>` of
//! the arrow in `fn(u8) -> u8` for the bracket that closes the list's cell, so it leaves the list
//! alone, and the messages show the raw `Cons<…, Nil>`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use cgp::prelude::*;

#[cgp_component(Runner)]
pub trait CanRunSteps {
    fn run_steps(&self);
}

#[cgp_impl(new RunSteps)]
impl Runner {
    fn run_steps(&self, #[implicit] steps: &Product![fn(u8) -> u8]) {
        let _ = steps;
    }
}

#[cgp_component(Finisher)]
pub trait CanFinish {
    fn finish(&self);
}

#[cgp_impl(new FinishAll)]
impl Finisher {
    fn finish(&self, #[implicit] finish: &Product![fn(u8) -> Vec<u8>, String]) {
        let _ = finish;
    }
}

#[derive(HasField)]
pub struct App {
    pub steps: u32,
    pub finish: u32,
}

delegate_components! {
    App {
        RunnerComponent: RunSteps,
        FinisherComponent: FinishAll,
    }
}

check_components! {
    App {
        RunnerComponent,
        FinisherComponent,
    }
}

fn main() {}
