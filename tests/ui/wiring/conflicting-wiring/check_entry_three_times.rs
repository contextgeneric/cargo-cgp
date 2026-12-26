//! The same component listed three times in one `check_components!` table.
//!
//! rustc reports an `E0119` for each check impl after the first. The first becomes `[CGP-E015]`,
//! which counts the three entries and asks to keep one. The second states the same mistake and is
//! dropped.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    App {
        GreeterComponent,
        GreeterComponent,
        GreeterComponent,
    }
}

fn main() {}
