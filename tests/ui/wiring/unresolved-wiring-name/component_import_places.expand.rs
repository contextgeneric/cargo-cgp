#![feature(prelude_import)]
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
            <__Context__ as Greeter<__Context__>>::greet(self)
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
        fn greet(__context__: &__Context__) {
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
        fn greet(__context__: &__Context__) {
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
    impl<__Context__> Greeter<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`Greeter`].
    pub struct GreetHello;
}
#[rustfmt::skip]
pub mod one_line {
    use cgp::prelude::*;
    pub struct Person;
    impl DelegateComponent<GreeterComponent> for Person {
        type Delegate = crate::components::GreetHello;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for Person
    where
        crate::components::GreetHello: IsProviderFor<
            GreeterComponent,
            __Context__,
            __Params__,
        >,
    {}
}
macro_rules! import_prelude {
    () => {
        use cgp::prelude::*;
    };
}
pub mod import_from_macro {
    use cgp::prelude::*;
    pub struct Person;
    impl DelegateComponent<GreeterComponent> for Person {
        type Delegate = crate::components::GreetHello;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for Person
    where
        crate::components::GreetHello: IsProviderFor<
            GreeterComponent,
            __Context__,
            __Params__,
        >,
    {}
}
macro_rules! define_module {
    ($module:ident, $key:ident, $greeter:ident) => {
        pub mod $module { use cgp::prelude::*; use crate ::components::Greeter as
        $greeter; pub struct Person; delegate_components! { Person { $key : crate
        ::components::GreetHello, } } #[cgp_impl(new GreetAgain)] impl $greeter { fn
        greet(& self) {} } }
    };
}
pub mod generated {
    use cgp::prelude::*;
    use crate::components::Greeter as G;
    pub struct Person;
    impl DelegateComponent<GreeterComponent> for Person {
        type Delegate = crate::components::GreetHello;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for Person
    where
        crate::components::GreetHello: IsProviderFor<
            GreeterComponent,
            __Context__,
            __Params__,
        >,
    {}
    impl<__Context__> G<__Context__> for GreetAgain {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GComponent, __Context__, ()> for GreetAgain {}
    ///Provider `GreetAgain` for [`G`].
    pub struct GreetAgain;
}
fn main() {}
