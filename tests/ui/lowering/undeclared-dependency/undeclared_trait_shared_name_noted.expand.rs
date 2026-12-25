#![feature(prelude_import)]
//! Calls of `describe` where the `#[cgp_fn]` trait `Describe` and the consumer trait `CanDescribe`
//! both declare it.
//!
//! In `by_method`, a note of rustc's error points at `Describe`, so the tool names that trait. A
//! consumer trait comes first otherwise, as in `by_path`, where the tool names `CanDescribe`
//! although only `Describe` is in scope. A trait that the function declares is passed over, so
//! `declared_first` gets a `[CGP-E030]` for `Describe`. Its receiver is a clone of `Value`, which
//! `#[uses]` cannot bound.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod counted {
    use cgp::prelude::*;
    ///The trait for the `describe` operation.
    pub trait Describe {
        ///The `describe` operation.
        fn describe(&self) -> String;
    }
    impl<__Context__> Describe for __Context__
    where
        Self: HasField<Symbol!("count"), Value = u64>,
    {
        fn describe(&self) -> String {
            let count: &u64 = HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("count")>,
            );
            count.to_string()
        }
    }
}
pub mod component {
    use cgp::prelude::*;
    pub trait CanDescribe {
        fn describe(&self) -> String;
    }
    impl<__Context__> CanDescribe for __Context__
    where
        __Context__: Describer<__Context__>,
    {
        fn describe(&self) -> String {
            __Context__::describe(self)
        }
    }
    ///Provider trait for [`CanDescribe`]. A provider imports this trait's component key, [`DescriberComponent`], beside it.
    pub trait Describer<
        __Context__,
    >: IsProviderFor<DescriberComponent, __Context__, ()> {
        fn describe(__context__: &__Context__) -> String;
    }
    impl<__Provider__, __Context__> Describer<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<DescriberComponent>
            + IsProviderFor<DescriberComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            DescriberComponent,
        >>::Delegate: Describer<__Context__>,
    {
        fn describe(__context__: &__Context__) -> String {
            <__Provider__ as DelegateComponent<
                DescriberComponent,
            >>::Delegate::describe(__context__)
        }
    }
    ///Component marker for [`CanDescribe`].
    pub struct DescriberComponent;
    impl<__Context__> Describer<__Context__> for UseContext
    where
        __Context__: CanDescribe,
    {
        fn describe(__context__: &__Context__) -> String {
            __Context__::describe(__context__)
        }
    }
    impl<__Context__> IsProviderFor<DescriberComponent, __Context__, ()> for UseContext
    where
        __Context__: CanDescribe,
    {}
    impl<__Context__, __Components__, __Path__> Describer<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: Describer<__Context__>,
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
    > IsProviderFor<DescriberComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<DescriberComponent, __Context__, ()>
            + Describer<__Context__>,
    {}
}
pub mod by_method {
    use cgp::prelude::*;
    use super::counted::Describe;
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
pub mod by_path {
    use cgp::prelude::*;
    use super::counted::Describe;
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
pub mod declared_first {
    use cgp::prelude::*;
    use super::component::CanDescribe;
    ///The trait for the `greet` operation.
    pub trait Greet<Value: Clone> {
        ///The `greet` operation.
        fn greet(&self, value: &Value) -> String;
    }
    impl<__Context__, Value: Clone> Greet<Value> for __Context__
    where
        Self: CanDescribe,
    {
        fn greet(&self, value: &Value) -> String {
            value.clone().describe()
        }
    }
}
fn main() {}
