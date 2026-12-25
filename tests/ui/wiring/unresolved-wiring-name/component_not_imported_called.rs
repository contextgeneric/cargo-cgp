//! A wiring key whose component is not imported, on a context that is then called.
//!
//! The key is `[CGP-E041]`, with its import. The call overflows (`E0275`) on `Person: CanGreet`,
//! only because the entry has no key. The tool expects an overflow from an entry's value alone, so
//! this one stays beside the report that explains it.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E041

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {}
    }
}

use parts::{CanGreet, GreetHello};

pub struct Person;

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}

fn main() {
    Person.greet();
}
