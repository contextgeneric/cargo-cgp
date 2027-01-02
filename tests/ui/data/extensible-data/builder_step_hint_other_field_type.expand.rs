#![feature(prelude_import)]
//! A builder step called before its field is set, beside a step for another struct's field of that
//! name.
//!
//! `build_database` reads `config` through an `#[implicit]` argument, and `App`'s builder does not
//! hold `config` yet. `build_config` inserts the `Config` that `App` stores. `build_settings`
//! inserts a `config` of type `Settings`, which only `Report` stores. The block leads with
//! ``[CGP-E051] field `config` of `App` is not set ``. Its help names `build_config` alone.
//! `build_settings` sets a `config` of another type, and `build_backup` sets another field of type
//! `Config`. `init_config` sets `config`, but it starts a build and cannot run on a builder.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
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
pub struct Settings {
    pub verbose: bool,
}
pub struct Database {
    pub url: String,
}
pub struct App {
    pub config: Config,
    pub backup: Config,
    pub database: Database,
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
impl HasField<Symbol!("backup")> for App {
    type Value = Config;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("backup")>,
    ) -> &Self::Value {
        &self.backup
    }
}
impl HasFieldMut<Symbol!("backup")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("backup")>,
    ) -> &mut Self::Value {
        &mut self.backup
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
impl HasFields for App {
    type Fields = Struct! { config: Config, backup: Config, database: Database };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, backup: &'__a Config, database: &'__a Database }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(
        Cons(__field_0__, Cons(__field_1__, Cons(__field_2__, Nil))): Self::Fields,
    ) -> Self {
        Self {
            config: __field_0__.value,
            backup: __field_1__.value,
            database: __field_2__.value,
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
                    value: self.backup,
                    phantom: ::core::marker::PhantomData,
                },
                Cons(
                    Field {
                        value: self.database,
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
                    value: &self.backup,
                    phantom: ::core::marker::PhantomData,
                },
                Cons(
                    Field {
                        value: &self.database,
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
    pub backup: <__F1__ as MapType>::Map<Config>,
    pub database: <__F2__ as MapType>::Map<Database>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            backup: (),
            database: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            backup: self.backup,
            database: self.database,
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
            backup: self.backup,
            database: self.database,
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
                backup: self.backup,
                database: self.database,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F2__: MapType,
> UpdateField<Symbol!("backup"), __M2__> for __PartialApp<__F0__, __M1__, __F2__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__, __F2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("backup")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.backup,
            __PartialApp {
                config: self.config,
                backup: __value__,
                database: self.database,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("database"), __M2__> for __PartialApp<__F0__, __F1__, __M1__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __F1__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("database")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.database,
            __PartialApp {
                config: self.config,
                backup: self.backup,
                database: __value__,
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
impl<__F0__: MapType, __F2__: MapType> HasField<Symbol!("backup")>
for __PartialApp<__F0__, IsPresent, __F2__> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("backup")>,
    ) -> &Self::Value {
        &self.backup
    }
}
impl<__F0__: MapType, __F1__: MapType> HasField<Symbol!("database")>
for __PartialApp<__F0__, __F1__, IsPresent> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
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
pub struct Report {
    pub config: Settings,
}
impl HasField<Symbol!("config")> for Report {
    type Value = Settings;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl HasFieldMut<Symbol!("config")> for Report {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &mut Self::Value {
        &mut self.config
    }
}
impl HasFields for Report {
    type Fields = Struct! { config: Settings };
}
impl HasFieldsRef for Report {
    type FieldsRef<'__a> = Struct! { config: &'__a Settings }
    where
        Self: '__a;
}
impl FromFields for Report {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { config: __field_0__.value }
    }
}
impl ToFields for Report {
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
impl ToFieldsRef for Report {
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
///The partial builder for [`Report`].
pub struct __PartialReport<__F0__: MapType> {
    pub config: <__F0__ as MapType>::Map<Settings>,
}
impl HasBuilder for Report {
    type Builder = __PartialReport<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialReport { config: () }
    }
}
impl IntoBuilder for Report {
    type Builder = __PartialReport<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialReport {
            config: self.config,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialReport<__F0__> {
    type Target = Report;
}
impl FinalizeBuild for __PartialReport<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Report { config: self.config }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("config"), __M2__>
for __PartialReport<__M1__> {
    type Value = Settings;
    type Mapper = __M1__;
    type Output = __PartialReport<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.config,
            __PartialReport {
                config: __value__,
            },
        )
    }
}
impl HasField<Symbol!("config")> for __PartialReport<IsPresent> {
    type Value = Settings;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialReport<__F0__> {
    type Delegate = Report;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialReport<__F0__>
where
    Report: IsProviderFor<__Component__, __Context__, __Params__>,
{}
///The trait for the `default_config` operation.
pub trait DefaultConfig {
    ///The `default_config` operation.
    fn default_config(&self) -> Config;
}
impl<__Context__> DefaultConfig for __Context__ {
    fn default_config(&self) -> Config {
        Config {
            url: "db://main".to_owned(),
        }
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
///The trait for the `default_backup` operation.
pub trait DefaultBackup {
    ///The `default_backup` operation.
    fn default_backup(&self) -> Config;
}
impl<__Context__> DefaultBackup for __Context__ {
    fn default_backup(&self) -> Config {
        Config {
            url: "db://backup".to_owned(),
        }
    }
}
///The builder step `build_backup`, which inserts the value of `default_backup`.
pub trait BuildBackup: IsFieldBuilderStep<Symbol!("backup")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_backup` and inserts its value into the record.
    fn build_backup(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildBackup for __Context__
where
    __Context__: DefaultBackup,
    __Context__: BuildField<Symbol!("backup"), Value = Config, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_backup(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultBackup>::default_backup(&__context__);
        <__Context__ as BuildField<
            Symbol!("backup"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `parse_config` operation.
pub trait ParseConfig {
    ///The `parse_config` operation.
    fn parse_config(url: &str) -> Config;
}
impl<__Context__> ParseConfig for __Context__ {
    fn parse_config(url: &str) -> Config {
        Config { url: url.to_owned() }
    }
}
///The builder step `init_config`, which inserts the value of `parse_config`.
pub trait InitConfig: IsFieldBuilderStep<Symbol!("config")> {
    ///The partial record after this step.
    type Output;
    ///Runs `parse_config` and inserts its value into the record.
    fn init_config(__arg0__: &str) -> Self::Output;
}
impl<__Context__, __Output__> InitConfig for __Context__
where
    __Context__: ParseConfig + HasBuilder,
    <__Context__ as HasBuilder>::Builder: BuildField<
        Symbol!("config"),
        Value = Config,
        Output = __Output__,
    >,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn init_config(__arg0__: &str) -> Self::Output {
        let __value__ = <__Context__ as ParseConfig>::parse_config(__arg0__);
        let __context__ = <__Context__ as HasBuilder>::builder();
        <<__Context__ as HasBuilder>::Builder as BuildField<
            Symbol!("config"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `default_settings` operation.
pub trait DefaultSettings {
    ///The `default_settings` operation.
    fn default_settings(&self) -> Settings;
}
impl<__Context__> DefaultSettings for __Context__ {
    fn default_settings(&self) -> Settings {
        Settings { verbose: false }
    }
}
///The builder step `build_settings`, which inserts the value of `default_settings`.
pub trait BuildSettings: IsFieldBuilderStep<Symbol!("config")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_settings` and inserts its value into the record.
    fn build_settings(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildSettings for __Context__
where
    __Context__: DefaultSettings,
    __Context__: BuildField<Symbol!("config"), Value = Settings, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_settings(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultSettings>::default_settings(&__context__);
        <__Context__ as BuildField<
            Symbol!("config"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `connect_database` operation.
pub trait ConnectDatabase {
    ///The `connect_database` operation.
    fn connect_database(&self) -> Database;
}
impl<__Context__> ConnectDatabase for __Context__
where
    Self: HasField<Symbol!("config"), Value = Config>,
{
    fn connect_database(&self) -> Database {
        let config: &Config = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("config")>,
        );
        Database {
            url: config.url.clone(),
        }
    }
}
///The builder step `build_database`, which inserts the value of `connect_database`.
pub trait BuildDatabase: IsFieldBuilderStep<Symbol!("database")> {
    ///The partial record after this step.
    type Output;
    ///Runs `connect_database` and inserts its value into the record.
    fn build_database(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildDatabase for __Context__
where
    __Context__: ConnectDatabase,
    __Context__: BuildField<Symbol!("database"), Value = Database, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_database(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as ConnectDatabase>::connect_database(&__context__);
        <__Context__ as BuildField<
            Symbol!("database"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _: Report = Report::builder().build_settings().finalize_build();
    let _: App = App::init_config("db://main")
        .build_backup()
        .build_database()
        .finalize_build();
    let _: App = App::builder()
        .build_database()
        .build_config()
        .build_backup()
        .finalize_build();
}
