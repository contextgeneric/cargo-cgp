#![feature(prelude_import)]
//! A provider for the concrete context `App` passes on a `Label` of its type parameter `Item`, an
//! argument of the component. A plain `open Label` in its `#[use_type]` would open the type of
//! `App`, so the `help` of `[CGP-E073]` must open it with an `in Item`.
//!
//! CGP error class: module type use (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-uses.md).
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
mod shape_types {
    use super::HasNameType;
    #[doc(hidden)]
    pub mod shape_types_types {
        #[allow(unused_imports)]
        use super::*;
        pub enum Label<Name> {
            Named(Name),
            Blank,
        }
        pub struct Shape<Name> {
            pub label: shape_types_types::Label<Name>,
        }
    }
    pub type Label<Context> = shape_types_types::Label<<Context as HasNameType>::Name>;
    pub type Shape<Context> = shape_types_types::Shape<<Context as HasNameType>::Name>;
    ///The trait for the `shape_types` module.
    pub trait HasShapeTypes: HasNameType {
        ///The `Label` type.
        type Label;
        ///The `Shape` type.
        type Shape;
    }
    impl<__Context__> HasShapeTypes for __Context__
    where
        Self: HasNameType,
    {
        ///The `Label` type.
        type Label = Label<Self>;
        ///The `Shape` type.
        type Shape = Shape<Self>;
    }
}
pub use shape_types::*;
///The trait for the `is_blank` operation.
pub trait IsBlank: HasShapeTypes {
    ///The `is_blank` operation.
    fn is_blank(&self, label: <Self as HasShapeTypes>::Label) -> bool;
}
impl<__Context__> IsBlank for __Context__
where
    Self: HasShapeTypes<Label = Label<Self>>,
{
    fn is_blank(&self, label: <Self as HasShapeTypes>::Label) -> bool {
        match label {
            Label::<Self>::Blank => true,
            Label::<Self>::Named(_) => false,
        }
    }
}
pub struct App;
pub trait CanCheckItem<Item: HasNameType> {
    fn check_item(&self, item: &Item, shape: Shape<Item>) -> bool;
}
impl<__Context__, Item: HasNameType> CanCheckItem<Item> for __Context__
where
    __Context__: ItemChecker<__Context__, Item>,
{
    fn check_item(&self, item: &Item, shape: Shape<Item>) -> bool {
        <__Context__ as ItemChecker<__Context__, Item>>::check_item(self, item, shape)
    }
}
///Provider trait for [`CanCheckItem`]. A provider imports this trait's component key, [`ItemCheckerComponent`], beside it.
pub trait ItemChecker<
    __Context__,
    Item: HasNameType,
>: IsProviderFor<ItemCheckerComponent, __Context__, (Item)> {
    fn check_item(__context__: &__Context__, item: &Item, shape: Shape<Item>) -> bool;
}
impl<__Provider__, __Context__, Item: HasNameType> ItemChecker<__Context__, Item>
for __Provider__
where
    __Provider__: DelegateComponent<ItemCheckerComponent>
        + IsProviderFor<ItemCheckerComponent, __Context__, (Item)>,
    <__Provider__ as DelegateComponent<
        ItemCheckerComponent,
    >>::Delegate: ItemChecker<__Context__, Item>,
{
    fn check_item(__context__: &__Context__, item: &Item, shape: Shape<Item>) -> bool {
        <<__Provider__ as DelegateComponent<
            ItemCheckerComponent,
        >>::Delegate as ItemChecker<
            __Context__,
            Item,
        >>::check_item(__context__, item, shape)
    }
}
///Component marker for [`CanCheckItem`].
pub struct ItemCheckerComponent;
impl<__Context__, Item: HasNameType> ItemChecker<__Context__, Item> for UseContext
where
    __Context__: CanCheckItem<Item>,
{
    fn check_item(__context__: &__Context__, item: &Item, shape: Shape<Item>) -> bool {
        <__Context__ as CanCheckItem<Item>>::check_item(__context__, item, shape)
    }
}
impl<
    __Context__,
    Item: HasNameType,
> IsProviderFor<ItemCheckerComponent, __Context__, (Item)> for UseContext
where
    __Context__: CanCheckItem<Item>,
{}
impl<
    __Context__,
    Item: HasNameType,
    __Components__,
    __Path__,
> ItemChecker<__Context__, Item> for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: ItemChecker<__Context__, Item>,
{
    fn check_item(__context__: &__Context__, item: &Item, shape: Shape<Item>) -> bool {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Item)>>::Output,
        >>::Delegate as ItemChecker<
            __Context__,
            Item,
        >>::check_item(__context__, item, shape)
    }
}
impl<
    __Context__,
    Item: HasNameType,
    __Components__,
    __Path__,
> IsProviderFor<ItemCheckerComponent, __Context__, (Item)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: IsProviderFor<ItemCheckerComponent, __Context__, (Item)>
        + ItemChecker<__Context__, Item>,
{}
impl<Item: HasNameType + IsBlank> ItemChecker<App, Item> for CheckForApp {
    fn check_item(__context__: &App, item: &Item, shape: Shape<Item>) -> bool {
        item.is_blank(shape.label)
    }
}
impl<Item: HasNameType + IsBlank> IsProviderFor<ItemCheckerComponent, App, (Item)>
for CheckForApp {}
///Provider `CheckForApp` for [`ItemChecker`].
pub struct CheckForApp;
fn main() {}
