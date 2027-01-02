#![feature(prelude_import)]
//! `#[cgp_getter]` components whose owned returns depend on a parameter, on the trait's own type,
//! or on an abstract type, and two with other receivers.
//!
//! The macro copies each return in the impls of its providers, which rustc reports at the
//! attribute. Each `[CGP-E071]` names the getter with the parameters of the program's trait. For a
//! return that a bound can make `Copy`, the help also says where to declare the bound.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasRequestType {
    type Request;
}
impl<__Context__> HasRequestType for __Context__
where
    __Context__: RequestTypeProvider<__Context__>,
{
    type Request = <__Context__ as RequestTypeProvider<__Context__>>::Request;
}
///Provider trait for [`HasRequestType`]. A provider imports this trait's component key, [`RequestTypeProviderComponent`], beside it.
pub trait RequestTypeProvider<
    __Context__,
>: IsProviderFor<RequestTypeProviderComponent, __Context__, ()> {
    type Request;
}
impl<__Provider__, __Context__> RequestTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RequestTypeProviderComponent>
        + IsProviderFor<RequestTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        RequestTypeProviderComponent,
    >>::Delegate: RequestTypeProvider<__Context__>,
{
    type Request = <<__Provider__ as DelegateComponent<
        RequestTypeProviderComponent,
    >>::Delegate as RequestTypeProvider<__Context__>>::Request;
}
mod __has_request_type {
    ///Component marker for [`HasRequestType`](super::HasRequestType).
    pub struct RequestTypeProviderComponent;
    ///The short name of the key of [`HasRequestType`](super::HasRequestType), for a `type` statement.
    pub mod request_type_provider {
        ///The short name of [`RequestTypeProviderComponent`](super::RequestTypeProviderComponent), for a `type` statement.
        pub type Request = super::RequestTypeProviderComponent;
    }
}
pub use __has_request_type::RequestTypeProviderComponent;
pub use __has_request_type::request_type_provider;
impl IsTypeComponent for request_type_provider::Request {}
impl<__Context__> RequestTypeProvider<__Context__> for UseContext
where
    __Context__: HasRequestType,
{
    type Request = <__Context__ as HasRequestType>::Request;
}
impl<__Context__> IsProviderFor<RequestTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasRequestType,
{}
impl<__Context__, __Components__, __Path__> RequestTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: RequestTypeProvider<__Context__>,
{
    type Request = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as RequestTypeProvider<__Context__>>::Request;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RequestTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RequestTypeProviderComponent, __Context__, ()>
        + RequestTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> RequestTypeProvider<__Context__> for UseType<__Type__> {
    type Request = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<RequestTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> RequestTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        RequestTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Request = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<RequestTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        RequestTypeProviderComponent,
        Type = __Type__,
    >,
{}
pub struct Tag;
pub trait HasItem<Item> {
    fn item(&self) -> Item;
}
impl<__Context__, Item> HasItem<Item> for __Context__
where
    __Context__: ItemGetter<__Context__, Item>,
{
    fn item(&self) -> Item {
        <__Context__ as ItemGetter<__Context__, Item>>::item(self)
    }
}
///Provider trait for [`HasItem`]. A provider imports this trait's component key, [`ItemGetterComponent`], beside it.
pub trait ItemGetter<
    __Context__,
    Item,
>: IsProviderFor<ItemGetterComponent, __Context__, (Item)> {
    fn item(__context__: &__Context__) -> Item;
}
impl<__Provider__, __Context__, Item> ItemGetter<__Context__, Item> for __Provider__
where
    __Provider__: DelegateComponent<ItemGetterComponent>
        + IsProviderFor<ItemGetterComponent, __Context__, (Item)>,
    <__Provider__ as DelegateComponent<
        ItemGetterComponent,
    >>::Delegate: ItemGetter<__Context__, Item>,
{
    fn item(__context__: &__Context__) -> Item {
        <<__Provider__ as DelegateComponent<
            ItemGetterComponent,
        >>::Delegate as ItemGetter<__Context__, Item>>::item(__context__)
    }
}
///Component marker for [`HasItem`].
pub struct ItemGetterComponent;
impl<__Context__, Item> ItemGetter<__Context__, Item> for UseContext
where
    __Context__: HasItem<Item>,
{
    fn item(__context__: &__Context__) -> Item {
        <__Context__ as HasItem<Item>>::item(__context__)
    }
}
impl<__Context__, Item> IsProviderFor<ItemGetterComponent, __Context__, (Item)>
for UseContext
where
    __Context__: HasItem<Item>,
{}
impl<__Context__, Item, __Components__, __Path__> ItemGetter<__Context__, Item>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: ItemGetter<__Context__, Item>,
{
    fn item(__context__: &__Context__) -> Item {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Item)>>::Output,
        >>::Delegate as ItemGetter<__Context__, Item>>::item(__context__)
    }
}
impl<
    __Context__,
    Item,
    __Components__,
    __Path__,
> IsProviderFor<ItemGetterComponent, __Context__, (Item)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: IsProviderFor<ItemGetterComponent, __Context__, (Item)>
        + ItemGetter<__Context__, Item>,
{}
impl<__Context__, Item> ItemGetter<__Context__, Item> for UseFields
where
    __Context__: HasField<Symbol!("item"), Value = Item>,
{
    fn item(__context__: &__Context__) -> Item {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("item")>,
            ),
        )
    }
}
impl<__Context__, Item> IsProviderFor<ItemGetterComponent, __Context__, (Item)>
for UseFields
where
    __Context__: HasField<Symbol!("item"), Value = Item>,
{}
impl<__Context__, Item, __Tag__> ItemGetter<__Context__, Item> for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = Item>,
{
    fn item(__context__: &__Context__) -> Item {
        copy_value(
            HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
        )
    }
}
impl<__Context__, Item, __Tag__> IsProviderFor<ItemGetterComponent, __Context__, (Item)>
for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = Item>,
{}
impl<__Context__, Item, __Provider__> ItemGetter<__Context__, Item>
for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, ItemGetterComponent, Value = Item>,
{
    fn item(__context__: &__Context__) -> Item {
        copy_value(
            __Provider__::get_field(
                __context__,
                ::core::marker::PhantomData::<ItemGetterComponent>,
            ),
        )
    }
}
impl<
    __Context__,
    Item,
    __Provider__,
