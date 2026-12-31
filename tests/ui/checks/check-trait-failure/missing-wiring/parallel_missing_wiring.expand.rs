#![feature(prelude_import)]
//! Two independent missing wirings surface as two separate root
//! causes. `DoFooWithBarBaz` depends on both `CanUseBar` and `CanUseBaz`
//! (`#[uses(CanUseBar, CanUseBaz)]`), and `App` wires neither `BarProviderComponent`
//! nor `BazProviderComponent`, so both are missing.
//!
//! This is the missing-wiring analog of `parallel_branches`: the
//! resolver follows *every* unmet dependency, not just the first the next-generation
//! solver stops at, so a single `[CGP-E001]` header carries one `root causes:` note that
//! names both, over one tree branching to each unwired component.
//! A regression that followed only the first unmet bound would report one and hide the
//! other.
//!
//! See cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/walk.md
//! (every unmet clause is followed).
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
pub trait CanUseBar {
    fn bar(&self);
}
impl<__Context__> CanUseBar for __Context__
where
    __Context__: BarProvider<__Context__>,
{
    fn bar(&self) {
        <__Context__ as BarProvider<__Context__>>::bar(self)
    }
}
///Provider trait for [`CanUseBar`]. A provider imports this trait's component key, [`BarProviderComponent`], beside it.
pub trait BarProvider<
    __Context__,
>: IsProviderFor<BarProviderComponent, __Context__, ()> {
    fn bar(__context__: &__Context__);
}
impl<__Provider__, __Context__> BarProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<BarProviderComponent>
        + IsProviderFor<BarProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BarProviderComponent,
    >>::Delegate: BarProvider<__Context__>,
{
    fn bar(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            BarProviderComponent,
        >>::Delegate as BarProvider<__Context__>>::bar(__context__)
    }
}
///Component marker for [`CanUseBar`].
pub struct BarProviderComponent;
impl<__Context__> BarProvider<__Context__> for UseContext
where
    __Context__: CanUseBar,
{
    fn bar(__context__: &__Context__) {
        <__Context__ as CanUseBar>::bar(__context__)
    }
}
impl<__Context__> IsProviderFor<BarProviderComponent, __Context__, ()> for UseContext
where
    __Context__: CanUseBar,
{}
impl<__Context__, __Components__, __Path__> BarProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BarProvider<__Context__>,
{
    fn bar(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BarProvider<__Context__>>::bar(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BarProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BarProviderComponent, __Context__, ()>
        + BarProvider<__Context__>,
{}
pub trait CanUseBaz {
    fn baz(&self);
}
impl<__Context__> CanUseBaz for __Context__
where
    __Context__: BazProvider<__Context__>,
{
    fn baz(&self) {
        <__Context__ as BazProvider<__Context__>>::baz(self)
    }
}
///Provider trait for [`CanUseBaz`]. A provider imports this trait's component key, [`BazProviderComponent`], beside it.
pub trait BazProvider<
    __Context__,
>: IsProviderFor<BazProviderComponent, __Context__, ()> {
    fn baz(__context__: &__Context__);
}
impl<__Provider__, __Context__> BazProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<BazProviderComponent>
        + IsProviderFor<BazProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BazProviderComponent,
    >>::Delegate: BazProvider<__Context__>,
{
    fn baz(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            BazProviderComponent,
        >>::Delegate as BazProvider<__Context__>>::baz(__context__)
    }
}
///Component marker for [`CanUseBaz`].
pub struct BazProviderComponent;
impl<__Context__> BazProvider<__Context__> for UseContext
where
    __Context__: CanUseBaz,
{
    fn baz(__context__: &__Context__) {
        <__Context__ as CanUseBaz>::baz(__context__)
    }
}
impl<__Context__> IsProviderFor<BazProviderComponent, __Context__, ()> for UseContext
where
    __Context__: CanUseBaz,
{}
impl<__Context__, __Components__, __Path__> BazProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BazProvider<__Context__>,
{
    fn baz(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BazProvider<__Context__>>::baz(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BazProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BazProviderComponent, __Context__, ()>
        + BazProvider<__Context__>,
{}
impl<__Context__> FooProvider<__Context__> for DoFooWithBarBaz
where
    __Context__: CanUseBar + CanUseBaz,
{
    fn foo(__context__: &__Context__) {
        __context__.bar();
        __context__.baz();
    }
}
impl<__Context__> IsProviderFor<FooProviderComponent, __Context__, ()>
for DoFooWithBarBaz
where
    __Context__: CanUseBar + CanUseBaz,
{}
///Provider `DoFooWithBarBaz` for [`FooProvider`].
pub struct DoFooWithBarBaz;
///Wiring table `App`.
pub struct App;
impl DelegateComponent<FooProviderComponent> for App {
    type Delegate = DoFooWithBarBaz;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FooProviderComponent, __Context__, __Params__> for App
where
    DoFooWithBarBaz: IsProviderFor<FooProviderComponent, __Context__, __Params__>,
{}
trait __CanUseApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseApp<FooProviderComponent, ()> for App {}
fn main() {}
