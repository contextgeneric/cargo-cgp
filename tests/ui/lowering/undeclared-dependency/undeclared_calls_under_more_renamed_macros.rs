//! Undeclared calls in a `#[cgp_module]` and in a provider that names its context, under renamed
//! macros.
//!
//! The tool knows each macro by the name in its call, so rustc's `E0599`s stay, as in
//! [`undeclared_items_under_renamed_macros`](undeclared_items_under_renamed_macros.rs).
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::{cgp_impl as provider_impl, cgp_module as context_module, *};

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_component(Counter)]
pub trait CanCount {
    fn count(&self) -> u32;
}

#[context_module]
pub mod waves {
    use super::CanGreet;

    pub fn wave(&self) -> u32 {
        self.greet() * 2
    }
}

#[provider_impl(new CountGreets)]
impl<Context> Counter for Context {
    fn count(&self) -> u32 {
        self.greet()
    }
}

fn main() {}
