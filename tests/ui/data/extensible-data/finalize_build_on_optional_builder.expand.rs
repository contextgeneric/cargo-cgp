#![feature(prelude_import)]
//! `finalize_build` called on an optional builder.
//!
//! `set` fills both fields, and the builder still holds each as optional, which `finalize_build`
//! does not take. The block says that the fields are held as optional and have to be set. No `help`
//! names `build_port`, which cannot run on this builder. The program compiles with
//! `finalize_optional` in its place, which returns a `Result`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::field::impls::{SetOptional, ToOptional};
use cgp::prelude::*;
pub struct App {
    pub port: u16,
    pub name: String,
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
impl HasFields for App {
    type Fields = Struct! { port: u16, name: String };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { port: &'__a u16, name: &'__a String }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            port: __field_0__.value,
            name: __field_1__.value,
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
                    value: self.name,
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
                    value: &self.name,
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
    pub name: <__F1__ as MapType>::Map<String>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { port: (), name: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            port: self.port,
            name: self.name,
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
            name: self.name,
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
                name: self.name,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("name"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.name,
            __PartialApp {
                port: self.port,
                name: __value__,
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
impl<__F0__: MapType> HasField<Symbol!("name")> for __PartialApp<__F0__, IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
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
fn main() {
    let _: App = App::builder()
        .to_optional()
        .set(PhantomData::<Symbol!("port")>, 80)
        .set(PhantomData::<Symbol!("name")>, "main".to_owned())
        .finalize_build();
}
