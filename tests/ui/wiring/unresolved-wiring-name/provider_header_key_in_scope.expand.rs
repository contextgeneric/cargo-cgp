#![feature(prelude_import)]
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
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod components {
    use cgp::prelude::*;
    pub trait CanGreet {
        fn greet(&self);
    }
    impl<__Context__> CanGreet for __Context__
    where
        __Context__: Greeter<__Context__>,
    {
        fn greet(&self) {
            __Context__::greet(self)
        }
    }
    ///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
    pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
        fn greet(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<GreeterComponent>
            + IsProviderFor<GreeterComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) {
            <__Provider__ as DelegateComponent<
                GreeterComponent,
            >>::Delegate::greet(__context__)
        }
    }
    ///Component marker for [`CanGreet`].
    pub struct GreeterComponent;
    impl<__Context__> Greeter<__Context__> for UseContext
    where
        __Context__: CanGreet,
    {
        fn greet(__context__: &__Context__) {
            __Context__::greet(__context__)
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
        fn greet(__context__: &__Context__) {
            <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
pub mod facade {
    pub use crate::components::*;
}
pub mod local_glob {
    use cgp::prelude::*;
    use crate::components::Greeter as G;
    use crate::components::*;
    impl<__Context__> G<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`G`].
    pub struct GreetHello;
}
pub mod facade_glob {
    use cgp::prelude::*;
    use crate::facade::Greeter as G;
    use crate::facade::*;
    impl<__Context__> G<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`G`].
    pub struct GreetHello;
}
pub mod dependency_glob {
    use cgp::core::error::ErrorTypeProvider as E;
    use cgp::core::error::*;
    use cgp::prelude::*;
    impl<__Context__> E<__Context__> for UseStringError {
        type Error = String;
    }
    impl<__Context__> IsProviderFor<EComponent, __Context__, ()> for UseStringError {}
    ///Provider `UseStringError` for [`E`].
    pub struct UseStringError;
}
pub mod renamed_key {
    use cgp::prelude::*;
    use crate::components::{Greeter as G, GreeterComponent as Key};
    impl<__Context__> G<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`G`].
    pub struct GreetHello;
}
pub mod qualified_attribute {
    use crate::components::{Greeter as G, GreeterComponent};
    pub struct GreetHello;
    impl<Context> G<Context> for GreetHello {
        fn greet(_context: &Context) {}
    }
    impl<Context> IsProviderFor<GComponent, Context, ()> for GreetHello {}
    pub struct GreetBye;
    impl<Context> G<Context> for GreetBye {
        fn greet(_context: &Context) {}
    }
    impl<Context> IsProviderFor<GComponent, Context, ()> for GreetBye {}
}
fn main() {}
