#![feature(prelude_import)]
//! A builder step that changes a field which the builder has not set yet.
//!
//! `add_port` changes the field `count` of the partial record. `App::builder()` has set no field,
//! so the step has nothing to change. The message names the field that is not set, as it does for a
//! step that reads one. Setting it does not make this step compile, since a partial record does not
//! lend a field by `&mut` in this version of `cgp`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub struct App {
    pub count: u32,
    pub port: u16,
}
impl HasField<Symbol!("count")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &Self::Value {
        &self.count
    }
}
impl HasFieldMut<Symbol!("count")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &mut Self::Value {
        &mut self.count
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
    type Fields = Struct! { count: u32, port: u16 };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { count: &'__a u32, port: &'__a u16 }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            count: __field_0__.value,
            port: __field_1__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.count,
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
                value: &self.count,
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
    pub count: <__F0__ as MapType>::Map<u32>,
    pub port: <__F1__ as MapType>::Map<u16>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            count: (),
            port: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            count: self.count,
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
            count: self.count,
            port: self.port,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("count"), __M2__> for __PartialApp<__M1__, __F1__> {
    type Value = u32;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("count")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.count,
            __PartialApp {
                count: __value__,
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
                count: self.count,
                port: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("count")> for __PartialApp<IsPresent, __F1__> {
    type Value = u32;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &Self::Value {
        &self.count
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
///The trait for the `port` operation.
pub trait Port {
    ///The `port` operation.
    fn port(&mut self) -> u16;
}
impl<__Context__> Port for __Context__
where
    Self: HasFieldMut<Symbol!("count"), Value = u32>,
{
    fn port(&mut self) -> u16 {
        let count: &mut u32 = HasFieldMut::get_field_mut(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count += 1;
        8080
    }
}
///The builder step `add_port`, which inserts the value of `port`.
pub trait AddPort: IsFieldBuilderStep<Symbol!("port")> {
    ///The partial record after this step.
    type Output;
    ///Runs `port` and inserts its value into the record.
    fn add_port(self) -> Self::Output;
}
impl<__Context__, __Output__> AddPort for __Context__
where
    __Context__: Port,
    __Context__: BuildField<Symbol!("port"), Value = u16, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn add_port(self) -> Self::Output {
        let mut __context__ = self;
        let __value__ = <__Context__ as Port>::port(&mut __context__);
        <__Context__ as BuildField<
            Symbol!("port"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = App::builder().add_port();
}
