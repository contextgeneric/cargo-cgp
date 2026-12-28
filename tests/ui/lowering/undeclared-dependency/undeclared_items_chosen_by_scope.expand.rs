#![feature(prelude_import)]
//! Undeclared items whose function several traits declare, of which the module has one in scope.
//!
//! The tool names the trait in scope, which is the one that the program means. An import without a
//! name, `as _`, and one inside the function bring a trait into scope as well, although the
//! attribute then needs an import of its own, so no help writes it. In `out_of_scope`, the module
//! has neither trait. The tool then names the first consumer trait, and nothing says that the other
//! one fits too.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod first {
    use cgp::prelude::*;
    pub trait CanDescribeFirst {
        fn describe(&self) -> String;
    }
    impl<__Context__> CanDescribeFirst for __Context__
    where
        __Context__: FirstDescriber<__Context__>,
    {
        fn describe(&self) -> String {
            <__Context__ as FirstDescriber<__Context__>>::describe(self)
        }
    }
    ///Provider trait for [`CanDescribeFirst`]. A provider imports this trait's component key, [`FirstDescriberComponent`], beside it.
    pub trait FirstDescriber<
        __Context__,
    >: IsProviderFor<FirstDescriberComponent, __Context__, ()> {
        fn describe(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> FirstDescriber<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<FirstDescriberComponent>
            + IsProviderFor<FirstDescriberComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            FirstDescriberComponent,
        >>::Delegate: FirstDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <<__Provider__ as DelegateComponent<
                FirstDescriberComponent,
            >>::Delegate as FirstDescriber<__Context__>>::describe(__context__)
        }
    }
    ///Component marker for [`CanDescribeFirst`].
    pub struct FirstDescriberComponent;
    impl<__Context__> FirstDescriber<__Context__> for UseContext
    where
        __Context__: CanDescribeFirst,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Context__ as CanDescribeFirst>::describe(__context__)
        }
    }
    impl<__Context__> IsProviderFor<FirstDescriberComponent, __Context__, ()>
    for UseContext
    where
        __Context__: CanDescribeFirst,
    {}
    impl<__Context__, __Components__, __Path__> FirstDescriber<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: FirstDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as FirstDescriber<__Context__>>::describe(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<FirstDescriberComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<FirstDescriberComponent, __Context__, ()>
            + FirstDescriber<__Context__>,
    {}
}
pub mod second {
    use cgp::prelude::*;
    pub trait CanDescribeSecond {
        fn describe(&self) -> String;
    }
    impl<__Context__> CanDescribeSecond for __Context__
    where
        __Context__: SecondDescriber<__Context__>,
    {
        fn describe(&self) -> String {
            <__Context__ as SecondDescriber<__Context__>>::describe(self)
        }
    }
    ///Provider trait for [`CanDescribeSecond`]. A provider imports this trait's component key, [`SecondDescriberComponent`], beside it.
    pub trait SecondDescriber<
        __Context__,
    >: IsProviderFor<SecondDescriberComponent, __Context__, ()> {
        fn describe(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> SecondDescriber<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<SecondDescriberComponent>
            + IsProviderFor<SecondDescriberComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            SecondDescriberComponent,
        >>::Delegate: SecondDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <<__Provider__ as DelegateComponent<
                SecondDescriberComponent,
            >>::Delegate as SecondDescriber<__Context__>>::describe(__context__)
        }
    }
    ///Component marker for [`CanDescribeSecond`].
    pub struct SecondDescriberComponent;
    impl<__Context__> SecondDescriber<__Context__> for UseContext
    where
        __Context__: CanDescribeSecond,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Context__ as CanDescribeSecond>::describe(__context__)
        }
    }
    impl<__Context__> IsProviderFor<SecondDescriberComponent, __Context__, ()>
    for UseContext
    where
        __Context__: CanDescribeSecond,
    {}
    impl<__Context__, __Components__, __Path__> SecondDescriber<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: SecondDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as SecondDescriber<__Context__>>::describe(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<SecondDescriberComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<SecondDescriberComponent, __Context__, ()>
            + SecondDescriber<__Context__>,
    {}
}
pub mod without_a_name {
    use cgp::prelude::*;
    use super::second::CanDescribeSecond as _;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self) -> String;
    }
    impl<__Context__> Greet for __Context__ {
        fn greet(&self) -> String {
            Self::describe(self)
        }
    }
}
pub mod in_the_function {
    use cgp::prelude::*;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self) -> String;
    }
    impl<__Context__> Greet for __Context__ {
        fn greet(&self) -> String {
            use super::second::CanDescribeSecond;
            Self::describe(self)
        }
    }
}
pub mod passed_on {
    use cgp::prelude::*;
    use super::second::CanDescribeSecond;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self) -> String;
    }
    impl<__Context__> Greet for __Context__ {
        fn greet(&self) -> String {
            Some(self).map(Self::describe).unwrap()
        }
    }
}
pub mod out_of_scope {
    use cgp::prelude::*;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self) -> String;
    }
    impl<__Context__> Greet for __Context__ {
        fn greet(&self) -> String {
            Self::describe(self)
        }
    }
}
pub mod provider {
    use cgp::prelude::*;
    use super::second::SecondDescriber;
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
    impl<__Context__, Inner> Greeter<__Context__> for GreetWith<Inner> {
        fn greet(__context__: &__Context__) -> String {
            Inner::describe(__context__)
        }
    }
    impl<__Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
    for GreetWith<Inner> {}
    ///Provider `GreetWith` for [`Greeter`].
    pub struct GreetWith<Inner>(pub ::core::marker::PhantomData<Inner>);
}
fn main() {}