> IsProviderFor<ItemGetterComponent, __Context__, (Item)> for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, ItemGetterComponent, Value = Item>,
{}
pub trait HasTitle {
    type Title: Clone;
    fn title(&self) -> Self::Title;
}
impl<__Context__> HasTitle for __Context__
where
    __Context__: TitleGetter<__Context__>,
{
    type Title = <__Context__ as TitleGetter<__Context__>>::Title;
    fn title(&self) -> Self::Title {
        <__Context__ as TitleGetter<__Context__>>::title(self)
    }
}
///Provider trait for [`HasTitle`]. A provider imports this trait's component key, [`TitleGetterComponent`], beside it.
pub trait TitleGetter<
    __Context__,
>: IsProviderFor<TitleGetterComponent, __Context__, ()> {
    type Title: Clone;
    fn title(__context__: &__Context__) -> Self::Title;
}
impl<__Provider__, __Context__> TitleGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<TitleGetterComponent>
        + IsProviderFor<TitleGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        TitleGetterComponent,
    >>::Delegate: TitleGetter<__Context__>,
{
    type Title = <<__Provider__ as DelegateComponent<
        TitleGetterComponent,
    >>::Delegate as TitleGetter<__Context__>>::Title;
    fn title(__context__: &__Context__) -> Self::Title {
        <<__Provider__ as DelegateComponent<
            TitleGetterComponent,
        >>::Delegate as TitleGetter<__Context__>>::title(__context__)
    }
}
///Component marker for [`HasTitle`].
pub struct TitleGetterComponent;
impl<__Context__> TitleGetter<__Context__> for UseContext
where
    __Context__: HasTitle,
{
    type Title = <__Context__ as HasTitle>::Title;
    fn title(__context__: &__Context__) -> Self::Title {
        <__Context__ as HasTitle>::title(__context__)
    }
}
impl<__Context__> IsProviderFor<TitleGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasTitle,
{}
impl<__Context__, __Components__, __Path__> TitleGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: TitleGetter<__Context__>,
{
    type Title = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as TitleGetter<__Context__>>::Title;
    fn title(__context__: &__Context__) -> Self::Title {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as TitleGetter<__Context__>>::title(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TitleGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<TitleGetterComponent, __Context__, ()>
        + TitleGetter<__Context__>,
{}
impl<__Context__, __Type__> TitleGetter<__Context__> for UseFields
where
    __Type__: Clone,
    __Context__: HasField<Symbol!("title"), Value = __Type__>,
{
    type Title = __Type__;
    fn title(__context__: &__Context__) -> Self::Title {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("title")>,
            ),
        )
    }
}
impl<__Context__, __Type__> IsProviderFor<TitleGetterComponent, __Context__, ()>
for UseFields
where
    __Type__: Clone,
    __Context__: HasField<Symbol!("title"), Value = __Type__>,
{}
impl<__Context__, __Type__, __Tag__> TitleGetter<__Context__> for UseField<__Tag__>
where
    __Type__: Clone,
    __Context__: HasField<__Tag__, Value = __Type__>,
{
    type Title = __Type__;
    fn title(__context__: &__Context__) -> Self::Title {
        copy_value(
            HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
        )
    }
}
impl<__Context__, __Type__, __Tag__> IsProviderFor<TitleGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Type__: Clone,
    __Context__: HasField<__Tag__, Value = __Type__>,
{}
impl<__Context__, __Type__, __Provider__> TitleGetter<__Context__>
for WithProvider<__Provider__>
where
    __Type__: Clone,
    __Provider__: FieldGetter<__Context__, TitleGetterComponent, Value = __Type__>,
{
    type Title = __Type__;
    fn title(__context__: &__Context__) -> Self::Title {
        copy_value(
            __Provider__::get_field(
                __context__,
                ::core::marker::PhantomData::<TitleGetterComponent>,
            ),
        )
    }
}
impl<
    __Context__,
    __Type__,
    __Provider__,
> IsProviderFor<TitleGetterComponent, __Context__, ()> for WithProvider<__Provider__>
where
    __Type__: Clone,
    __Provider__: FieldGetter<__Context__, TitleGetterComponent, Value = __Type__>,
{}
pub trait HasRequest: HasRequestType {
    fn request(&mut self) -> <Self as HasRequestType>::Request;
}
impl<__Context__> HasRequest for __Context__
where
    __Context__: HasRequestType,
    __Context__: RequestGetter<__Context__>,
{
    fn request(&mut self) -> <Self as HasRequestType>::Request {
        <__Context__ as RequestGetter<__Context__>>::request(self)
    }
}
///Provider trait for [`HasRequest`]. A provider imports this trait's component key, [`RequestGetterComponent`], beside it.
pub trait RequestGetter<
    __Context__,
>: IsProviderFor<RequestGetterComponent, __Context__, ()>
where
    __Context__: HasRequestType,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request;
}
impl<__Provider__, __Context__> RequestGetter<__Context__> for __Provider__
where
    __Context__: HasRequestType,
    __Provider__: DelegateComponent<RequestGetterComponent>
        + IsProviderFor<RequestGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        RequestGetterComponent,
    >>::Delegate: RequestGetter<__Context__>,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request {
        <<__Provider__ as DelegateComponent<
            RequestGetterComponent,
        >>::Delegate as RequestGetter<__Context__>>::request(__context__)
    }
}
///Component marker for [`HasRequest`].
pub struct RequestGetterComponent;
impl<__Context__> RequestGetter<__Context__> for UseContext
where
    __Context__: HasRequestType,
    __Context__: HasRequest,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request {
        <__Context__ as HasRequest>::request(__context__)
    }
}
impl<__Context__> IsProviderFor<RequestGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasRequestType,
    __Context__: HasRequest,
{}
impl<__Context__, __Components__, __Path__> RequestGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasRequestType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: RequestGetter<__Context__>,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as RequestGetter<__Context__>>::request(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RequestGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasRequestType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RequestGetterComponent, __Context__, ()>
        + RequestGetter<__Context__>,
{}
impl<__Context__> RequestGetter<__Context__> for UseFields
where
    __Context__: HasRequestType,
    __Context__: HasFieldMut<
        Symbol!("request"),
        Value = <__Context__ as HasRequestType>::Request,
    >,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request {
        copy_value(
            HasFieldMut::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<Symbol!("request")>,
            ),
        )
    }
}
impl<__Context__> IsProviderFor<RequestGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasRequestType,
    __Context__: HasFieldMut<
        Symbol!("request"),
        Value = <__Context__ as HasRequestType>::Request,
    >,
{}
impl<__Context__, __Tag__> RequestGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasRequestType,
    __Context__: HasFieldMut<__Tag__, Value = <__Context__ as HasRequestType>::Request>,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request {
        copy_value(
            HasFieldMut::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<__Tag__>,
            ),
        )
    }
}
impl<__Context__, __Tag__> IsProviderFor<RequestGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Context__: HasRequestType,
    __Context__: HasFieldMut<__Tag__, Value = <__Context__ as HasRequestType>::Request>,
{}
impl<__Context__, __Provider__> RequestGetter<__Context__> for WithProvider<__Provider__>
where
    __Context__: HasRequestType,
    __Provider__: MutFieldGetter<
        __Context__,
        RequestGetterComponent,
        Value = <__Context__ as HasRequestType>::Request,
    >,
{
    fn request(
        __context__: &mut __Context__,
    ) -> <__Context__ as HasRequestType>::Request {
        copy_value(
            __Provider__::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<RequestGetterComponent>,
            ),
        )
    }
}
impl<__Context__, __Provider__> IsProviderFor<RequestGetterComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Context__: HasRequestType,
    __Provider__: MutFieldGetter<
        __Context__,
        RequestGetterComponent,
        Value = <__Context__ as HasRequestType>::Request,
    >,
{}
pub trait HasBuffer {
    fn buffer(&mut self) -> Vec<u8>;
}
impl<__Context__> HasBuffer for __Context__
where
    __Context__: BufferGetter<__Context__>,
{
    fn buffer(&mut self) -> Vec<u8> {
        <__Context__ as BufferGetter<__Context__>>::buffer(self)
    }
}
///Provider trait for [`HasBuffer`]. A provider imports this trait's component key, [`BufferGetterComponent`], beside it.
pub trait BufferGetter<
    __Context__,
