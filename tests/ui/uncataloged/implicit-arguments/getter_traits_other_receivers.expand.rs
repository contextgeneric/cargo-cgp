#![feature(prelude_import)]
//! Owned getters that take `&mut self`, a value of another type, and a tag beside `&self`.
//!
//! The tool names each getter and its type in a `[CGP-E071]`. Its help writes every getter with the
//! parameters that the trait gives it. The abstract type reads `Self::Request`, which the trait
//! accepts beside the imported `Request`.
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
pub trait HasBuffer {
    fn buffer(&mut self) -> Vec<u8>;
}
impl<__Context__> HasBuffer for __Context__
where
    __Context__: HasFieldMut<Symbol!("buffer"), Value = Vec<u8>>,
{
    fn buffer(&mut self) -> Vec<u8> {
        copy_value(
            HasFieldMut::get_field_mut(
                self,
                ::core::marker::PhantomData::<Symbol!("buffer")>,
            ),
        )
    }
}
pub trait HasUserName: HasRequestType {
    fn user_name(request: &<Self as HasRequestType>::Request) -> String;
}
impl<__Context__> HasUserName for __Context__
where
    __Context__: HasRequestType,
    <__Context__ as HasRequestType>::Request: HasField<
        Symbol!("user_name"),
        Value = String,
    >,
{
    fn user_name(__context__: &<__Context__ as HasRequestType>::Request) -> String {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("user_name")>,
            ),
        )
    }
}
pub struct Tag;
pub trait HasTagged {
    fn tagged(&self, _tag: PhantomData<Tag>) -> String;
}
impl<__Context__> HasTagged for __Context__
where
    __Context__: HasField<Symbol!("tagged"), Value = String>,
{
    fn tagged(&self, _phantom: PhantomData<Tag>) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("tagged")>),
        )
    }
}
fn main() {}
