//! `#[cgp_impl]` bodies that call `get_count` on the context through different expressions.
//!
//! The tool reports `[CGP-E030]` only where it can read off the source that the receiver is the
//! context, as for a parenthesized `self`. It leaves rustc's `E0599`, which names the generated
//! `__Context__`, for a `let` annotated `&_`, a clone, a reborrow, and a closure's parameter,
//! although each one is the context.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u64;
}

#[cgp_impl(new GreetInferred)]
impl Greeter {
    fn greet(&self) -> u64 {
        let context: &_ = self;
        context.get_count()
    }
}

#[cgp_impl(new GreetCloned)]
#[uses(Clone)]
impl Greeter {
    fn greet(&self) -> u64 {
        self.clone().get_count()
    }
}

#[cgp_impl(new GreetParens)]
impl Greeter {
    fn greet(&self) -> u64 {
        (self).get_count()
    }
}

#[cgp_impl(new GreetReborrowed)]
impl Greeter {
    fn greet(&self) -> u64 {
        (&*self).get_count()
    }
}

#[cgp_impl(new GreetClosure)]
impl Greeter {
    fn greet(&self) -> u64 {
        let count = |context: &Self| context.get_count();
        count(self)
    }
}

fn main() {}
