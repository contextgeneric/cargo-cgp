#![feature(prelude_import)]
//! Getter traits whose owned returns are an abstract type, a type parameter, the trait's own type,
//! and a type with the trait's lifetime.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires `Copy`. The
//! `[CGP-E071]` says that the first three may not be `Copy`, and its help offers a reference or the
//! bound to declare. A `Cow` is never `Copy`, so its help offers a reference alone.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasNameType {
    type Name;
}
impl<__Context__> HasNameType for __Context__
where
    __Context__: NameTypeProvider<__Context__>,
{
    type Name = <__Context__ as NameTypeProvider<__Context__>>::Name;
}
///Provider trait for [`HasNameType`]. A provider imports this trait's component key, [`NameTypeProviderComponent`], beside it.
pub trait NameTypeProvider<
    __Context__,
>: IsProviderFor<NameTypeProviderComponent, __Context__, ()> {
    type Name;
}
impl<__Provider__, __Context__> NameTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NameTypeProviderComponent>
        + IsProviderFor<NameTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NameTypeProviderComponent,
    >>::Delegate: NameTypeProvider<__Context__>,
{
    type Name = <<__Provider__ as DelegateComponent<
        NameTypeProviderComponent,
    >>::Delegate as NameTypeProvider<__Context__>>::Name;
}
mod __has_name_type {
    ///Component marker for [`HasNameType`](super::HasNameType).
    pub struct NameTypeProviderComponent;
    ///The short name of the key of [`HasNameType`](super::HasNameType), for a `type` statement.
    pub mod name_type_provider {
        ///The short name of [`NameTypeProviderComponent`](super::NameTypeProviderComponent), for a `type` statement.
        pub type Name = super::NameTypeProviderComponent;
    }
}
pub use __has_name_type::NameTypeProviderComponent;
pub use __has_name_type::name_type_provider;
impl IsTypeComponent for name_type_provider::Name {}
impl<__Context__> NameTypeProvider<__Context__> for UseContext
where
    __Context__: HasNameType,
{
    type Name = <__Context__ as HasNameType>::Name;
}
impl<__Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasNameType,
{}
impl<__Context__, __Components__, __Path__> NameTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: NameTypeProvider<__Context__>,
{
    type Name = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as NameTypeProvider<__Context__>>::Name;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NameTypeProviderComponent, __Context__, ()>
        + NameTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> NameTypeProvider<__Context__> for UseType<__Type__> {
    type Name = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> NameTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = __Type__>,
{
    type Name = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, NameTypeProviderComponent, Type = __Type__>,
{}
pub trait HasName: HasNameType {
    fn name(&self) -> <Self as HasNameType>::Name;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasNameType,
    __Context__: HasField<Symbol!("name"), Value = <__Context__ as HasNameType>::Name>,
{
    fn name(&self) -> <__Context__ as HasNameType>::Name {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub trait HasItem<Item> {
    fn item(&self) -> Item;
}
impl<__Context__, Item> HasItem<Item> for __Context__
where
    __Context__: HasField<Symbol!("item"), Value = Item>,
{
    fn item(&self) -> Item {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("item")>),
        )
    }
}
pub trait HasTitle {
    type Title;
    fn title(&self) -> Self::Title;
}
impl<__Context__, __Type__> HasTitle for __Context__
where
    __Context__: HasField<Symbol!("title"), Value = __Type__>,
{
    type Title = __Type__;
    fn title(&self) -> Self::Title {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("title")>),
        )
    }
}
pub trait HasText<'a> {
    fn text(&self) -> Cow<'a, str>;
}
impl<'a, __Context__> HasText<'a> for __Context__
where
    __Context__: HasField<Symbol!("text"), Value = Cow<'a, str>>,
{
    fn text(&self) -> Cow<'a, str> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("text")>),
        )
    }
}
use std::borrow::Cow;
fn main() {}