>: IsProviderFor<BufferGetterComponent, __Context__, ()> {
    fn buffer(__context__: &mut __Context__) -> Vec<u8>;
}
impl<__Provider__, __Context__> BufferGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<BufferGetterComponent>
        + IsProviderFor<BufferGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BufferGetterComponent,
    >>::Delegate: BufferGetter<__Context__>,
{
    fn buffer(__context__: &mut __Context__) -> Vec<u8> {
        <<__Provider__ as DelegateComponent<
            BufferGetterComponent,
        >>::Delegate as BufferGetter<__Context__>>::buffer(__context__)
    }
}
///Component marker for [`HasBuffer`].
pub struct BufferGetterComponent;
impl<__Context__> BufferGetter<__Context__> for UseContext
where
    __Context__: HasBuffer,
{
    fn buffer(__context__: &mut __Context__) -> Vec<u8> {
        <__Context__ as HasBuffer>::buffer(__context__)
    }
}
impl<__Context__> IsProviderFor<BufferGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasBuffer,
{}
impl<__Context__, __Components__, __Path__> BufferGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BufferGetter<__Context__>,
{
    fn buffer(__context__: &mut __Context__) -> Vec<u8> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BufferGetter<__Context__>>::buffer(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BufferGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BufferGetterComponent, __Context__, ()>
        + BufferGetter<__Context__>,
{}
impl<__Context__> BufferGetter<__Context__> for UseFields
where
    __Context__: HasFieldMut<Symbol!("buffer"), Value = Vec<u8>>,
{
    fn buffer(__context__: &mut __Context__) -> Vec<u8> {
        copy_value(
            HasFieldMut::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<Symbol!("buffer")>,
            ),
        )
    }
}
impl<__Context__> IsProviderFor<BufferGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasFieldMut<Symbol!("buffer"), Value = Vec<u8>>,
{}
impl<__Context__, __Tag__> BufferGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasFieldMut<__Tag__, Value = Vec<u8>>,
{
    fn buffer(__context__: &mut __Context__) -> Vec<u8> {
        copy_value(
            HasFieldMut::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<__Tag__>,
            ),
        )
    }
}
impl<__Context__, __Tag__> IsProviderFor<BufferGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Context__: HasFieldMut<__Tag__, Value = Vec<u8>>,
{}
impl<__Context__, __Provider__> BufferGetter<__Context__> for WithProvider<__Provider__>
where
    __Provider__: MutFieldGetter<__Context__, BufferGetterComponent, Value = Vec<u8>>,
{
    fn buffer(__context__: &mut __Context__) -> Vec<u8> {
        copy_value(
            __Provider__::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<BufferGetterComponent>,
            ),
        )
    }
}
impl<__Context__, __Provider__> IsProviderFor<BufferGetterComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: MutFieldGetter<__Context__, BufferGetterComponent, Value = Vec<u8>>,
{}
pub trait HasUserName: HasRequestType {
    fn user_name(
        request: &<Self as HasRequestType>::Request,
        _tag: PhantomData<Tag>,
    ) -> String;
}
impl<__Context__> HasUserName for __Context__
where
    __Context__: HasRequestType,
    __Context__: UserNameGetter<__Context__>,
{
    fn user_name(
        request: &<Self as HasRequestType>::Request,
        _tag: PhantomData<Tag>,
    ) -> String {
        <__Context__ as UserNameGetter<__Context__>>::user_name(request, _tag)
    }
}
///Provider trait for [`HasUserName`]. A provider imports this trait's component key, [`UserNameGetterComponent`], beside it.
pub trait UserNameGetter<
    __Context__,
