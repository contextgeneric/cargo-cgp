//! The place of the `use` line that a fix inserts, where the module's first `use` item is not on a
//! line of its own, or is not the program's.
//!
//! `one_line` opens its module and its first `use` on one line, so the fix inserts the import
//! before that `use`, without a line of its own. The `use` of `import_from_macro` comes from a
//! macro, so the fix goes to the start of the module. A macro writes the whole module `generated`,
//! which leaves no place to insert a line. The message on its key then keeps the plain help, and
//! the attribute of the provider names the key by its path.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041 CGP-E070

pub mod components {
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

#[rustfmt::skip]
pub mod one_line { use cgp::prelude::*;

    pub struct Person;

    delegate_components! {
        Person {
            GreeterComponent: crate::components::GreetHello,
        }
    }
}

macro_rules! import_prelude {
    () => {
        use cgp::prelude::*;
    };
}

pub mod import_from_macro {
    import_prelude!();

    pub struct Person;

    cgp::prelude::delegate_components! {
        Person {
            GreeterComponent: crate::components::GreetHello,
        }
    }
}

macro_rules! define_module {
    ($module:ident, $key:ident, $greeter:ident) => {
        pub mod $module {
            use cgp::prelude::*;

            use crate::components::Greeter as $greeter;

            pub struct Person;

            delegate_components! {
                Person {
                    $key: crate::components::GreetHello,
                }
            }

            #[cgp_impl(new GreetAgain)]
            impl $greeter {
                fn greet(&self) {}
            }
        }
    };
}

define_module!(generated, GreeterComponent, G);

fn main() {}
