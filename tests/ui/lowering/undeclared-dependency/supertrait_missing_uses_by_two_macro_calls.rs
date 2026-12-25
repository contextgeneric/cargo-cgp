//! Two calls of one `macro_rules!` macro, which each write a provider without the
//! `#[uses(HasName)]` that its component requires.
//!
//! rustc prints an `E0277` for each call. Both are at one place in the macro, where the tool takes
//! the first provider, so it names `GreetFirst` at whichever call's error arrives first, and drops
//! the other error as a repeat. On several threads, the call shown differs between runs.
//! `supertrait_missing_uses_by_one_macro` has the two providers in one call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036
//@varies-under-threads: the two errors tie in the output's order, so the first to arrive counts

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(Greeter)]
#[extend(HasName)]
pub trait CanGreet {
    fn greet(&self);
}

macro_rules! greeter {
    ($provider:ident) => {
        #[cgp_impl(new $provider)]
        impl Greeter {
            fn greet(&self) {}
        }
    };
}

greeter!(GreetFirst);
greeter!(GreetSecond);

fn main() {}
