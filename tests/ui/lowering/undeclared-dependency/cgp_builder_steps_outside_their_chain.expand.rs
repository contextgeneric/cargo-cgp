#![feature(prelude_import)]
//! `#[cgp_builder]` bodies that call a step where no chain leads to it.
//!
//! `build_either` calls a step of the second chain within the first one. `build_past_the_end` calls
//! it after the last step, whose output both chains share. `build_beside` calls a step on a
//! parameter that is in no chain, and `build_through_its_output` through the type that the step
//! gives. No other call can come before these, and none has run twice. So the tool keeps rustc's
//! errors, whose helps add bounds and never say that the chain has the step elsewhere.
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
pub struct Log;
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
    pub log: Log,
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
impl HasField<Symbol!("log")> for App {
    type Value = Log;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("log")>,
    ) -> &Self::Value {
        &self.log
    }
}
impl HasFieldMut<Symbol!("log")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("log")>,
    ) -> &mut Self::Value {
        &mut self.log
    }
}
impl HasFields for App {
    type Fields = Struct! { config: Config, database: Database, cache: Cache, log: Log };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, database: &'__a Database, cache: &'__a Cache, log: &'__a Log }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(
        Cons(
            __field_0__,
            Cons(__field_1__, Cons(__field_2__, Cons(__field_3__, Nil))),
        ): Self::Fields,
    ) -> Self {
        Self {
            config: __field_0__.value,
            database: __field_1__.value,
            cache: __field_2__.value,
            log: __field_3__.value,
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
                    Cons(
                        Field {
                            value: self.log,
                            phantom: ::core::marker::PhantomData,
                        },
                        Nil,
                    ),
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
                    Cons(
                        Field {
                            value: &self.log,
                            phantom: ::core::marker::PhantomData,
                        },
                        Nil,
                    ),
                ),
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
> {
    pub config: <__F0__ as MapType>::Map<Config>,
    pub database: <__F1__ as MapType>::Map<Database>,
    pub cache: <__F2__ as MapType>::Map<Cache>,
    pub log: <__F3__ as MapType>::Map<Log>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing, IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            database: (),
            cache: (),
            log: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent, IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            database: self.database,
            cache: self.cache,
            log: self.log,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType, __F3__: MapType> PartialData
for __PartialApp<__F0__, __F1__, __F2__, __F3__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent, IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            config: self.config,
            database: self.database,
            cache: self.cache,
            log: self.log,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
> UpdateField<Symbol!("config"), __M2__>
for __PartialApp<__M1__, __F1__, __F2__, __F3__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__, __F2__, __F3__>;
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
                log: self.log,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F2__: MapType,
    __F3__: MapType,
> UpdateField<Symbol!("database"), __M2__>
for __PartialApp<__F0__, __M1__, __F2__, __F3__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__, __F2__, __F3__>;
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
                log: self.log,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F3__: MapType,
> UpdateField<Symbol!("cache"), __M2__>
for __PartialApp<__F0__, __F1__, __M1__, __F3__> {
    type Value = Cache;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __F1__, __M2__, __F3__>;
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
                log: self.log,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("log"), __M2__> for __PartialApp<__F0__, __F1__, __F2__, __M1__> {
    type Value = Log;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __F1__, __F2__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("log")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.log,
            __PartialApp {
                config: self.config,
                database: self.database,
                cache: self.cache,
                log: __value__,
            },
        )
    }
}
impl<__F1__: MapType, __F2__: MapType, __F3__: MapType> HasField<Symbol!("config")>
for __PartialApp<IsPresent, __F1__, __F2__, __F3__> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType, __F2__: MapType, __F3__: MapType> HasField<Symbol!("database")>
for __PartialApp<__F0__, IsPresent, __F2__, __F3__> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl<__F0__: MapType, __F1__: MapType, __F3__: MapType> HasField<Symbol!("cache")>
for __PartialApp<__F0__, __F1__, IsPresent, __F3__> {
    type Value = Cache;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
    }
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> HasField<Symbol!("log")>
for __PartialApp<__F0__, __F1__, __F2__, IsPresent> {
    type Value = Log;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("log")>,
    ) -> &Self::Value {
        &self.log
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialApp<__F0__, __F1__, __F2__, __F3__> {
    type Delegate = App;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialApp<__F0__, __F1__, __F2__, __F3__>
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
///The trait for the `open_log` operation.
pub trait OpenLog {
    ///The `open_log` operation.
    fn open_log(&self) -> Log;
}
impl<__Context__> OpenLog for __Context__ {
    fn open_log(&self) -> Log {
        Log
    }
}
///The builder step `build_log`, which inserts the value of `open_log`.
pub trait BuildLog: IsFieldBuilderStep<Symbol!("log")> {
    ///The partial record after this step.
    type Output;
    ///Runs `open_log` and inserts its value into the record.
    fn build_log(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildLog for __Context__
where
    __Context__: OpenLog,
    __Context__: BuildField<Symbol!("log"), Value = Log, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_log(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as OpenLog>::open_log(&__context__);
        <__Context__ as BuildField<
            Symbol!("log"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The composite builder `build_either`, which chains builder steps.
pub trait BuildEither: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `build_either` composite builder step.
    fn build_either(self, config_first: bool) -> Self::Output;
}
impl<__Context__, WithConfig, Built, WithCache> BuildEither for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = Built>,
    Self: BuildCache<Output = WithCache>,
    WithCache: BuildLog<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn build_either(self, config_first: bool) -> Self::Output {
        if config_first {
            self.build_config().build_log()
        } else {
            self.build_cache().build_log()
        }
    }
}
///The composite builder `build_past_the_end`, which chains builder steps.
pub trait BuildPastTheEnd: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `build_past_the_end` composite builder step.
    fn build_past_the_end(self, config_first: bool) -> Self::Output;
}
impl<__Context__, WithConfig, Built, WithCache> BuildPastTheEnd for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = Built>,
    Self: BuildCache<Output = WithCache>,
    WithCache: BuildLog<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn build_past_the_end(self, config_first: bool) -> Self::Output {
        if config_first {
            self.build_config().build_database().build_log()
        } else {
            self.build_cache().build_log()
        }
    }
}
///The composite builder `build_beside`, which chains builder steps.
pub trait BuildBeside<Extra>: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `build_beside` composite builder step.
    fn build_beside(self, extra: Extra) -> Self::Output;
}
impl<__Context__, Extra, WithConfig, Built> BuildBeside<Extra> for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn build_beside(self, extra: Extra) -> Self::Output {
        extra.build_database();
        self.build_config().build_database()
    }
}
///The composite builder `build_through_its_output`, which chains builder steps.
pub trait BuildThroughItsOutput: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `build_through_its_output` composite builder step.
    fn build_through_its_output(self) -> Self::Output;
}
impl<__Context__, WithConfig, Built> BuildThroughItsOutput for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn build_through_its_output(self) -> Self::Output {
        WithConfig::build_config(self).build_database()
    }
}
fn main() {}
