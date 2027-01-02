#![feature(prelude_import)]
//! `#[cgp_builder]` bodies out of order, whose chains leave the outputs of their steps unnamed.
//!
//! The macro names such an output itself, as `__Chain0Step0__`, and the `[CGP-E072]` shows that
//! name. `load_app` starts from an initializer, whose output is the input of the step that it
//! leaves out.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Config;
pub struct Database;
pub struct Cache;
pub struct App {
    pub config: Config,
    pub database: Database,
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
impl HasField<Symbol!("database")> for App {
    type Value = Database;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl HasFieldMut<Symbol!("database")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &mut Self::Value {
        &mut self.database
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
    type Fields = Struct! { config: Config, database: Database, cache: Cache };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, database: &'__a Database, cache: &'__a Cache }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(
        Cons(__field_0__, Cons(__field_1__, Cons(__field_2__, Nil))): Self::Fields,
    ) -> Self {
        Self {
            config: __field_0__.value,
            database: __field_1__.value,
            cache: __field_2__.value,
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
                    value: self.database,
                    phantom: ::core::marker::PhantomData,
                },
                Cons(
                    Field {
                        value: self.cache,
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
                value: &self.config,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.database,
                    phantom: ::core::marker::PhantomData,
                },
                Cons(
                    Field {
                        value: &self.cache,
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
    pub config: <__F0__ as MapType>::Map<Config>,
    pub database: <__F1__ as MapType>::Map<Database>,
    pub cache: <__F2__ as MapType>::Map<Cache>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            database: (),
            cache: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            database: self.database,
            cache: self.cache,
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
            config: self.config,
            database: self.database,
            cache: self.cache,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
    __F2__: MapType,
> UpdateField<Symbol!("config"), __M2__> for __PartialApp<__M1__, __F1__, __F2__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__, __F2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.config,
            __PartialApp {
                config: __value__,
                database: self.database,
                cache: self.cache,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F2__: MapType,
> UpdateField<Symbol!("database"), __M2__> for __PartialApp<__F0__, __M1__, __F2__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__, __F2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("database")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.database,
            __PartialApp {
                config: self.config,
                database: __value__,
                cache: self.cache,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("cache"), __M2__> for __PartialApp<__F0__, __F1__, __M1__> {
    type Value = Cache;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __F1__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("cache")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.cache,
            __PartialApp {
                config: self.config,
                database: self.database,
                cache: __value__,
            },
        )
    }
}
impl<__F1__: MapType, __F2__: MapType> HasField<Symbol!("config")>
for __PartialApp<IsPresent, __F1__, __F2__> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType, __F2__: MapType> HasField<Symbol!("database")>
for __PartialApp<__F0__, IsPresent, __F2__> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl<__F0__: MapType, __F1__: MapType> HasField<Symbol!("cache")>
for __PartialApp<__F0__, __F1__, IsPresent> {
    type Value = Cache;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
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
///The trait for the `default_config` operation.
pub trait DefaultConfig {
    ///The `default_config` operation.
    fn default_config(&self) -> Config;
}
impl<__Context__> DefaultConfig for __Context__ {
    fn default_config(&self) -> Config {
        Config
    }
}
///The builder step `build_config`, which inserts the value of `default_config`.
pub trait BuildConfig: IsFieldBuilderStep<Symbol!("config")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_config` and inserts its value into the record.
    fn build_config(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildConfig for __Context__
where
    __Context__: DefaultConfig,
    __Context__: BuildField<Symbol!("config"), Value = Config, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_config(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultConfig>::default_config(&__context__);
        <__Context__ as BuildField<
            Symbol!("config"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `open_database` operation.
pub trait OpenDatabase {
    ///The `open_database` operation.
    fn open_database(&self) -> Database;
}
impl<__Context__> OpenDatabase for __Context__ {
    fn open_database(&self) -> Database {
        Database
    }
}
///The builder step `build_database`, which inserts the value of `open_database`.
pub trait BuildDatabase: IsFieldBuilderStep<Symbol!("database")> {
    ///The partial record after this step.
    type Output;
    ///Runs `open_database` and inserts its value into the record.
    fn build_database(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildDatabase for __Context__
where
    __Context__: OpenDatabase,
    __Context__: BuildField<Symbol!("database"), Value = Database, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_database(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as OpenDatabase>::open_database(&__context__);
        <__Context__ as BuildField<
            Symbol!("database"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `empty_cache` operation.
pub trait EmptyCache {
    ///The `empty_cache` operation.
    fn empty_cache(&self) -> Cache;
}
impl<__Context__> EmptyCache for __Context__ {
    fn empty_cache(&self) -> Cache {
        Cache
    }
}
///The builder step `build_cache`, which inserts the value of `empty_cache`.
pub trait BuildCache: IsFieldBuilderStep<Symbol!("cache")> {
    ///The partial record after this step.
    type Output;
    ///Runs `empty_cache` and inserts its value into the record.
    fn build_cache(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildCache for __Context__
where
    __Context__: EmptyCache,
    __Context__: BuildField<Symbol!("cache"), Value = Cache, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_cache(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as EmptyCache>::empty_cache(&__context__);
        <__Context__ as BuildField<
            Symbol!("cache"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The composite builder `build_hidden`, which chains builder steps.
pub trait BuildHidden: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `build_hidden` composite builder step.
    fn build_hidden(self) -> Self::Output;
}
impl<__Context__, __Chain0Step0__, Built> BuildHidden for __Context__
where
    Self: BuildConfig<Output = __Chain0Step0__>,
    __Chain0Step0__: BuildDatabase<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn build_hidden(self) -> Self::Output {
        self.build_database().build_config()
    }
}
///The trait for the `first_config` operation.
pub trait FirstConfig {
    ///The `first_config` operation.
    fn first_config() -> Config;
}
impl<__Context__> FirstConfig for __Context__ {
    fn first_config() -> Config {
        Config
    }
}
///The builder step `init_config`, which inserts the value of `first_config`.
pub trait InitConfig: IsFieldBuilderStep<Symbol!("config")> {
    ///The partial record after this step.
    type Output;
    ///Runs `first_config` and inserts its value into the record.
    fn init_config() -> Self::Output;
}
impl<__Context__, __Output__> InitConfig for __Context__
where
    __Context__: FirstConfig + HasBuilder,
    <__Context__ as HasBuilder>::Builder: BuildField<
        Symbol!("config"),
        Value = Config,
        Output = __Output__,
    >,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn init_config() -> Self::Output {
        let __value__ = <__Context__ as FirstConfig>::first_config();
        let __context__ = <__Context__ as HasBuilder>::builder();
        <<__Context__ as HasBuilder>::Builder as BuildField<
            Symbol!("config"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The composite builder `load_app`, which chains builder steps.
pub trait LoadApp: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `load_app` composite builder step.
    fn load_app() -> Self::Output;
}
impl<__Context__, __Chain0Step0__, __Chain0Step1__, __Last__> LoadApp for __Context__
where
    Self: InitConfig<Output = __Chain0Step0__>,
    __Chain0Step0__: BuildDatabase<Output = __Chain0Step1__>,
    __Chain0Step1__: BuildCache<Output = __Last__>,
    __Last__: FinalizeBuild<Target = Self>,
{
    ///The record after the composite's steps.
    type Output = Self;
    fn load_app() -> Self::Output {
        let __built__: __Last__ = (move || -> __Last__ {
            Self::init_config().build_cache().build_database()
        })();
        <__Last__ as FinalizeBuild>::finalize_build(__built__)
    }
}
fn main() {}
