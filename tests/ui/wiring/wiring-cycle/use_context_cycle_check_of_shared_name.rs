//! A check of a component that is wired to `UseContext`, and whose name `cgp` has as well.
//!
//! The output must show a `[CGP-E020]` on the entry, with a `help` that names `UseContext`.
//! `cgp` has a `RunnerComponent` of its own, which this program does not use. The message must
//! be the one that a component with any other name gets, as in `use_context_cycle`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: hidden
//@codes: none

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&self);
}

pub struct App;

delegate_components! {
    App {
        RunnerComponent: UseContext,
    }
}

check_components! {
    App {
        RunnerComponent,
    }
}

fn main() {}
