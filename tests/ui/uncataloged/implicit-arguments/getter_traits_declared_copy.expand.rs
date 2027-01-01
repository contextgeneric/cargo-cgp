#![feature(prelude_import)]
//! Getter traits that declare `Copy` for their generic returns, each beside an owned `String`.
//!
//! The bound stands on a parameter, on the trait's own type, in a `where` clause on an abstract
//! type, and on an abstract type itself. So each `[CGP-E071]` names the `String` getter alone.
//! `HasTitle` can hold one getter alone, and has no error.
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
pub trait HasKeyType {
    type Key: Copy;
}
impl<__Context__> HasKeyType for __Context__
where
    __Context__: KeyTypeProvider<__Context__>,
{
    type Key = <__Context__ as KeyTypeProvider<__Context__>>::Key;
}
///Provider trait for [`HasKeyType`]. A provider imports this trait's component key, [`KeyTypeProviderComponent`], beside it.
pub trait KeyTypeProvider<
    __Context__,
>: IsProviderFor<KeyTypeProviderComponent, __Context__, ()> {
    type Key: Copy;
}
impl<__Provider__, __Context__> KeyTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<KeyTypeProviderComponent>
        + IsProviderFor<KeyTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        KeyTypeProviderComponent,
    >>::Delegate: KeyTypeProvider<__Context__>,
{
    type Key = <<__Provider__ as DelegateComponent<
        KeyTypeProviderComponent,
    >>::Delegate as KeyTypeProvider<__Context__>>::Key;
}
mod __has_key_type {
    ///Component marker for [`HasKeyType`](super::HasKeyType).
    pub struct KeyTypeProviderComponent;
    ///The short name of the key of [`HasKeyType`](super::HasKeyType), for a `type` statement.
    pub mod key_type_provider {
        ///The short name of [`KeyTypeProviderComponent`](super::KeyTypeProviderComponent), for a `type` statement.
        pub type Key = super::KeyTypeProviderComponent;
    }
}
pub use __has_key_type::KeyTypeProviderComponent;
pub use __has_key_type::key_type_provider;
impl IsTypeComponent for key_type_provider::Key {}
impl<__Context__> KeyTypeProvider<__Context__> for UseContext
where
    __Context__: HasKeyType,
{
    type Key = <__Context__ as HasKeyType>::Key;
}
impl<__Context__> IsProviderFor<KeyTypeProviderComponent, __Context__, ()> for UseContext
where
    __Context__: HasKeyType,
{}
impl<__Context__, __Components__, __Path__> KeyTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: KeyTypeProvider<__Context__>,
{
    type Key = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as KeyTypeProvider<__Context__>>::Key;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<KeyTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<KeyTypeProviderComponent, __Context__, ()>
        + KeyTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> KeyTypeProvider<__Context__> for UseType<__Type__>
where
    __Type__: Copy,
{
    type Key = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<KeyTypeProviderComponent, __Context__, ()>
for UseType<__Type__>
where
    __Type__: Copy,
{}
impl<__Provider__, __Type__, __Context__> KeyTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Type__: Copy,
    __Provider__: TypeProvider<__Context__, KeyTypeProviderComponent, Type = __Type__>,
{
    type Key = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<KeyTypeProviderComponent, __Context__, ()> for WithProvider<__Provider__>
where
    __Type__: Copy,
    __Provider__: TypeProvider<__Context__, KeyTypeProviderComponent, Type = __Type__>,
{}
pub trait HasItem<Item: Copy> {
    fn item(&self) -> Item;
    fn item_label(&self) -> String;
}
impl<__Context__, Item: Copy> HasItem<Item> for __Context__
where
    __Context__: HasField<Symbol!("item"), Value = Item>,
    __Context__: HasField<Symbol!("item_label"), Value = String>,
{
    fn item(&self) -> Item {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("item")>),
        )
    }
    fn item_label(&self) -> String {
        copy_value(
            HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("item_label")>,
            ),
        )
    }
}
pub trait HasTitle {
    type Title: Copy;
    fn title(&self) -> Self::Title;
}
impl<__Context__, __Type__> HasTitle for __Context__
where
    __Type__: Copy,
    __Context__: HasField<Symbol!("title"), Value = __Type__>,
{
    type Title = __Type__;
    fn title(&self) -> Self::Title {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("title")>),
        )
    }
}
pub trait HasName: HasNameType
where
    <Self as HasNameType>::Name: Copy,
{
    fn name(&self) -> Option<<Self as HasNameType>::Name>;
    fn name_label(&self) -> String;
}
impl<__Context__> HasName for __Context__
where
    <Self as HasNameType>::Name: Copy,
    __Context__: HasNameType,
    __Context__: HasField<
        Symbol!("name"),
        Value = Option<<__Context__ as HasNameType>::Name>,
    >,
    __Context__: HasField<Symbol!("name_label"), Value = String>,
{
    fn name(&self) -> Option<<__Context__ as HasNameType>::Name> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
    fn name_label(&self) -> String {
        copy_value(
            HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("name_label")>,
            ),
        )
    }
}
pub trait HasKey: HasKeyType {
    fn key(&self) -> (<Self as HasKeyType>::Key, u8);
    fn key_label(&self) -> String;
}
impl<__Context__> HasKey for __Context__
where
    __Context__: HasKeyType,
    __Context__: KeyGetter<__Context__>,
{
    fn key(&self) -> (<Self as HasKeyType>::Key, u8) {
        <__Context__ as KeyGetter<__Context__>>::key(self)
    }
    fn key_label(&self) -> String {
        <__Context__ as KeyGetter<__Context__>>::key_label(self)
    }
}
///Provider trait for [`HasKey`]. A provider imports this trait's component key, [`KeyGetterComponent`], beside it.
pub trait KeyGetter<__Context__>: IsProviderFor<KeyGetterComponent, __Context__, ()>
where
    __Context__: HasKeyType,
{
    fn key(__context__: &__Context__) -> (<__Context__ as HasKeyType>::Key, u8);
    fn key_label(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> KeyGetter<__Context__> for __Provider__
where
    __Context__: HasKeyType,
    __Provider__: DelegateComponent<KeyGetterComponent>
        + IsProviderFor<KeyGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        KeyGetterComponent,
    >>::Delegate: KeyGetter<__Context__>,
{
    fn key(__context__: &__Context__) -> (<__Context__ as HasKeyType>::Key, u8) {
        <<__Provider__ as DelegateComponent<
            KeyGetterComponent,
        >>::Delegate as KeyGetter<__Context__>>::key(__context__)
    }
    fn key_label(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            KeyGetterComponent,
        >>::Delegate as KeyGetter<__Context__>>::key_label(__context__)
    }
}
///Component marker for [`HasKey`].
pub struct KeyGetterComponent;
impl<__Context__> KeyGetter<__Context__> for UseContext
where
    __Context__: HasKeyType,
    __Context__: HasKey,
{
    fn key(__context__: &__Context__) -> (<__Context__ as HasKeyType>::Key, u8) {
        <__Context__ as HasKey>::key(__context__)
    }
    fn key_label(__context__: &__Context__) -> String {
        <__Context__ as HasKey>::key_label(__context__)
    }
}
impl<__Context__> IsProviderFor<KeyGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasKeyType,
    __Context__: HasKey,
{}
impl<__Context__, __Components__, __Path__> KeyGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasKeyType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: KeyGetter<__Context__>,
{
    fn key(__context__: &__Context__) -> (<__Context__ as HasKeyType>::Key, u8) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as KeyGetter<__Context__>>::key(__context__)
    }
    fn key_label(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as KeyGetter<__Context__>>::key_label(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<KeyGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasKeyType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<KeyGetterComponent, __Context__, ()>
        + KeyGetter<__Context__>,
{}
impl<__Context__> KeyGetter<__Context__> for UseFields
where
    __Context__: HasKeyType,
    __Context__: HasField<
        Symbol!("key"),
        Value = (<__Context__ as HasKeyType>::Key, u8),
    >,
    __Context__: HasField<Symbol!("key_label"), Value = String>,
{
    fn key(__context__: &__Context__) -> (<__Context__ as HasKeyType>::Key, u8) {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("key")>,
            ),
        )
    }
    fn key_label(__context__: &__Context__) -> String {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("key_label")>,
            ),
        )
    }
}
impl<__Context__> IsProviderFor<KeyGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasKeyType,
    __Context__: HasField<
        Symbol!("key"),
        Value = (<__Context__ as HasKeyType>::Key, u8),
    >,
    __Context__: HasField<Symbol!("key_label"), Value = String>,
{}
fn main() {}
