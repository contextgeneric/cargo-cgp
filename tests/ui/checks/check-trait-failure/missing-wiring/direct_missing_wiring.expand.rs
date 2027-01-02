#![feature(prelude_import)]
//! The simplest missing wiring: a `check_components!` asserts a
//! component the context does not wire at all. There is no transitive dependency here;
//! `App` has an empty wiring table, so `App: DelegateComponent<FooProviderComponent>`
//! is unmet directly under the checked `CanUseComponent` obligation.
//!
//! The dependency chain is therefore a single node: the `CanUseFoo` consumer the
//! missing wiring would provide, with the same `[CGP-E001]` header and a
//! `root cause: missing wiring for \`FooProviderComponent\` on \`App\`` note. It pins
//! that the resolver reports a bare unwired component, not only one reached through a
//! provider's impl-side dependency (that transitive case is basic_missing_wiring.rs).
//!
//! See cgp-knowledge-base/cargo-cgp/implementation/causes/wiring.md.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanUseFoo {
    fn foo(&self);
}
impl<__Context__> CanUseFoo for __Context__
where
    __Context__: FooProvider<__Context__>,
{
    fn foo(&self) {
        <__Context__ as FooProvider<__Context__>>::foo(self)
    }
}
///Provider trait for [`CanUseFoo`]. A provider imports this trait's component key, [`FooProviderComponent`], beside it.
pub trait FooProvider<
    __Context__,
>: IsProviderFor<FooProviderComponent, __Context__, ()> {
    fn foo(__context__: &__Context__);
}
impl<__Provider__, __Context__> FooProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FooProviderComponent>
        + IsProviderFor<FooProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FooProviderComponent,
    >>::Delegate: FooProvider<__Context__>,
{
    fn foo(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            FooProviderComponent,
        >>::Delegate as FooProvider<__Context__>>::foo(__context__)
    }
}
///Component marker for [`CanUseFoo`].
pub struct FooProviderComponent;
impl<__Context__> FooProvider<__Context__> for UseContext
where
    __Context__: CanUseFoo,
{
    fn foo(__context__: &__Context__) {
        <__Context__ as CanUseFoo>::foo(__context__)
    }
}
impl<__Context__> IsProviderFor<FooProviderComponent, __Context__, ()> for UseContext
where
    __Context__: CanUseFoo,
{}
impl<__Context__, __Components__, __Path__> FooProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: FooProvider<__Context__>,
{
    fn foo(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as FooProvider<__Context__>>::foo(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FooProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FooProviderComponent, __Context__, ()>
        + FooProvider<__Context__>,
{}
impl<__Context__> FooProvider<__Context__> for DoFoo {
    fn foo(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<FooProviderComponent, __Context__, ()> for DoFoo {}
///Provider `DoFoo` for [`FooProvider`].
pub struct DoFoo;
pub struct App;
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<FooProviderComponent, ()> for App {}
fn main() {}
