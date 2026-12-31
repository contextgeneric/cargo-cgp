#![feature(prelude_import)]
//! A builder step whose source reads a field by value with another type than the field's.
//!
//! `connect_server` reads `#[implicit] port: u32` through `CopyField`, while `App`'s `port` field
//! is a `u16`. The call-site anchor types the receiver as the builder with `port` set, through
//! `build_port`'s trait. The `Value` of `CopyField`'s `ValueGetter` on that builder resolves to
//! `u16` where `u32` is required. The step's call therefore fails with an `E0599`. The tool names
//! the field on `App`, the struct the builder builds, under `[CGP-E051]`: field `port` on `App` has
//! type `u16`, but `u32` is required.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Server {
    pub port: u32,
}
pub struct App {
    pub port: u16,
    pub server: Server,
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
impl HasField<Symbol!("server")> for App {
    type Value = Server;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("server")>,
    ) -> &Self::Value {
        &self.server
    }
}
impl HasFieldMut<Symbol!("server")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("server")>,
    ) -> &mut Self::Value {
        &mut self.server
    }
}
impl HasFields for App {
    type Fields = Struct! { port: u16, server: Server };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { port: &'__a u16, server: &'__a Server }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            port: __field_0__.value,
            server: __field_1__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.port,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.server,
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
                value: &self.port,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.server,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType, __F1__: MapType> {
    pub port: <__F0__ as MapType>::Map<u16>,
    pub server: <__F1__ as MapType>::Map<Server>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            port: (),
            server: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            port: self.port,
            server: self.server,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialApp<__F0__, __F1__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            port: self.port,
            server: self.server,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("port"), __M2__> for __PartialApp<__M1__, __F1__> {
    type Value = u16;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("port")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.port,
            __PartialApp {
                port: __value__,
                server: self.server,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("server"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = Server;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("server")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.server,
            __PartialApp {
                port: self.port,
                server: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("port")> for __PartialApp<IsPresent, __F1__> {
    type Value = u16;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl<__F0__: MapType> HasField<Symbol!("server")> for __PartialApp<__F0__, IsPresent> {
    type Value = Server;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("server")>,
    ) -> &Self::Value {
        &self.server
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
///The trait for the `default_port` operation.
pub trait DefaultPort {
    ///The `default_port` operation.
    fn default_port(&self) -> u16;
}
impl<__Context__> DefaultPort for __Context__ {
    fn default_port(&self) -> u16 {
        8080
    }
}
///The builder step `build_port`, which inserts the value of `default_port`.
pub trait BuildPort: IsFieldBuilderStep<Symbol!("port")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_port` and inserts its value into the record.
    fn build_port(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildPort for __Context__
where
    __Context__: DefaultPort,
    __Context__: BuildField<Symbol!("port"), Value = u16, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_port(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultPort>::default_port(&__context__);
        <__Context__ as BuildField<
            Symbol!("port"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `connect_server` operation.
pub trait ConnectServer {
    ///The `connect_server` operation.
    fn connect_server(&self) -> Server;
}
impl<__Context__> ConnectServer for __Context__
where
    CopyField: ValueGetter<Self, Symbol!("port"), Value = u32>,
{
    fn connect_server(&self) -> Server {
        let port: u32 = <CopyField as ValueGetter<
            Self,
            Symbol!("port"),
        >>::get_value(self, ::core::marker::PhantomData);
        Server { port }
    }
}
///The builder step `build_server`, which inserts the value of `connect_server`.
pub trait BuildServer: IsFieldBuilderStep<Symbol!("server")> {
    ///The partial record after this step.
    type Output;
    ///Runs `connect_server` and inserts its value into the record.
    fn build_server(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildServer for __Context__
where
    __Context__: ConnectServer,
    __Context__: BuildField<Symbol!("server"), Value = Server, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_server(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as ConnectServer>::connect_server(&__context__);
        <__Context__ as BuildField<
            Symbol!("server"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _: App = App::builder().build_port().build_server().finalize_build();
}
