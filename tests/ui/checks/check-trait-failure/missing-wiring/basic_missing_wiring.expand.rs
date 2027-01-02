#![feature(prelude_import)]
//! A *transitive* missing wiring. `DoFooWithBar` carries the
//! impl-side dependency `#[uses(CanUseBar)]`, so `App` can only use `FooProvider`
//! if it also wires the `BarProvider` component, but `App` wires only
//! `FooProviderComponent`, never `BarProviderComponent`. The check therefore fails
//! not because a field is missing but because a component the wired provider needs
//! is not delegated at all.
//!
//! This is the missing-wiring analog of `missing_dependency`: the typed resolver walks the same
//! chain of consumer and provider trait impls, but the terminal leaf is an unmet
//! `DelegateComponent<BarProviderComponent>` on the context rather than an unmet `HasField`. It
//! renders as a `[CGP-E001]` header over one
//! `` root cause: [CGP-E113] missing wiring for `BarProviderComponent` on `App` `` note, with the
//! dependency chain bottoming out at the `CanUseBar` trait the missing component would supply.
//!
//! See cgp-knowledge-base/cgp/errors/checks/check-trait-failure.md, for a
//! component without an entry, and
//! cgp-knowledge-base/cargo-cgp/implementation/causes/wiring.md.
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
impl<__Context__> BarProvider<__Context__> for DoBar {
    fn bar(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<BarProviderComponent, __Context__, ()> for DoBar {}
///Provider `DoBar` for [`BarProvider`].
pub struct DoBar;
impl<__Context__> FooProvider<__Context__> for DoFooWithBar
where
    __Context__: CanUseBar,
{
    fn foo(__context__: &__Context__) {
        __context__.bar()
    }
}
impl<__Context__> IsProviderFor<FooProviderComponent, __Context__, ()> for DoFooWithBar
where
    __Context__: CanUseBar,
{}
///Provider `DoFooWithBar` for [`FooProvider`].
pub struct DoFooWithBar;
///Wiring table `App`.
pub struct App;
impl DelegateComponent<FooProviderComponent> for App {
    type Delegate = DoFooWithBar;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FooProviderComponent, __Context__, __Params__> for App
where
    DoFooWithBar: IsProviderFor<FooProviderComponent, __Context__, __Params__>,
{}
trait __CanUseApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseApp<FooProviderComponent, ()> for App {}
fn main() {}
