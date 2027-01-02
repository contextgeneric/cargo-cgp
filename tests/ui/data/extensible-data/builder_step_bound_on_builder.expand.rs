#![feature(prelude_import)]
//! A builder step whose function needs an ordinary trait of its context.
//!
//! `local_url` uses the program's own trait `Local`, which `App` implements. The step runs the
//! function on the builder of `App`, and the builder does not implement the trait. The block names
//! the generated type `__PartialApp` with a marker for each field.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;
pub trait Local<Scheme> {
    fn host(&self) -> String {
        "localhost".to_owned()
    }
}
pub struct Http;
pub struct App {
    pub port: u16,
    pub url: String,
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
impl HasField<Symbol!("url")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
    }
}
impl HasFieldMut<Symbol!("url")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &mut Self::Value {
        &mut self.url
    }
}
impl HasFields for App {
    type Fields = Struct! { port: u16, url: String };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { port: &'__a u16, url: &'__a String }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            port: __field_0__.value,
            url: __field_1__.value,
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
                    value: self.url,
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
                    value: &self.url,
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
    pub url: <__F1__ as MapType>::Map<String>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { port: (), url: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            port: self.port,
            url: self.url,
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
            url: self.url,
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
                url: self.url,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("url"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("url")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.url,
            __PartialApp {
                port: self.port,
                url: __value__,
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
impl<__F0__: MapType> HasField<Symbol!("url")> for __PartialApp<__F0__, IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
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
impl Local<Http> for App {}
///The trait for the `local_url` operation.
pub trait LocalUrl {
    ///The `local_url` operation.
    fn local_url(&self) -> String;
}
impl<__Context__> LocalUrl for __Context__
where
    Self: Local<Http>,
    Self: HasField<Symbol!("port"), Value = u16>,
{
    fn local_url(&self) -> String {
        let port: &u16 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("port")>,
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("http://{0}:{1}", self.host(), port))
        })
    }
}
///The builder step `build_url`, which inserts the value of `local_url`.
pub trait BuildUrl: IsFieldBuilderStep<Symbol!("url")> {
    ///The partial record after this step.
    type Output;
    ///Runs `local_url` and inserts its value into the record.
    fn build_url(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildUrl for __Context__
where
    __Context__: LocalUrl,
    __Context__: BuildField<Symbol!("url"), Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_url(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as LocalUrl>::local_url(&__context__);
        <__Context__ as BuildField<
            Symbol!("url"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = App::builder().build_field(PhantomData::<Symbol!("port")>, 80).build_url();
}
