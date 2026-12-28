#![feature(prelude_import)]
//! Definitions inside the body of a provider that lack the import of an abstract type too.
//!
//! An import on the outer provider does not reach a `Self::Error` of the inner definition, and one
//! on the inner definition does not reach the outer provider. So each of them gets a `[CGP-E035]`
//! of its own. The bare `Error` of an outer provider keeps rustc's `E0425` beside the report on the
//! inner one, since no requirement of its own names the type.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCheck {
    fn check(&self) -> bool;
}
impl<__Context__> CanCheck for __Context__
where
    __Context__: Checker<__Context__>,
{
    fn check(&self) -> bool {
        <__Context__ as Checker<__Context__>>::check(self)
    }
}
///Provider trait for [`CanCheck`]. A provider imports this trait's component key, [`CheckerComponent`], beside it.
pub trait Checker<__Context__>: IsProviderFor<CheckerComponent, __Context__, ()> {
    fn check(__context__: &__Context__) -> bool;
}
impl<__Provider__, __Context__> Checker<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CheckerComponent>
        + IsProviderFor<CheckerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CheckerComponent,
    >>::Delegate: Checker<__Context__>,
{
    fn check(__context__: &__Context__) -> bool {
        <<__Provider__ as DelegateComponent<
            CheckerComponent,
        >>::Delegate as Checker<__Context__>>::check(__context__)
    }
}
///Component marker for [`CanCheck`].
pub struct CheckerComponent;
impl<__Context__> Checker<__Context__> for UseContext
where
    __Context__: CanCheck,
{
    fn check(__context__: &__Context__) -> bool {
        <__Context__ as CanCheck>::check(__context__)
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for UseContext
where
    __Context__: CanCheck,
{}
impl<__Context__, __Components__, __Path__> Checker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Checker<__Context__>,
{
    fn check(__context__: &__Context__) -> bool {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Checker<__Context__>>::check(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CheckerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CheckerComponent, __Context__, ()>
        + Checker<__Context__>,
{}
impl<__Context__> Checker<__Context__> for CheckBoth {
    fn check(__context__: &__Context__) -> bool {
        impl<__Context__> Checker<__Context__> for CheckInside {
            fn check(__context__: &__Context__) -> bool {
                let _inner: Option<__Context__::Error> = None;
                true
            }
        }
        impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()>
        for CheckInside {}
        ///Provider `CheckInside` for [`Checker`].
        pub struct CheckInside;
        let _outer: Option<__Context__::Error> = None;
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for CheckBoth {}
///Provider `CheckBoth` for [`Checker`].
pub struct CheckBoth;
impl<__Context__> Checker<__Context__> for CheckBare {
    fn check(__context__: &__Context__) -> bool {
        impl<__Context__> Checker<__Context__> for CheckInsideBare {
            fn check(__context__: &__Context__) -> bool {
                let _inner: Option<__Context__::Error> = None;
                true
            }
        }
        impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()>
        for CheckInsideBare {}
        ///Provider `CheckInsideBare` for [`Checker`].
        pub struct CheckInsideBare;
        let _outer: Option<Error> = None;
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for CheckBare {}
///Provider `CheckBare` for [`Checker`].
pub struct CheckBare;
impl<__Context__> Checker<__Context__> for CheckAroundFn {
    fn check(__context__: &__Context__) -> bool {
        ///The trait for the `inner_fn` operation.
        trait InnerFn {
            ///The `inner_fn` operation.
            fn inner_fn(&self) -> bool;
        }
        impl<__Context__> InnerFn for __Context__ {
            fn inner_fn(&self) -> bool {
                let _inner: Option<Self::Error> = None;
                true
            }
        }
        let _outer: Option<__Context__::Error> = None;
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for CheckAroundFn {}
///Provider `CheckAroundFn` for [`Checker`].
pub struct CheckAroundFn;
fn main() {}
