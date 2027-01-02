#![feature(prelude_import)]
//! Owned getters under a renamed `#[cgp_auto_getter]`, and several in one `#[cgp_getter]`
//! component.
//!
//! The tool finds a getter by its `copy_value` call and not by the macro's name, so the renamed
//! macro gets its `[CGP-E071]`. The component's error lists `first` and `last`, and leaves out
//! `age`, which is `Copy`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::{cgp_auto_getter as fields, *};
pub trait HasName {
    fn name(&self) -> String;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub trait HasNames {
    fn first(&self) -> String;
    fn age(&self) -> u8;
    fn last(&self) -> Option<String>;
}
impl<__Context__> HasNames for __Context__
where
    __Context__: NamesGetter<__Context__>,
{
    fn first(&self) -> String {
        <__Context__ as NamesGetter<__Context__>>::first(self)
    }
    fn age(&self) -> u8 {
        <__Context__ as NamesGetter<__Context__>>::age(self)
    }
    fn last(&self) -> Option<String> {
        <__Context__ as NamesGetter<__Context__>>::last(self)
    }
}
///Provider trait for [`HasNames`]. A provider imports this trait's component key, [`NamesGetterComponent`], beside it.
pub trait NamesGetter<
    __Context__,
>: IsProviderFor<NamesGetterComponent, __Context__, ()> {
    fn first(__context__: &__Context__) -> String;
    fn age(__context__: &__Context__) -> u8;
    fn last(__context__: &__Context__) -> Option<String>;
}
impl<__Provider__, __Context__> NamesGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NamesGetterComponent>
        + IsProviderFor<NamesGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NamesGetterComponent,
    >>::Delegate: NamesGetter<__Context__>,
{
    fn first(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            NamesGetterComponent,
        >>::Delegate as NamesGetter<__Context__>>::first(__context__)
    }
    fn age(__context__: &__Context__) -> u8 {
        <<__Provider__ as DelegateComponent<
            NamesGetterComponent,
        >>::Delegate as NamesGetter<__Context__>>::age(__context__)
    }
    fn last(__context__: &__Context__) -> Option<String> {
        <<__Provider__ as DelegateComponent<
            NamesGetterComponent,
        >>::Delegate as NamesGetter<__Context__>>::last(__context__)
    }
}
///Component marker for [`HasNames`].
pub struct NamesGetterComponent;
impl<__Context__> NamesGetter<__Context__> for UseContext
where
    __Context__: HasNames,
{
    fn first(__context__: &__Context__) -> String {
        <__Context__ as HasNames>::first(__context__)
    }
    fn age(__context__: &__Context__) -> u8 {
        <__Context__ as HasNames>::age(__context__)
    }
    fn last(__context__: &__Context__) -> Option<String> {
        <__Context__ as HasNames>::last(__context__)
    }
}
impl<__Context__> IsProviderFor<NamesGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasNames,
{}
impl<__Context__, __Components__, __Path__> NamesGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: NamesGetter<__Context__>,
{
    fn first(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as NamesGetter<__Context__>>::first(__context__)
    }
    fn age(__context__: &__Context__) -> u8 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as NamesGetter<__Context__>>::age(__context__)
    }
    fn last(__context__: &__Context__) -> Option<String> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as NamesGetter<__Context__>>::last(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NamesGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NamesGetterComponent, __Context__, ()>
        + NamesGetter<__Context__>,
{}
impl<__Context__> NamesGetter<__Context__> for UseFields
where
    __Context__: HasField<Symbol!("first"), Value = String>,
    __Context__: HasField<Symbol!("age"), Value = u8>,
    __Context__: HasField<Symbol!("last"), Value = Option<String>>,
{
    fn first(__context__: &__Context__) -> String {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("first")>,
            ),
        )
    }
    fn age(__context__: &__Context__) -> u8 {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("age")>,
            ),
        )
    }
    fn last(__context__: &__Context__) -> Option<String> {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("last")>,
            ),
        )
    }
}
impl<__Context__> IsProviderFor<NamesGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasField<Symbol!("first"), Value = String>,
    __Context__: HasField<Symbol!("age"), Value = u8>,
    __Context__: HasField<Symbol!("last"), Value = Option<String>>,
{}
fn main() {}
