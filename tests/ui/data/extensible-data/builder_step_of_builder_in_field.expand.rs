#![feature(prelude_import)]
//! A builder step called through its trait path, on a builder that another struct holds.
//!
//! The step reads `config`, which the builder in `Setup` does not have yet. `Setup` itself is no
//! builder. Today the output blames it all the same, and says that the step cannot run on `Setup`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub struct Config {
    pub url: String,
}
#[automatically_derived]
impl ::core::clone::Clone for Config {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        Config {
            url: ::core::clone::Clone::clone(&self.url),
        }
    }
}
pub struct App {
    pub config: Config,
    pub size: usize,
}
impl HasField<Symbol!("config")> for App {
    type Value = Config;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl HasFieldMut<Symbol!("config")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &mut Self::Value {
        &mut self.config
    }
}
impl HasField<Symbol!("size")> for App {
    type Value = usize;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("size")>,
    ) -> &Self::Value {
        &self.size
    }
}
impl HasFieldMut<Symbol!("size")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("size")>,
    ) -> &mut Self::Value {
        &mut self.size
    }
}
impl HasFields for App {
    type Fields = Struct! { config: Config, size: usize };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, size: &'__a usize }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            config: __field_0__.value,
            size: __field_1__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.config,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.size,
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
                value: &self.config,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.size,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType, __F1__: MapType> {
    pub config: <__F0__ as MapType>::Map<Config>,
    pub size: <__F1__ as MapType>::Map<usize>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            size: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            size: self.size,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialApp<__F0__, __F1__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            config: self.config,
            size: self.size,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("config"), __M2__> for __PartialApp<__M1__, __F1__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.config,
            __PartialApp {
                config: __value__,
                size: self.size,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("size"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = usize;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("size")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.size,
            __PartialApp {
                config: self.config,
                size: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("config")> for __PartialApp<IsPresent, __F1__> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType> HasField<Symbol!("size")> for __PartialApp<__F0__, IsPresent> {
    type Value = usize;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("size")>,
    ) -> &Self::Value {
        &self.size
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
///The trait for the `size_of_url` operation.
pub trait SizeOfUrl {
    ///The `size_of_url` operation.
    fn size_of_url(&self) -> usize;
}
impl<__Context__> SizeOfUrl for __Context__
where
    Self: HasField<Symbol!("config"), Value = Config>,
{
    fn size_of_url(&self) -> usize {
        let config: &Config = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("config")>,
        );
        config.url.len()
    }
}
///The builder step `build_size`, which inserts the value of `size_of_url`.
pub trait BuildSize: IsFieldBuilderStep<Symbol!("size")> {
    ///The partial record after this step.
    type Output;
    ///Runs `size_of_url` and inserts its value into the record.
    fn build_size(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildSize for __Context__
where
    __Context__: SizeOfUrl,
    __Context__: BuildField<Symbol!("size"), Value = usize, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_size(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as SizeOfUrl>::size_of_url(&__context__);
        <__Context__ as BuildField<
            Symbol!("size"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
pub struct Setup {
    pub builder: <App as HasBuilder>::Builder,
}
pub fn run(setup: Setup) {
    let _ = BuildSize::build_size(setup.builder);
}
fn main() {}
