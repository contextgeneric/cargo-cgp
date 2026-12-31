#![feature(prelude_import)]
//! Providers that do not declare a requirement and write its type by the whole path, beside other
//! mistakes of the same kinds.
//!
//! `PickCasually` writes a type of another trait of the same name. `PickByName` has a method with a
//! bound of its own, and `PickNamed` a type that needs `HasName` of the context as well. None of
//! these three goes away with the declaration that the `[CGP-E036]` names, so rustc's errors on
//! them stay, on the generated `__Context__`. The errors on the type of the requirement alone are
//! dropped.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod polite {
    pub trait HasPart {
        type Part;
    }
}
pub mod casual {
    pub trait HasPart {
        type Part;
    }
}
pub trait HasName {
    fn name(&self) -> String;
}
pub struct Named<T: HasName>(pub T);
pub trait CanPick: polite::HasPart {
    fn pick(&self) -> Option<<Self as polite::HasPart>::Part>;
}
impl<__Context__> CanPick for __Context__
where
    __Context__: polite::HasPart,
    __Context__: Picker<__Context__>,
{
    fn pick(&self) -> Option<<Self as polite::HasPart>::Part> {
        <__Context__ as Picker<__Context__>>::pick(self)
    }
}
///Provider trait for [`CanPick`]. A provider imports this trait's component key, [`PickerComponent`], beside it.
pub trait Picker<__Context__>: IsProviderFor<PickerComponent, __Context__, ()>
where
    __Context__: polite::HasPart,
{
    fn pick(__context__: &__Context__) -> Option<<__Context__ as polite::HasPart>::Part>;
}
impl<__Provider__, __Context__> Picker<__Context__> for __Provider__
where
    __Context__: polite::HasPart,
    __Provider__: DelegateComponent<PickerComponent>
        + IsProviderFor<PickerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<PickerComponent>>::Delegate: Picker<__Context__>,
{
    fn pick(
        __context__: &__Context__,
    ) -> Option<<__Context__ as polite::HasPart>::Part> {
        <<__Provider__ as DelegateComponent<
            PickerComponent,
        >>::Delegate as Picker<__Context__>>::pick(__context__)
    }
}
///Component marker for [`CanPick`].
pub struct PickerComponent;
impl<__Context__> Picker<__Context__> for UseContext
where
    __Context__: polite::HasPart,
    __Context__: CanPick,
{
    fn pick(
        __context__: &__Context__,
    ) -> Option<<__Context__ as polite::HasPart>::Part> {
        <__Context__ as CanPick>::pick(__context__)
    }
}
impl<__Context__> IsProviderFor<PickerComponent, __Context__, ()> for UseContext
where
    __Context__: polite::HasPart,
    __Context__: CanPick,
{}
impl<__Context__, __Components__, __Path__> Picker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: polite::HasPart,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Picker<__Context__>,
{
    fn pick(
        __context__: &__Context__,
    ) -> Option<<__Context__ as polite::HasPart>::Part> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Picker<__Context__>>::pick(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PickerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: polite::HasPart,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PickerComponent, __Context__, ()> + Picker<__Context__>,
{}
impl<__Context__> Picker<__Context__> for PickCasually {
    fn pick(
        __context__: &__Context__,
    ) -> Option<<__Context__ as polite::HasPart>::Part> {
        let part: Option<<__Context__ as casual::HasPart>::Part> = None;
        None
    }
}
impl<__Context__> IsProviderFor<PickerComponent, __Context__, ()> for PickCasually {}
///Provider `PickCasually` for [`Picker`].
pub struct PickCasually;
impl<__Context__> Picker<__Context__> for PickByName {
    fn pick(__context__: &__Context__) -> Option<<__Context__ as polite::HasPart>::Part>
    where
        __Context__: HasName,
    {
        None
    }
}
impl<__Context__> IsProviderFor<PickerComponent, __Context__, ()> for PickByName {}
///Provider `PickByName` for [`Picker`].
pub struct PickByName;
impl<__Context__> Picker<__Context__> for PickNamed {
    fn pick(
        __context__: &__Context__,
    ) -> Option<<__Context__ as polite::HasPart>::Part> {
        let named: Option<
            (Named<__Context__>, <__Context__ as polite::HasPart>::Part),
        > = None;
        None
    }
}
impl<__Context__> IsProviderFor<PickerComponent, __Context__, ()> for PickNamed {}
///Provider `PickNamed` for [`Picker`].
pub struct PickNamed;
fn main() {}
