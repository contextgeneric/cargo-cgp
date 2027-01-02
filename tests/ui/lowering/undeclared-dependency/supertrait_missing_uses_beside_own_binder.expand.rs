#![feature(prelude_import)]
//! An error over every lifetime, whose `for<'c>` has the name of a lifetime of the provider.
//!
//! `#[uses(CanBorrow<'c>)]` and `#[uses(for<'b> CanPair<'b, 'c>)]` declare their traits for the
//! provider's own `'c` alone. The types need `for<'c> CanBorrow<'c>` and
//! `for<'c> CanPair<'static, 'c>`, which neither declaration gives. rustc's errors on them stay,
//! beside the `[CGP-E036]`s and for `KeepDeclared` alone.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanBorrow<'a> {}
pub trait CanPair<'a, 'b> {}
pub struct Always<T: for<'c> CanBorrow<'c>>(pub T);
pub struct Half<T: for<'c> CanPair<'static, 'c>>(pub T);
pub trait CanKeep<'c>: CanBorrow<'c> {
    type Output;
    fn keep(&self, value: &'c str);
}
impl<'c, __Context__> CanKeep<'c> for __Context__
where
    __Context__: CanBorrow<'c>,
    __Context__: Keeper<'c, __Context__>,
{
    type Output = <__Context__ as Keeper<'c, __Context__>>::Output;
    fn keep(&self, value: &'c str) {
        <__Context__ as Keeper<'c, __Context__>>::keep(self, value)
    }
}
///Provider trait for [`CanKeep`]. A provider imports this trait's component key, [`KeeperComponent`], beside it.
pub trait Keeper<
    'c,
    __Context__,
>: IsProviderFor<KeeperComponent, __Context__, (Life<'c>)>
where
    __Context__: CanBorrow<'c>,
{
    type Output;
    fn keep(__context__: &__Context__, value: &'c str);
}
impl<'c, __Provider__, __Context__> Keeper<'c, __Context__> for __Provider__
where
    __Context__: CanBorrow<'c>,
    __Provider__: DelegateComponent<KeeperComponent>
        + IsProviderFor<KeeperComponent, __Context__, (Life<'c>)>,
    <__Provider__ as DelegateComponent<
        KeeperComponent,
    >>::Delegate: Keeper<'c, __Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        KeeperComponent,
    >>::Delegate as Keeper<'c, __Context__>>::Output;
    fn keep(__context__: &__Context__, value: &'c str) {
        <<__Provider__ as DelegateComponent<
            KeeperComponent,
        >>::Delegate as Keeper<'c, __Context__>>::keep(__context__, value)
    }
}
///Component marker for [`CanKeep`].
pub struct KeeperComponent;
impl<'c, __Context__> Keeper<'c, __Context__> for UseContext
where
    __Context__: CanBorrow<'c>,
    __Context__: CanKeep<'c>,
{
    type Output = <__Context__ as CanKeep<'c>>::Output;
    fn keep(__context__: &__Context__, value: &'c str) {
        <__Context__ as CanKeep<'c>>::keep(__context__, value)
    }
}
impl<'c, __Context__> IsProviderFor<KeeperComponent, __Context__, (Life<'c>)>
for UseContext
where
    __Context__: CanBorrow<'c>,
    __Context__: CanKeep<'c>,
{}
impl<'c, __Context__, __Components__, __Path__> Keeper<'c, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: CanBorrow<'c>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Keeper<'c, __Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Keeper<'c, __Context__>>::Output;
    fn keep(__context__: &__Context__, value: &'c str) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Keeper<'c, __Context__>>::keep(__context__, value)
    }
}
impl<
    'c,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<KeeperComponent, __Context__, (Life<'c>)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: CanBorrow<'c>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Keeper<'c, __Context__>,
{}
impl<'c, __Context__> Keeper<'c, __Context__> for KeepAlways {
    type Output = Option<Always<__Context__>>;
    fn keep(__context__: &__Context__, _value: &'c str) {}
}
impl<'c, __Context__> IsProviderFor<KeeperComponent, __Context__, (Life<'c>)>
for KeepAlways {}
///Provider `KeepAlways` for [`Keeper`].
pub struct KeepAlways;
impl<'c, __Context__> Keeper<'c, __Context__> for KeepDeclared
where
    __Context__: CanBorrow<'c>,
{
    type Output = Option<Always<__Context__>>;
    fn keep(__context__: &__Context__, _value: &'c str) {}
}
impl<'c, __Context__> IsProviderFor<KeeperComponent, __Context__, (Life<'c>)>
for KeepDeclared
where
    __Context__: CanBorrow<'c>,
{}
///Provider `KeepDeclared` for [`Keeper`].
pub struct KeepDeclared;
pub trait CanHold<'c>: for<'b> CanPair<'b, 'c> {
    type Output;
    fn hold(&self, value: &'c str);
}
impl<'c, __Context__> CanHold<'c> for __Context__
where
    __Context__: for<'b> CanPair<'b, 'c>,
    __Context__: Holder<'c, __Context__>,
{
    type Output = <__Context__ as Holder<'c, __Context__>>::Output;
    fn hold(&self, value: &'c str) {
        <__Context__ as Holder<'c, __Context__>>::hold(self, value)
    }
}
///Provider trait for [`CanHold`]. A provider imports this trait's component key, [`HolderComponent`], beside it.
pub trait Holder<
    'c,
    __Context__,
>: IsProviderFor<HolderComponent, __Context__, (Life<'c>)>
where
    __Context__: for<'b> CanPair<'b, 'c>,
{
    type Output;
    fn hold(__context__: &__Context__, value: &'c str);
}
impl<'c, __Provider__, __Context__> Holder<'c, __Context__> for __Provider__
where
    __Context__: for<'b> CanPair<'b, 'c>,
    __Provider__: DelegateComponent<HolderComponent>
        + IsProviderFor<HolderComponent, __Context__, (Life<'c>)>,
    <__Provider__ as DelegateComponent<
        HolderComponent,
    >>::Delegate: Holder<'c, __Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        HolderComponent,
    >>::Delegate as Holder<'c, __Context__>>::Output;
    fn hold(__context__: &__Context__, value: &'c str) {
        <<__Provider__ as DelegateComponent<
            HolderComponent,
        >>::Delegate as Holder<'c, __Context__>>::hold(__context__, value)
    }
}
///Component marker for [`CanHold`].
pub struct HolderComponent;
impl<'c, __Context__> Holder<'c, __Context__> for UseContext
where
    __Context__: for<'b> CanPair<'b, 'c>,
    __Context__: CanHold<'c>,
{
    type Output = <__Context__ as CanHold<'c>>::Output;
    fn hold(__context__: &__Context__, value: &'c str) {
        <__Context__ as CanHold<'c>>::hold(__context__, value)
    }
}
impl<'c, __Context__> IsProviderFor<HolderComponent, __Context__, (Life<'c>)>
for UseContext
where
    __Context__: for<'b> CanPair<'b, 'c>,
    __Context__: CanHold<'c>,
{}
impl<'c, __Context__, __Components__, __Path__> Holder<'c, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanPair<'b, 'c>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Holder<'c, __Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Holder<'c, __Context__>>::Output;
    fn hold(__context__: &__Context__, value: &'c str) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Holder<'c, __Context__>>::hold(__context__, value)
    }
}
impl<
    'c,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<HolderComponent, __Context__, (Life<'c>)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> CanPair<'b, 'c>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Holder<'c, __Context__>,
{}
impl<'c, __Context__> Holder<'c, __Context__> for HoldHalf {
    type Output = Option<Half<__Context__>>;
    fn hold(__context__: &__Context__, _value: &'c str) {}
}
impl<'c, __Context__> IsProviderFor<HolderComponent, __Context__, (Life<'c>)>
for HoldHalf {}
///Provider `HoldHalf` for [`Holder`].
pub struct HoldHalf;
fn main() {}
