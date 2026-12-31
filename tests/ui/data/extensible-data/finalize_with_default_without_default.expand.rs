#![feature(prelude_import)]
//! Finalizing with defaults when an unset field's type has no `Default`.
//!
//! `finalize_with_default` with `port: Port` unset and `Port` lacking `Default` is an `E0599` "no
//! method named `finalize_with_default`" with no notes at all. The data-call anchor walks the
//! defaulted finalize to the bound it needs: ``[CGP-E050] the trait bound `Port: Default` is not
//! satisfied``. A step of the chain names the internal `TransformMapDefault` transform.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::extra::field::impls::CanFinalizeWithDefault;
use cgp::prelude::*;
pub struct Port(pub u16);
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
    let _ = Server::builder()
        .build_field(PhantomData::<Symbol!("host")>, "localhost".to_owned())
        .finalize_with_default();
}
