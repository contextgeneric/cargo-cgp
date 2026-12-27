//! A component that requires `HasName` and `Fn(&u8) -> u8` of the context, neither of them
//! declared.
//!
//! The `[CGP-E036]` writes the second as `Fn<(&u8,)>`, the form that the compiler has for it. An
//! attribute cannot hold that form, so the tool gives no help, also none for `HasName` alone. The
//! fix is `#[uses(HasName, Fn(&u8) -> u8)]`. rustc's own error on the requirement stays beside the
//! report.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(Runner)]
#[extend(HasName, Fn(&u8) -> u8)]
pub trait CanRun {
    fn run(&self);
}

#[cgp_impl(new RunNothing)]
impl Runner {
    fn run(&self) {}
}

fn main() {}
