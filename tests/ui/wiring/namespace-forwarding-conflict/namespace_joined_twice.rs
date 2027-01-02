//! A context that joins one namespace in two blocks.
//!
//! Each join forwards every key, so the two overlap as the joins of two namespaces do, and the tool
//! reports `[CGP-E012]` with `Base` named twice.
//!
//! CGP error class: overlapping namespace forwarding (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-forwarding-conflict.md).

//@quality: acceptable
//@codes: CGP-E012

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

cgp_namespace! {
    new Base {
        GreeterComponent: GreetHello,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace Base;
    }
}

// MISTAKE: the first block joins the namespace already.
delegate_components! {
    App {
        namespace Base;
    }
}

fn main() {}
