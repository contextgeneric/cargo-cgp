#![feature(prelude_import)]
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
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod components {
    use cgp::prelude::*;
    pub trait CanGreet {
        fn greet(&self) -> String;
    }
    impl<__Context__> CanGreet for __Context__
    where
        __Context__: Greeter<__Context__>,
    {
        fn greet(&self) -> String {
            <__Context__ as Greeter<__Context__>>::greet(self)
        }
    }
    ///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
    pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
        fn greet(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<GreeterComponent>
            + IsProviderFor<GreeterComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) -> String {
            <<__Provider__ as DelegateComponent<
                GreeterComponent,
            >>::Delegate as Greeter<__Context__>>::greet(__context__)
        }
    }
    ///Component marker for [`CanGreet`].
    pub struct GreeterComponent;
    impl<__Context__> Greeter<__Context__> for UseContext
    where
        __Context__: CanGreet,
    {
        fn greet(__context__: &__Context__) -> String {
            <__Context__ as CanGreet>::greet(__context__)
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
    where
        __Context__: CanGreet,
    {}
    impl<__Context__, __Components__, __Path__> Greeter<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) -> String {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Greeter<__Context__>>::greet(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<GreeterComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
            + Greeter<__Context__>,
    {}
}
pub mod whole_header {
    use cgp::prelude::*;
    use crate::components::Greeter;
    macro_rules! define_greeter {
        ($provider:ident, $greeting:literal) => {
            #[cgp_impl(new $provider)] impl Greeter { fn greet(& self) -> String {
            $greeting .to_owned() } }
        };
    }
    impl<__Context__> Greeter<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) -> String {
            "Hello".to_owned()
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`Greeter`].
    pub struct GreetHello;
}
pub mod trait_name_from_call {
    use cgp::prelude::*;
    use crate::components::{Greeter as G, GreeterComponent};
    macro_rules! define_provider {
        ($trait_name:ident, $greeting:literal) => {
            #[cgp_impl(new GreetHello)] impl $trait_name { fn greet(& self) -> String {
            $greeting .to_owned() } }
        };
    }
    impl<__Context__> G<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) -> String {
            "Hello".to_owned()
        }
    }
    impl<__Context__> IsProviderFor<GComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`G`].
    pub struct GreetHello;
}
fn main() {}