>: IsProviderFor<UserNameGetterComponent, __Context__, ()>
where
    __Context__: HasRequestType,
{
    fn user_name(
        request: &<__Context__ as HasRequestType>::Request,
        _tag: PhantomData<Tag>,
    ) -> String;
}
impl<__Provider__, __Context__> UserNameGetter<__Context__> for __Provider__
where
    __Context__: HasRequestType,
    __Provider__: DelegateComponent<UserNameGetterComponent>
        + IsProviderFor<UserNameGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UserNameGetterComponent,
    >>::Delegate: UserNameGetter<__Context__>,
{
    fn user_name(
        request: &<__Context__ as HasRequestType>::Request,
        _tag: PhantomData<Tag>,
    ) -> String {
        <<__Provider__ as DelegateComponent<
            UserNameGetterComponent,
        >>::Delegate as UserNameGetter<__Context__>>::user_name(request, _tag)
    }
}
///Component marker for [`HasUserName`].
pub struct UserNameGetterComponent;
impl<__Context__> UserNameGetter<__Context__> for UseContext
where
    __Context__: HasRequestType,
    __Context__: HasUserName,
{
    fn user_name(
        request: &<__Context__ as HasRequestType>::Request,
        _tag: PhantomData<Tag>,
    ) -> String {
        <__Context__ as HasUserName>::user_name(request, _tag)
    }
}
impl<__Context__> IsProviderFor<UserNameGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasRequestType,
    __Context__: HasUserName,
{}
impl<__Context__, __Components__, __Path__> UserNameGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasRequestType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: UserNameGetter<__Context__>,
{
    fn user_name(
        request: &<__Context__ as HasRequestType>::Request,
        _tag: PhantomData<Tag>,
    ) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as UserNameGetter<__Context__>>::user_name(request, _tag)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UserNameGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasRequestType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UserNameGetterComponent, __Context__, ()>
        + UserNameGetter<__Context__>,
{}
impl<__Context__> UserNameGetter<__Context__> for UseFields
where
    __Context__: HasRequestType,
    <__Context__ as HasRequestType>::Request: HasField<
        Symbol!("user_name"),
        Value = String,
    >,
{
    fn user_name(
        __context__: &<__Context__ as HasRequestType>::Request,
        _phantom: PhantomData<Tag>,
    ) -> String {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("user_name")>,
            ),
        )
    }
}
impl<__Context__> IsProviderFor<UserNameGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasRequestType,
    <__Context__ as HasRequestType>::Request: HasField<
        Symbol!("user_name"),
        Value = String,
    >,
{}
impl<__Context__, __Tag__> UserNameGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasRequestType,
    <__Context__ as HasRequestType>::Request: HasField<__Tag__, Value = String>,
{
    fn user_name(
        __context__: &<__Context__ as HasRequestType>::Request,
        _phantom: PhantomData<Tag>,
    ) -> String {
        copy_value(
            HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
        )
    }
}
impl<__Context__, __Tag__> IsProviderFor<UserNameGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Context__: HasRequestType,
    <__Context__ as HasRequestType>::Request: HasField<__Tag__, Value = String>,
{}
impl<__Context__, __Provider__> UserNameGetter<__Context__>
for WithProvider<__Provider__>
where
    __Context__: HasRequestType,
    __Provider__: FieldGetter<
        <__Context__ as HasRequestType>::Request,
        UserNameGetterComponent,
        Value = String,
    >,
{
    fn user_name(
        __context__: &<__Context__ as HasRequestType>::Request,
        _phantom: PhantomData<Tag>,
    ) -> String {
        copy_value(
            __Provider__::get_field(
                __context__,
                ::core::marker::PhantomData::<UserNameGetterComponent>,
            ),
        )
    }
}
impl<__Context__, __Provider__> IsProviderFor<UserNameGetterComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Context__: HasRequestType,
    __Provider__: FieldGetter<
        <__Context__ as HasRequestType>::Request,
        UserNameGetterComponent,
        Value = String,
    >,
{}
fn main() {}
