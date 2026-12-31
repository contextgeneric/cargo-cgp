#![feature(prelude_import)]
//! Names that look like the unimported abstract type of a `[CGP-E035]`, which its import leaves.
//!
//! `#[use_type(HasErrorType.Error)]` rewrites the bare `Error` alone. It leaves a name with
//! arguments, one behind a path, another name, and a constructor. The body of a function inside the
//! provider cannot use the provider's context. Another provider and a free function need an import
//! or a type of their own. So each of them has to keep its error beside the `[CGP-E035]`. It is
//! rustc's, which suggests `std::error::Error`.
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
impl<__Context__> Checker<__Context__> for CheckNearNames {
    fn check(__context__: &__Context__) -> bool {
        let _used: Option<__Context__::Error> = None;
        let _with_argument: Option<Error<u8>> = None;
        let _behind_path: Option<self::Error> = None;
        let _other_name: Option<Failure> = None;
        let _constructor = Error { code: 1 };
        fn helper() -> Option<Error> {
            None
        }
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for CheckNearNames {}
///Provider `CheckNearNames` for [`Checker`].
pub struct CheckNearNames;
impl<__Context__> Checker<__Context__> for CheckBareName {
    fn check(__context__: &__Context__) -> bool {
        let _error: Option<Error> = None;
        true
    }
}
impl<__Context__> IsProviderFor<CheckerComponent, __Context__, ()> for CheckBareName {}
///Provider `CheckBareName` for [`Checker`].
pub struct CheckBareName;
pub fn outside() -> Option<Error> {
    None
}
fn main() {}
