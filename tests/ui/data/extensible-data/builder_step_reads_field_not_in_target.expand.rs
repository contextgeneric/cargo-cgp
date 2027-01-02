#![feature(prelude_import)]
//! Builder steps whose functions read a field that the struct does not declare.
//!
//! `build_url` reads `prot`, a slip of `port`, and `build_name` reads `region`, which is like no
//! field of `App`. Each block leads with the missing field on `App`, and not on the generated type
//! of its builder. The first has a `help` with the similar field. Neither asks to add the field,
//! since the builder would still not hold it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub struct App {
    pub port: u16,
    pub url: String,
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
    type Fields = Struct! { port: u16, url: String, name: String };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { port: &'__a u16, url: &'__a String, name: &'__a String }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(
        Cons(__field_0__, Cons(__field_1__, Cons(__field_2__, Nil))): Self::Fields,
    ) -> Self {
        Self {
            port: __field_0__.value,
            url: __field_1__.value,
            name: __field_2__.value,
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
                Cons(
                    Field {
                        value: self.name,
                        phantom: ::core::marker::PhantomData,
                    },
                    Nil,
                ),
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
                Cons(
                    Field {
                        value: &self.name,
                        phantom: ::core::marker::PhantomData,
                    },
                    Nil,
                ),
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType, __F1__: MapType, __F2__: MapType> {
    pub port: <__F0__ as MapType>::Map<u16>,
    pub url: <__F1__ as MapType>::Map<String>,
    pub name: <__F2__ as MapType>::Map<String>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            port: (),
            url: (),
            name: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            port: self.port,
            url: self.url,
            name: self.name,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> PartialData
for __PartialApp<__F0__, __F1__, __F2__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            port: self.port,
            url: self.url,
            name: self.name,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
    __F2__: MapType,
> UpdateField<Symbol!("port"), __M2__> for __PartialApp<__M1__, __F1__, __F2__> {
    type Value = u16;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__, __F2__>;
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
                name: self.name,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F2__: MapType,
> UpdateField<Symbol!("url"), __M2__> for __PartialApp<__F0__, __M1__, __F2__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__, __F2__>;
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
                name: self.name,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("name"), __M2__> for __PartialApp<__F0__, __F1__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __F1__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.name,
            __PartialApp {
                port: self.port,
                url: self.url,
                name: __value__,
            },
        )
    }
}
impl<__F1__: MapType, __F2__: MapType> HasField<Symbol!("port")>
for __PartialApp<IsPresent, __F1__, __F2__> {
    type Value = u16;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl<__F0__: MapType, __F2__: MapType> HasField<Symbol!("url")>
for __PartialApp<__F0__, IsPresent, __F2__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
    }
}
impl<__F0__: MapType, __F1__: MapType> HasField<Symbol!("name")>
for __PartialApp<__F0__, __F1__, IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialApp<__F0__, __F1__, __F2__> {
    type Delegate = App;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialApp<__F0__, __F1__, __F2__>
where
    App: IsProviderFor<__Component__, __Context__, __Params__>,
{}
///The trait for the `local_url` operation.
pub trait LocalUrl {
    ///The `local_url` operation.
    fn local_url(&self) -> String;
}
impl<__Context__> LocalUrl for __Context__
where
    Self: HasField<Symbol!("prot"), Value = u16>,
{
    fn local_url(&self) -> String {
        let prot: &u16 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("prot")>,
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("http://localhost:{0}", prot))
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
///The trait for the `regional_name` operation.
pub trait RegionalName {
    ///The `regional_name` operation.
    fn regional_name(&self) -> String;
}
impl<__Context__> RegionalName for __Context__
where
    Self: HasField<Symbol!("region"), Value: ::core::convert::AsRef<str>>,
{
    fn regional_name(&self) -> String {
        let region: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("region")>),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("app-{0}", region))
        })
    }
}
///The builder step `build_name`, which inserts the value of `regional_name`.
pub trait BuildName: IsFieldBuilderStep<Symbol!("name")> {
    ///The partial record after this step.
    type Output;
    ///Runs `regional_name` and inserts its value into the record.
    fn build_name(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildName for __Context__
where
    __Context__: RegionalName,
    __Context__: BuildField<Symbol!("name"), Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_name(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as RegionalName>::regional_name(&__context__);
        <__Context__ as BuildField<
            Symbol!("name"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = App::builder().build_url();
    let _ = App::builder().build_name();
}
