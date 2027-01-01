#![feature(prelude_import)]
//! A bound that fails on the type that a context binds an abstract type to, at uses of the context.
//!
//! `App` binds `Item` to `Parcel`, which lacks the `Display` that `DescribeItem` and the function
//! `print_item` need. The compiler marks the definition of `Parcel` for that. The output names the
//! bound on `Parcel` at each use. It does not ask for wiring on `Parcel`, which is no context.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::Display;
use cgp::prelude::*;
pub trait HasItemType {
    type Item;
}
impl<__Context__> HasItemType for __Context__
where
    __Context__: ItemTypeProvider<__Context__>,
{
    type Item = <__Context__ as ItemTypeProvider<__Context__>>::Item;
}
///Provider trait for [`HasItemType`]. A provider imports this trait's component key, [`ItemTypeProviderComponent`], beside it.
pub trait ItemTypeProvider<
    __Context__,
>: IsProviderFor<ItemTypeProviderComponent, __Context__, ()> {
    type Item;
}
impl<__Provider__, __Context__> ItemTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ItemTypeProviderComponent>
        + IsProviderFor<ItemTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ItemTypeProviderComponent,
    >>::Delegate: ItemTypeProvider<__Context__>,
{
    type Item = <<__Provider__ as DelegateComponent<
        ItemTypeProviderComponent,
    >>::Delegate as ItemTypeProvider<__Context__>>::Item;
}
mod __has_item_type {
    ///Component marker for [`HasItemType`](super::HasItemType).
    pub struct ItemTypeProviderComponent;
    ///The short name of the key of [`HasItemType`](super::HasItemType), for a `type` statement.
    pub mod item_type_provider {
        ///The short name of [`ItemTypeProviderComponent`](super::ItemTypeProviderComponent), for a `type` statement.
        pub type Item = super::ItemTypeProviderComponent;
    }
}
pub use __has_item_type::ItemTypeProviderComponent;
pub use __has_item_type::item_type_provider;
impl IsTypeComponent for item_type_provider::Item {}
impl<__Context__> ItemTypeProvider<__Context__> for UseContext
where
    __Context__: HasItemType,
{
    type Item = <__Context__ as HasItemType>::Item;
}
impl<__Context__> IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasItemType,
{}
impl<__Context__, __Components__, __Path__> ItemTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: ItemTypeProvider<__Context__>,
{
    type Item = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as ItemTypeProvider<__Context__>>::Item;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
        + ItemTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> ItemTypeProvider<__Context__> for UseType<__Type__> {
    type Item = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> ItemTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, ItemTypeProviderComponent, Type = __Type__>,
{
    type Item = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, ItemTypeProviderComponent, Type = __Type__>,
{}
pub trait CanDescribe {
    fn describe(&self) -> String;
}
impl<__Context__> CanDescribe for __Context__
where
    __Context__: Describer<__Context__>,
{
    fn describe(&self) -> String {
        <__Context__ as Describer<__Context__>>::describe(self)
    }
}
///Provider trait for [`CanDescribe`]. A provider imports this trait's component key, [`DescriberComponent`], beside it.
pub trait Describer<__Context__>: IsProviderFor<DescriberComponent, __Context__, ()> {
    fn describe(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Describer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<DescriberComponent>
        + IsProviderFor<DescriberComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        DescriberComponent,
    >>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            DescriberComponent,
        >>::Delegate as Describer<__Context__>>::describe(__context__)
    }
}
///Component marker for [`CanDescribe`].
pub struct DescriberComponent;
impl<__Context__> Describer<__Context__> for UseContext
where
    __Context__: CanDescribe,
{
    fn describe(__context__: &__Context__) -> String {
        <__Context__ as CanDescribe>::describe(__context__)
    }
}
impl<__Context__> IsProviderFor<DescriberComponent, __Context__, ()> for UseContext
where
    __Context__: CanDescribe,
{}
impl<__Context__, __Components__, __Path__> Describer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Describer<__Context__>>::describe(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<DescriberComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<DescriberComponent, __Context__, ()>
        + Describer<__Context__>,
{}
impl<__Context__> Describer<__Context__> for DescribeItem
where
    <__Context__ as HasItemType>::Item: Display,
    __Context__: HasField<Symbol!("item"), Value = <__Context__ as HasItemType>::Item>,
    __Context__: HasItemType,
{
    fn describe(__context__: &__Context__) -> String {
        let item: &<__Context__ as HasItemType>::Item = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("item")>,
        );
        item.to_string()
    }
}
impl<__Context__> IsProviderFor<DescriberComponent, __Context__, ()> for DescribeItem
where
    <__Context__ as HasItemType>::Item: Display,
    __Context__: HasField<Symbol!("item"), Value = <__Context__ as HasItemType>::Item>,
    __Context__: HasItemType,
{}
///Provider `DescribeItem` for [`Describer`].
pub struct DescribeItem;
///The trait for the `print_item` operation.
pub trait PrintItem: HasItemType {
    ///The `print_item` operation.
    fn print_item(&self);
}
impl<__Context__> PrintItem for __Context__
where
    <Self as HasItemType>::Item: Display,
    Self: HasField<Symbol!("item"), Value = <Self as HasItemType>::Item>,
    Self: HasItemType,
{
    fn print_item(&self) {
        let item: &<Self as HasItemType>::Item = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("item")>,
        );
        {
            ::std::io::_print(format_args!("{0}\n", item));
        };
    }
}
pub struct Parcel;
pub struct App {
    pub item: Parcel,
}
impl HasField<Symbol!("item")> for App {
    type Value = Parcel;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("item")>,
    ) -> &Self::Value {
        &self.item
    }
}
impl HasFieldMut<Symbol!("item")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("item")>,
    ) -> &mut Self::Value {
        &mut self.item
    }
}
impl DelegateComponent<ItemTypeProviderComponent> for App {
    type Delegate = UseType<Parcel>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ItemTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<Parcel>: IsProviderFor<ItemTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<DescriberComponent> for App {
    type Delegate = DescribeItem;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DescriberComponent, __Context__, __Params__> for App
where
    DescribeItem: IsProviderFor<DescriberComponent, __Context__, __Params__>,
{}
pub struct Server {
    pub app: App,
}
pub fn describe_all<Context: CanDescribe>(context: &Context) -> String {
    context.describe()
}
pub fn by_variable(app: &App) -> String {
    describe_all(app)
}
pub fn by_method(server: &Server) {
    server.app.print_item();
}
fn main() {}
