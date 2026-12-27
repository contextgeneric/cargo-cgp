//! A provider header that a `macro_rules!` macro of the program writes, whose component key does
//! not resolve, so an edit of the import would change the macro's body for one of its uses.
//!
//! `define_greeter!` writes the whole impl, so the trait name at the caret is the macro's own, and
//! the key is not imported (`[CGP-E041]`). `define_provider!` takes the trait's name from its call,
//! under another name than the component's, and writes the attribute that would name the component
//! (`[CGP-E070]`). Each message has a `help` and offers no fix, since the fix of `[CGP-E041]` edits
//! only what the program wrote at that place, and `[CGP-E070]` has none.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041 CGP-E070
//@json

pub mod components {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }
}

pub mod whole_header {
    use cgp::prelude::*;

    use crate::components::Greeter;

    macro_rules! define_greeter {
        ($provider:ident, $greeting:literal) => {
            #[cgp_impl(new $provider)]
            impl Greeter {
                fn greet(&self) -> String {
                    $greeting.to_owned()
                }
            }
        };
    }

    define_greeter!(GreetHello, "Hello");
}

pub mod trait_name_from_call {
    use cgp::prelude::*;

    use crate::components::{Greeter as G, GreeterComponent};

    macro_rules! define_provider {
        ($trait_name:ident, $greeting:literal) => {
            #[cgp_impl(new GreetHello)]
            impl $trait_name {
                fn greet(&self) -> String {
                    $greeting.to_owned()
                }
            }
        };
    }

    define_provider!(G, "Hello");
}

fn main() {}
