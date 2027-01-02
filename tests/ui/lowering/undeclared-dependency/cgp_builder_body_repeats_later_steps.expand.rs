#![feature(prelude_import)]
//! `#[cgp_builder]` bodies that call a step of their chain a second time, later than its first one.
//!
//! `repeat_middle` repeats the second step at once, and `repeat_last` the last one.
//! `repeat_first_later` runs another step in between. Each `[CGP-E072]` says that the step has run,
//! and its help removes the second call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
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
///The composite builder `repeat_middle`, which chains builder steps.
pub trait RepeatMiddle: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `repeat_middle` composite builder step.
    fn repeat_middle(self) -> Self::Output;
}
impl<__Context__, WithConfig, WithDatabase, Built> RepeatMiddle for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = WithDatabase>,
    WithDatabase: BuildCache<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn repeat_middle(self) -> Self::Output {
        self.build_config().build_database().build_database().build_cache()
    }
}
///The composite builder `repeat_last`, which chains builder steps.
pub trait RepeatLast: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `repeat_last` composite builder step.
    fn repeat_last(self) -> Self::Output;
}
impl<__Context__, WithConfig, WithDatabase, Built> RepeatLast for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = WithDatabase>,
    WithDatabase: BuildCache<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn repeat_last(self) -> Self::Output {
        self.build_config().build_database().build_cache().build_cache()
    }
}
///The composite builder `repeat_first_later`, which chains builder steps.
pub trait RepeatFirstLater: IsCompositeBuilderStep {
    ///The record after the composite's steps.
    type Output;
    ///The `repeat_first_later` composite builder step.
    fn repeat_first_later(self) -> Self::Output;
}
impl<__Context__, WithConfig, WithDatabase, Built> RepeatFirstLater for __Context__
where
    Self: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = WithDatabase>,
    WithDatabase: BuildCache<Output = Built>,
{
    ///The record after the composite's steps.
    type Output = Built;
    fn repeat_first_later(self) -> Self::Output {
        self.build_config().build_database().build_config().build_cache()
    }
}
fn main() {}
