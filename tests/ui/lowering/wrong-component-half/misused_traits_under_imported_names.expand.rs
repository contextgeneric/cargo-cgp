#![feature(prelude_import)]
//! The wrong half of a component in `#[uses]`, in a `#[cgp_impl]` header, and in `#[use_provider]`,
//! in modules that import both traits under other names.
//!
//! Each message and its `help` write the traits by the module's own names, such as `GreetProvider`,
//! on which the caret of the error is. A glob counts as an import. In `by_path`, the module has no
//! name for either trait, so the message has the declared ones.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod traits {
    use cgp::prelude::*;
    pub trait CanGreet {
        fn greet(&self) -> bool;
    }
    impl<__Context__> CanGreet for __Context__
    where
        __Context__: Greeter<__Context__>,
    {
        fn greet(&self) -> bool {
            <__Context__ as Greeter<__Context__>>::greet(self)
        }
    }
    ///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
    pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
        fn greet(__context__: &__Context__) -> bool;
    }
    impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<GreeterComponent>
            + IsProviderFor<GreeterComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) -> bool {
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
        fn greet(__context__: &__Context__) -> bool {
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
        fn greet(__context__: &__Context__) -> bool {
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
    pub trait CanShow<Value> {
        fn show(&self, value: Value) -> bool;
    }
    impl<__Context__, Value> CanShow<Value> for __Context__
    where
        __Context__: Shower<__Context__, Value>,
    {
        fn show(&self, value: Value) -> bool {
            <__Context__ as Shower<__Context__, Value>>::show(self, value)
        }
    }
    ///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
    pub trait Shower<
        __Context__,
        Value,
    >: IsProviderFor<ShowerComponent, __Context__, (Value)> {
        fn show(__context__: &__Context__, value: Value) -> bool;
    }
    impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
    where
        __Provider__: DelegateComponent<ShowerComponent>
            + IsProviderFor<ShowerComponent, __Context__, (Value)>,
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate: Shower<__Context__, Value>,
    {
        fn show(__context__: &__Context__, value: Value) -> bool {
            <<__Provider__ as DelegateComponent<
                ShowerComponent,
            >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
        }
    }
    ///Component marker for [`CanShow`].
    pub struct ShowerComponent;
    impl<__Context__, Value> Shower<__Context__, Value> for UseContext
    where
        __Context__: CanShow<Value>,
    {
        fn show(__context__: &__Context__, value: Value) -> bool {
            <__Context__ as CanShow<Value>>::show(__context__, value)
        }
    }
    impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
    for UseContext
    where
        __Context__: CanShow<Value>,
    {}
    impl<__Context__, Value, __Components__, __Path__> Shower<__Context__, Value>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Value)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate: Shower<__Context__, Value>,
    {
        fn show(__context__: &__Context__, value: Value) -> bool {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@Value)>>::Output,
            >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
        }
    }
    impl<
        __Context__,
        Value,
        __Components__,
        __Path__,
    > IsProviderFor<ShowerComponent, __Context__, (Value)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Value)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (Value)>
            + Shower<__Context__, Value>,
    {}
}
pub mod in_uses {
    use cgp::prelude::*;
    use super::traits::{CanGreet as Greets, Greeter as GreetProvider};
    ///The trait for the `greet_twice` operation.
    pub trait GreetTwice {
        ///The `greet_twice` operation.
        fn greet_twice(&self) -> bool;
    }
    impl<__Context__> GreetTwice for __Context__
    where
        Self: GreetProvider,
    {
        fn greet_twice(&self) -> bool {
            self.greet() && self.greet()
        }
    }
}
pub mod in_header {
    use cgp::prelude::*;
    use super::traits::{CanShow as Shows, Shower as ShowProvider};
    impl<__Context__> Shows<__Context__, u8> for ShowNothing {
        fn show(__context__: &__Context__, _value: u8) -> bool {
            false
        }
    }
    impl<__Context__> IsProviderFor<ShowsComponent, __Context__, (u8)> for ShowNothing {}
    ///Provider `ShowNothing` for [`Shows`].
    pub struct ShowNothing;
}
pub mod in_bound {
    use cgp::prelude::*;
    use super::names::*;
    impl<__Context__, Inner> GreetProvider<__Context__> for GreetTwice<Inner>
    where
        Inner: Greets<__Context__>,
    {
        fn greet(__context__: &__Context__) -> bool {
            Inner::greet(__context__) && Inner::greet(__context__)
        }
    }
    impl<__Context__, Inner> IsProviderFor<GreetProviderComponent, __Context__, ()>
    for GreetTwice<Inner>
    where
        Inner: Greets<__Context__>,
    {}
    ///Provider `GreetTwice` for [`GreetProvider`].
    pub struct GreetTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
}
pub mod names {
    pub use super::traits::{
        CanGreet as Greets, Greeter as GreetProvider,
        GreeterComponent as GreetProviderComponent,
    };
}
pub mod by_path {
    use cgp::prelude::*;
    impl<__Context__> super::traits::CanGreet<__Context__> for GreetNever {
        fn greet(__context__: &__Context__) -> bool {
            false
        }
    }
    impl<__Context__> IsProviderFor<super::traits::CanGreetComponent, __Context__, ()>
    for GreetNever {}
    ///Provider `GreetNever` for [`CanGreet`](super::traits::CanGreet).
    pub struct GreetNever;
}
fn main() {}
