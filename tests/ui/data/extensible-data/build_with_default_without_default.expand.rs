#![feature(prelude_import)]
//! Building with defaults when a field the source lacks has no `Default`.
//!
//! `Server::build_with_default(Host { … })` fails on `CanFinalizeWithDefault` for the builder with
//! `host` set. The data-call anchor reads the type-relative call and walks the defaulted finalize
//! to the bound it needs for the unset `port`:
//! ``[CGP-E050] the trait bound `Port: Default` is not satisfied``. A step of the chain names the
//! internal `TransformMapDefault` transform.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::extra::field::impls::CanBuildWithDefault;
use cgp::prelude::*;
pub struct Port(pub u16);
pub struct Host {
    pub host: String,
}
impl HasField<Symbol!("host")> for Host {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &Self::Value {
        &self.host
    }
}
impl HasFieldMut<Symbol!("host")> for Host {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &mut Self::Value {
        &mut self.host
    }
}
impl HasFields for Host {
    type Fields = Struct! { host: String };
}
impl HasFieldsRef for Host {
    type FieldsRef<'__a> = Struct! { host: &'__a String }
    where
        Self: '__a;
}
impl FromFields for Host {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { host: __field_0__.value }
    }
}
impl ToFields for Host {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.host,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
impl ToFieldsRef for Host {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.host,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`Host`].
pub struct __PartialHost<__F0__: MapType> {
    pub host: <__F0__ as MapType>::Map<String>,
}
impl HasBuilder for Host {
    type Builder = __PartialHost<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialHost { host: () }
    }
}
impl IntoBuilder for Host {
    type Builder = __PartialHost<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialHost { host: self.host }
    }
}
impl<__F0__: MapType> PartialData for __PartialHost<__F0__> {
    type Target = Host;
}
impl FinalizeBuild for __PartialHost<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Host { host: self.host }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("host"), __M2__>
for __PartialHost<__M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialHost<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("host")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.host, __PartialHost { host: __value__ })
    }
}
impl HasField<Symbol!("host")> for __PartialHost<IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &Self::Value {
        &self.host
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialHost<__F0__> {
    type Delegate = Host;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialHost<__F0__>
where
    Host: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Server {
    pub host: String,
    pub port: Port,
}
impl HasField<Symbol!("host")> for Server {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &Self::Value {
        &self.host
    }
}
impl HasFieldMut<Symbol!("host")> for Server {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &mut Self::Value {
        &mut self.host
    }
}
impl HasField<Symbol!("port")> for Server {
    type Value = Port;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for Server {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl HasFields for Server {
    type Fields = Struct! { host: String, port: Port };
}
impl HasFieldsRef for Server {
    type FieldsRef<'__a> = Struct! { host: &'__a String, port: &'__a Port }
    where
        Self: '__a;
}
impl FromFields for Server {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            host: __field_0__.value,
            port: __field_1__.value,
        }
    }
}
impl ToFields for Server {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.host,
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
impl ToFieldsRef for Server {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.host,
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
///The partial builder for [`Server`].
pub struct __PartialServer<__F0__: MapType, __F1__: MapType> {
    pub host: <__F0__ as MapType>::Map<String>,
    pub port: <__F1__ as MapType>::Map<Port>,
}
impl HasBuilder for Server {
    type Builder = __PartialServer<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialServer {
            host: (),
            port: (),
        }
    }
}
impl IntoBuilder for Server {
    type Builder = __PartialServer<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialServer {
            host: self.host,
            port: self.port,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialServer<__F0__, __F1__> {
    type Target = Server;
}
impl FinalizeBuild for __PartialServer<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Server {
            host: self.host,
            port: self.port,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("host"), __M2__> for __PartialServer<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialServer<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("host")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.host,
            __PartialServer {
                host: __value__,
                port: self.port,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("port"), __M2__> for __PartialServer<__F0__, __M1__> {
    type Value = Port;
    type Mapper = __M1__;
    type Output = __PartialServer<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("port")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.port,
            __PartialServer {
                host: self.host,
                port: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("host")> for __PartialServer<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &Self::Value {
        &self.host
    }
}
impl<__F0__: MapType> HasField<Symbol!("port")> for __PartialServer<__F0__, IsPresent> {
    type Value = Port;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialServer<__F0__, __F1__> {
    type Delegate = Server;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialServer<__F0__, __F1__>
where
    Server: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {
    let _ = Server::build_with_default(Host { host: "h".into() });
}
