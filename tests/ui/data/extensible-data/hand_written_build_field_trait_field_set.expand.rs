#![feature(prelude_import)]
//! A hand-written blanket trait over `BuildField`, called on a builder whose field is already set.
//!
//! `AddDefaultConfig` is the program's own trait, implemented for every builder with
//! `BuildField<Symbol!("config"), Value = Config>`. `#[builder]` did not generate it, so it carries
//! no builder-step marker. `build_config` sets `config` first. The call-site anchor types the
//! receiver as the builder with `config` set, through `build_config`'s trait. The block leads with
//! ``[CGP-E003] field `config` of `App` is already set ``, through `AddDefaultConfig` and its
//! `BuildField` bound. No help names a builder step.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Config {
    pub url: String,
}
pub struct App {
    pub config: Config,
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
impl HasFields for App {
    type Fields = Struct! { config: Config };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { config: __field_0__.value }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.config,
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
                value: &self.config,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType> {
    pub config: <__F0__ as MapType>::Map<Config>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { config: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialApp<__F0__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App { config: self.config }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("config"), __M2__>
for __PartialApp<__M1__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.config, __PartialApp { config: __value__ })
    }
}
impl HasField<Symbol!("config")> for __PartialApp<IsPresent> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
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
pub trait AddDefaultConfig {
    type Output;
    fn add_default_config(self) -> Self::Output;
}
impl<Builder> AddDefaultConfig for Builder
where
    Builder: BuildField<Symbol!("config"), Value = Config>,
{
    type Output = Builder::Output;
    fn add_default_config(self) -> Self::Output {
        self.build_field(
            PhantomData,
            Config {
                url: "db://default".to_owned(),
            },
        )
    }
}
///The trait for the `main_config` operation.
pub trait MainConfig {
    ///The `main_config` operation.
    fn main_config(&self) -> Config;
}
impl<__Context__> MainConfig for __Context__ {
    fn main_config(&self) -> Config {
        Config {
            url: "db://main".to_owned(),
        }
    }
}
///The builder step `build_config`, which inserts the value of `main_config`.
pub trait BuildConfig: IsFieldBuilderStep<Symbol!("config")> {
    ///The partial record after this step.
    type Output;
    ///Runs `main_config` and inserts its value into the record.
    fn build_config(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildConfig for __Context__
where
    __Context__: MainConfig,
    __Context__: BuildField<Symbol!("config"), Value = Config, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_config(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as MainConfig>::main_config(&__context__);
        <__Context__ as BuildField<
            Symbol!("config"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _: App = App::builder().build_config().add_default_config().finalize_build();
}
