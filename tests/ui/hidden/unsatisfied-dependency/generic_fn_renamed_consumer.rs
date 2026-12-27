//! A generic function that calls a consumer method on its parameter, in a module that imports the
//! consumer trait under another name.
//!
//! The `[CGP-E129]` names the cause by the name of the declaration, `CanGreet`. Its help asks for
//! the bound `C: CanGreet`, a name that is not in scope there. The bound to add is `C: Greets`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E129

pub mod traits {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> bool;
    }
}

pub mod generic {
    use super::traits::CanGreet as Greets;

    pub fn run<C>(context: &C) -> bool {
        context.greet()
    }
}

fn main() {}
