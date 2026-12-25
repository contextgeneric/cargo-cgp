//! Provider headers that name a trait imported under another name, with the key in scope by each
//! kind of import.
//!
//! A glob of the module that declares the key, of a module that re-exports it, or of a dependency's
//! module brings the key into scope, so the fix adds no import and names the key alone. A `use`
//! that renames the key counts as well, although the module then knows it as `Key` alone, so the
//! attribute that the fix writes does not resolve. The attribute keeps the spelling of the program,
//! with its path, and an empty pair of parentheses takes the key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070

pub mod components {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub mod facade {
    pub use crate::components::*;
}

pub mod local_glob {
    use cgp::prelude::*;

    use crate::components::Greeter as G;
    use crate::components::*;

    #[cgp_impl(new GreetHello)]
    impl G {
        fn greet(&self) {}
    }
}

pub mod facade_glob {
    use cgp::prelude::*;

    use crate::facade::Greeter as G;
    use crate::facade::*;

    #[cgp_impl(new GreetHello)]
    impl G {
        fn greet(&self) {}
    }
}

pub mod dependency_glob {
    use cgp::core::error::ErrorTypeProvider as E;
    use cgp::core::error::*;
    use cgp::prelude::*;

    #[cgp_impl(new UseStringError)]
    impl E {
        type Error = String;
    }
}

pub mod renamed_key {
    use cgp::prelude::*;

    use crate::components::{Greeter as G, GreeterComponent as Key};

    #[cgp_impl(new GreetHello)]
    impl G {
        fn greet(&self) {}
    }
}

pub mod qualified_attribute {
    use crate::components::{Greeter as G, GreeterComponent};

    pub struct GreetHello;

    #[cgp::prelude::cgp_provider]
    impl<Context> G<Context> for GreetHello {
        fn greet(_context: &Context) {}
    }

    pub struct GreetBye;

    #[cgp::prelude::cgp_provider()]
    impl<Context> G<Context> for GreetBye {
        fn greet(_context: &Context) {}
    }
}

fn main() {}
