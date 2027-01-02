//! A call that needs the error type, whose `type` statement lacks the import of the short name.
//!
//! The output must show the error on `Error`, with the import that it lacks. `GreetHello` is
//! right, so a `[CGP-E020]` on the call would be false. rustc also reports an overflow on the type
//! `Error` of `App`, which only follows from the same name.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[use_type(HasErrorType.Error)]
pub trait CanGreet {
    fn greet(&self) -> Result<(), Error>;
}

#[cgp_impl(new GreetHello)]
#[use_type(HasErrorType.Error)]
impl Greeter {
    fn greet(&self) -> Result<(), Error> {
        Ok(())
    }
}

pub struct App;

delegate_components! {
    App {
        type Error = String;
        GreeterComponent: GreetHello,
    }
}

fn main() {
    App.greet().unwrap();
}
