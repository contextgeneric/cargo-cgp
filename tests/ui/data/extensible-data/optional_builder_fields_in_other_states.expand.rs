#![feature(prelude_import)]
//! Calls on an optional builder that need a field unset or set.
//!
//! `to_optional` holds every field as optional. `build_field` and `build_from` need `port` unset,
//! and one block says so for both. `take_field` needs it set, which the other block says.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{BuildField, HasBuilder, TakeField};
use cgp::extra::field::impls::ToOptional;
use cgp::prelude::*;
pub struct App {
    pub name: String,
    pub port: u16,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl HasField<Symbol!("port")> for App {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl HasFields for App {
    type Fields = Struct! { name: String, port: u16 };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { name: &'__a String, port: &'__a u16 }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            name: __field_0__.value,
            port: __field_1__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.port,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for App {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.port,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType, __F1__: MapType> {
    pub name: <__F0__ as MapType>::Map<String>,
    pub port: <__F1__ as MapType>::Map<u16>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { name: (), port: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            name: self.name,
            port: self.port,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialApp<__F0__, __F1__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            name: self.name,
            port: self.port,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("name"), __M2__> for __PartialApp<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.name,
            __PartialApp {
                name: __value__,
                port: self.port,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("port"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = u16;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("port")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.port,
            __PartialApp {
                name: self.name,
                port: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("name")> for __PartialApp<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl<__F0__: MapType> HasField<Symbol!("port")> for __PartialApp<__F0__, IsPresent> {
    type Value = u16;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialApp<__F0__, __F1__> {
    type Delegate = App;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialApp<__F0__, __F1__>
where
    App: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Address {
    pub port: u16,
}
impl HasField<Symbol!("port")> for Address {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for Address {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl HasFields for Address {
    type Fields = Struct! { port: u16 };
}
impl HasFieldsRef for Address {
    type FieldsRef<'__a> = Struct! { port: &'__a u16 }
    where
        Self: '__a;
}
impl FromFields for Address {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { port: __field_0__.value }
    }
}
impl ToFields for Address {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.port,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
impl ToFieldsRef for Address {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.port,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`Address`].
pub struct __PartialAddress<__F0__: MapType> {
    pub port: <__F0__ as MapType>::Map<u16>,
}
impl HasBuilder for Address {
    type Builder = __PartialAddress<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialAddress { port: () }
    }
}
impl IntoBuilder for Address {
    type Builder = __PartialAddress<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialAddress {
            port: self.port,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialAddress<__F0__> {
    type Target = Address;
}
impl FinalizeBuild for __PartialAddress<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Address { port: self.port }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("port"), __M2__>
for __PartialAddress<__M1__> {
    type Value = u16;
    type Mapper = __M1__;
    type Output = __PartialAddress<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("port")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.port,
            __PartialAddress {
                port: __value__,
            },
        )
    }
}
impl HasField<Symbol!("port")> for __PartialAddress<IsPresent> {
    type Value = u16;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialAddress<__F0__> {
    type Delegate = Address;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialAddress<__F0__>
where
    Address: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub fn build_one() {
    let _ = App::builder().to_optional().build_field(PhantomData::<Symbol!("port")>, 80);
}
pub fn build_all() {
    let _ = App::builder().to_optional().build_from(Address { port: 80 });
}
pub fn take_one() {
    let _ = App::builder().to_optional().take_field(PhantomData::<Symbol!("port")>);
}
fn main() {}
