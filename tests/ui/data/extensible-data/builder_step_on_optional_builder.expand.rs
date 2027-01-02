#![feature(prelude_import)]
//! A builder step called on an optional builder.
//!
//! `to_optional` turns each field of the builder into an optional one, and `build_port` needs
//! `port` unset. The block leads with
//! ``[CGP-E051] field `port` of `App` is held as optional, but has to be unset ``, and the tree
//! names the builder in words, with `port` as optional.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::extra::field::impls::ToOptional;
use cgp::prelude::*;
pub struct App {
    pub port: u16,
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
    type Fields = Struct! { port: u16 };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { port: &'__a u16 }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { port: __field_0__.value }
    }
}
impl ToFields for App {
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
            Nil,
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType> {
    pub port: <__F0__ as MapType>::Map<u16>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { port: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp { port: self.port }
    }
}
impl<__F0__: MapType> PartialData for __PartialApp<__F0__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App { port: self.port }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("port"), __M2__>
for __PartialApp<__M1__> {
    type Value = u16;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("port")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.port, __PartialApp { port: __value__ })
    }
}
impl HasField<Symbol!("port")> for __PartialApp<IsPresent> {
    type Value = u16;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialApp<__F0__> {
    type Delegate = App;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialApp<__F0__>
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
    let _ = App::builder().to_optional().build_port();
}
