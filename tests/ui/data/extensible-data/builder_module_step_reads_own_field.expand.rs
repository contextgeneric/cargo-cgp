#![feature(prelude_import)]
//! A `#[cgp_module]` builder step whose module also reads the field the step builds.
//!
//! The module's one blanket impl needs every function's requirements. `cache_for_config`'s
//! `#[implicit] config` therefore makes the module trait need `config` present, so the `config`
//! step cannot run on an empty partial record. The call-site anchor types `App::builder()` as the
//! partial record and walks the step on it. The block leads with
//! ``[CGP-E051] field `config` of `App` is not set ``. The block lacks a step help. The only step
//! that sets `config` is `build_default_config`, whose own call fails.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Config {
    pub size: usize,
}
#[automatically_derived]
impl ::core::clone::Clone for Config {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        Config {
            size: ::core::clone::Clone::clone(&self.size),
        }
    }
}
pub struct Cache {
    pub size: usize,
}
pub struct App {
    pub config: Config,
    pub cache: Cache,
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
impl HasField<Symbol!("cache")> for App {
    type Value = Cache;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
    }
}
impl HasFieldMut<Symbol!("cache")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &mut Self::Value {
        &mut self.cache
    }
}
impl HasFields for App {
    type Fields = Struct! { config: Config, cache: Cache };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, cache: &'__a Cache }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            config: __field_0__.value,
            cache: __field_1__.value,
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
                    value: self.cache,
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
                    value: &self.cache,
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
    pub cache: <__F1__ as MapType>::Map<Cache>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            cache: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            cache: self.cache,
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
            cache: self.cache,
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
                cache: self.cache,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("cache"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = Cache;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("cache")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.cache,
            __PartialApp {
                config: self.config,
                cache: __value__,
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
impl<__F0__: MapType> HasField<Symbol!("cache")> for __PartialApp<__F0__, IsPresent> {
    type Value = Cache;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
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
mod config_setup {
    use super::{Cache, Config};
    ///The trait for the `config_setup` module.
    pub trait ConfigSetup {
        ///The `default_config` operation.
        fn default_config(&self) -> Config;
        ///The `cache_for_config` operation.
        fn cache_for_config(&self) -> Cache;
    }
    impl<__Context__> ConfigSetup for __Context__
    where
        Self: HasField<Symbol!("config"), Value = Config>,
    {
        fn default_config(&self) -> Config {
            Config { size: 1 }
        }
        fn cache_for_config(&self) -> Cache {
            let config: &Config = HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("config")>,
            );
            Cache { size: config.size }
        }
    }
    ///The builder step `build_default_config`, which inserts the value of `default_config`.
    pub trait BuildDefaultConfig: IsFieldBuilderStep<Symbol!("config")> {
        ///The partial record after this step.
        type Output;
        ///Runs `default_config` and inserts its value into the record.
        fn build_default_config(self) -> Self::Output;
    }
    impl<__Context__, __Output__> BuildDefaultConfig for __Context__
    where
        __Context__: ConfigSetup,
        __Context__: BuildField<Symbol!("config"), Value = Config, Output = __Output__>,
    {
        ///The partial record after this step.
        type Output = __Output__;
        fn build_default_config(self) -> Self::Output {
            let __context__ = self;
            let __value__ = <__Context__ as ConfigSetup>::default_config(&__context__);
            <__Context__ as BuildField<
                Symbol!("config"),
            >>::build_field(__context__, ::core::marker::PhantomData, __value__)
        }
    }
    ///The builder step `build_cache`, which inserts the value of `cache_for_config`.
    pub trait BuildCache: IsFieldBuilderStep<Symbol!("cache")> {
        ///The partial record after this step.
        type Output;
        ///Runs `cache_for_config` and inserts its value into the record.
        fn build_cache(self) -> Self::Output;
    }
    impl<__Context__, __Output__> BuildCache for __Context__
    where
        __Context__: ConfigSetup,
        __Context__: BuildField<Symbol!("cache"), Value = Cache, Output = __Output__>,
    {
        ///The partial record after this step.
        type Output = __Output__;
        fn build_cache(self) -> Self::Output {
            let __context__ = self;
            let __value__ = <__Context__ as ConfigSetup>::cache_for_config(&__context__);
            <__Context__ as BuildField<
                Symbol!("cache"),
            >>::build_field(__context__, ::core::marker::PhantomData, __value__)
        }
    }
}
pub use config_setup::*;
fn main() {
    let _: App = App::builder().build_default_config().build_cache().finalize_build();
}
