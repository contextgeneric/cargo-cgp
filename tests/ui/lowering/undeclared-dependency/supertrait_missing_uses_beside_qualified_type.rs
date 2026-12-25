//! A provider that writes its component's abstract type as `<Self as HasErrorType>::Error` in a
//! signature, without the import that its component requires.
//!
//! The `[CGP-E036]` names the import. rustc's other two errors have the same cause and stay beside
//! it: the type in the signature is not well-formed, and the method asks more than its trait does.
//! Both name the generated `__Context__`. `GreetImported` has the import, and compiles.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[use_type(HasErrorType.Error)]
pub trait CanGreet {
    fn greet(&self) -> Result<(), Error>;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> Result<(), <Self as HasErrorType>::Error> {
        Ok(())
    }
}

#[cgp_impl(new GreetImported)]
#[use_type(HasErrorType.Error)]
impl Greeter {
    fn greet(&self) -> Result<(), Error> {
        Ok(())
    }
}

fn main() {}
