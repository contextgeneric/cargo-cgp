#![feature(prelude_import)]
//! An unset field that a field step and a record step both set, read too early twice.
//!
//! Concern: the step helps of an unset field had fixtures only for field steps, and only for a
//! field that a step's source reads. Handled: a record step whose record holds the field is listed
//! beside the field step. The `UpdateField` cause of a `take_field` lists them too.
//! `build_database` reads `config` before any step sets it, and a `take_field` takes `config` out
//! of an empty builder. `build_config` sets `config`, and so does `build_storage`. Its record
//! `Storage` holds `config`. The two failures share their root cause, so they coalesce into one
//! block. It leads with ``[CGP-E051] field `config` of `App` is not set ``, with a tree for each
//! call. Both routes name the two steps, so the block keeps their help.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder, TakeField};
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
pub struct Database {
    pub url: String,
}
pub struct Storage {
    pub config: Config,
}
impl HasField<Symbol!("config")> for Storage {
    type Value = Config;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl HasFieldMut<Symbol!("config")> for Storage {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &mut Self::Value {
        &mut self.config
    }
}
impl HasFields for Storage {
    type Fields = Struct! { config: Config };
}
impl HasFieldsRef for Storage {
    type FieldsRef<'__a> = Struct! { config: &'__a Config }
    where
        Self: '__a;
}
impl FromFields for Storage {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { config: __field_0__.value }
    }
}
impl ToFields for Storage {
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
impl ToFieldsRef for Storage {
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
///The partial builder for [`Storage`].
pub struct __PartialStorage<__F0__: MapType> {
    pub config: <__F0__ as MapType>::Map<Config>,
}
impl HasBuilder for Storage {
    type Builder = __PartialStorage<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialStorage { config: () }
    }
}
impl IntoBuilder for Storage {
    type Builder = __PartialStorage<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialStorage {
            config: self.config,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialStorage<__F0__> {
    type Target = Storage;
}
impl FinalizeBuild for __PartialStorage<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Storage { config: self.config }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("config"), __M2__>
for __PartialStorage<__M1__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialStorage<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.config,
            __PartialStorage {
                config: __value__,
            },
        )
    }
}
impl HasField<Symbol!("config")> for __PartialStorage<IsPresent> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialStorage<__F0__> {
    type Delegate = Storage;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialStorage<__F0__>
where
    Storage: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct App {
    pub config: Config,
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
    type Fields = Struct! { config: Config, database: Database };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, database: &'__a Database }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            config: __field_0__.value,
            database: __field_1__.value,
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
                    value: &self.database,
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
    pub database: <__F1__ as MapType>::Map<Database>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            database: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            database: self.database,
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
            database: self.database,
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
                database: self.database,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("database"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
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
impl<__F0__: MapType> HasField<Symbol!("database")> for __PartialApp<__F0__, IsPresent> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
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
///The trait for the `open_storage` operation.
pub trait OpenStorage {
    ///The `open_storage` operation.
    fn open_storage(&self) -> Storage;
}
impl<__Context__> OpenStorage for __Context__ {
    fn open_storage(&self) -> Storage {
        Storage {
            config: Config {
                url: "db://storage".to_owned(),
            },
        }
    }
}
///The builder step `build_storage`, which inserts the value of `open_storage`.
pub trait BuildStorage: IsRecordBuilderStep<Storage> {
    ///The partial record after this step.
    type Output;
    ///Runs `open_storage` and inserts its value into the record.
    fn build_storage(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildStorage for __Context__
where
    __Context__: OpenStorage,
    __Context__: CanBuildFrom<Storage, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_storage(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as OpenStorage>::open_storage(&__context__);
        <__Context__ as CanBuildFrom<Storage>>::build_from(__context__, __value__)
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
    let _: App = App::builder().build_database().build_config().finalize_build();
    let _ = App::builder().take_field(PhantomData::<Symbol!("config")>);
}
