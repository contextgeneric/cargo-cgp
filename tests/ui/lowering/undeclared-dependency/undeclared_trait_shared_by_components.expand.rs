#![feature(prelude_import)]
//! Calls of `describe` where two components declare it.
//!
//! A note of rustc's error points at the trait in scope, so `uses_zebra` and `uses_apple` each get
//! the right one. In the form `Self::describe(self)`, no note does, and the tool names the first
//! trait in the compiler's order, `CanDescribeZebra`, although only `CanDescribeApple` is in scope.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod zebra {
    use cgp::prelude::*;
    pub trait CanDescribeZebra {
        fn describe(&self) -> String;
    }
    impl<__Context__> CanDescribeZebra for __Context__
    where
        __Context__: ZebraDescriber<__Context__>,
    {
        fn describe(&self) -> String {
            __Context__::describe(self)
        }
    }
    ///Provider trait for [`CanDescribeZebra`]. A provider imports this trait's component key, [`ZebraDescriberComponent`], beside it.
    pub trait ZebraDescriber<
        __Context__,
    >: IsProviderFor<ZebraDescriberComponent, __Context__, ()> {
        fn describe(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> ZebraDescriber<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ZebraDescriberComponent>
            + IsProviderFor<ZebraDescriberComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ZebraDescriberComponent,
        >>::Delegate: ZebraDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Provider__ as DelegateComponent<
                ZebraDescriberComponent,
            >>::Delegate::describe(__context__)
        }
    }
    ///Component marker for [`CanDescribeZebra`].
    pub struct ZebraDescriberComponent;
    impl<__Context__> ZebraDescriber<__Context__> for UseContext
    where
        __Context__: CanDescribeZebra,
    {
        fn describe(__context__: &__Context__) -> String {
            __Context__::describe(__context__)
        }
    }
    impl<__Context__> IsProviderFor<ZebraDescriberComponent, __Context__, ()>
    for UseContext
    where
        __Context__: CanDescribeZebra,
    {}
    impl<__Context__, __Components__, __Path__> ZebraDescriber<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ZebraDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate::describe(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ZebraDescriberComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ZebraDescriberComponent, __Context__, ()>
            + ZebraDescriber<__Context__>,
    {}
}
pub mod apple {
    use cgp::prelude::*;
    pub trait CanDescribeApple {
        fn describe(&self) -> String;
    }
    impl<__Context__> CanDescribeApple for __Context__
    where
        __Context__: AppleDescriber<__Context__>,
    {
        fn describe(&self) -> String {
            __Context__::describe(self)
        }
    }
    ///Provider trait for [`CanDescribeApple`]. A provider imports this trait's component key, [`AppleDescriberComponent`], beside it.
    pub trait AppleDescriber<
        __Context__,
    >: IsProviderFor<AppleDescriberComponent, __Context__, ()> {
        fn describe(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> AppleDescriber<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<AppleDescriberComponent>
            + IsProviderFor<AppleDescriberComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            AppleDescriberComponent,
        >>::Delegate: AppleDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Provider__ as DelegateComponent<
                AppleDescriberComponent,
            >>::Delegate::describe(__context__)
        }
    }
    ///Component marker for [`CanDescribeApple`].
    pub struct AppleDescriberComponent;
    impl<__Context__> AppleDescriber<__Context__> for UseContext
    where
        __Context__: CanDescribeApple,
    {
        fn describe(__context__: &__Context__) -> String {
            __Context__::describe(__context__)
        }
    }
    impl<__Context__> IsProviderFor<AppleDescriberComponent, __Context__, ()>
    for UseContext
    where
        __Context__: CanDescribeApple,
    {}
    impl<__Context__, __Components__, __Path__> AppleDescriber<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: AppleDescriber<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate::describe(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<AppleDescriberComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<AppleDescriberComponent, __Context__, ()>
            + AppleDescriber<__Context__>,
    {}
}
pub mod uses_zebra {
    use cgp::prelude::*;
    use super::zebra::CanDescribeZebra;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self) -> String;
    }
    impl<__Context__> Greet for __Context__ {
        fn greet(&self) -> String {
            self.describe()
        }
    }
}
pub mod uses_apple {
    use cgp::prelude::*;
    use super::apple::CanDescribeApple;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self) -> String;
    }
    impl<__Context__> Greet for __Context__ {
        fn greet(&self) -> String {
            self.describe()
        }
    }
}
pub mod uses_apple_by_path {
    use cgp::prelude::*;
    use super::apple::CanDescribeApple;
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
fn main() {}
