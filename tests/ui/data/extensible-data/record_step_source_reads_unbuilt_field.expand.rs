#![feature(prelude_import)]
//! A record step whose source reads a field that no earlier step built.
//!
//! `open_storage` reads `#[implicit] config: &Config`, and `build_storage` runs before
//! `build_config`. The call-site anchor types `App::builder()` as the partial record and walks the
//! step on it. The block leads with ``[CGP-E051] field `config` of `App` is not set ``. Its help
//! names `build_config` to run first.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Config {
    pub name: String,
}
#[automatically_derived]
impl ::core::clone::Clone for Config {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        Config {
            name: ::core::clone::Clone::clone(&self.name),
        }
    }
}
pub struct Database {
    pub url: String,
}
pub struct Cache {
    pub capacity: u32,
}
pub struct Storage {
    pub database: Database,
    pub cache: Cache,
}
impl HasField<Symbol!("database")> for Storage {
    type Value = Database;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl HasFieldMut<Symbol!("database")> for Storage {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &mut Self::Value {
        &mut self.database
    }
}
impl HasField<Symbol!("cache")> for Storage {
    type Value = Cache;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
    }
}
impl HasFieldMut<Symbol!("cache")> for Storage {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &mut Self::Value {
        &mut self.cache
    }
}
impl HasFields for Storage {
    type Fields = Struct! { database: Database, cache: Cache };
}
impl HasFieldsRef for Storage {
    type FieldsRef<'__a> = Struct! { database: &'__a Database, cache: &'__a Cache }
    where
        Self: '__a;
}
impl FromFields for Storage {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            database: __field_0__.value,
            cache: __field_1__.value,
        }
    }
}
impl ToFields for Storage {
    fn to_fields(self) -> Self::Fields {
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
        )
    }
}
///The partial builder for [`Storage`].
pub struct __PartialStorage<__F0__: MapType, __F1__: MapType> {
    pub database: <__F0__ as MapType>::Map<Database>,
    pub cache: <__F1__ as MapType>::Map<Cache>,
}
impl HasBuilder for Storage {
    type Builder = __PartialStorage<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialStorage {
            database: (),
            cache: (),
        }
    }
}
impl IntoBuilder for Storage {
    type Builder = __PartialStorage<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialStorage {
            database: self.database,
            cache: self.cache,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialStorage<__F0__, __F1__> {
    type Target = Storage;
}
impl FinalizeBuild for __PartialStorage<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Storage {
            database: self.database,
            cache: self.cache,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("database"), __M2__> for __PartialStorage<__M1__, __F1__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialStorage<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("database")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.database,
            __PartialStorage {
                database: __value__,
                cache: self.cache,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("cache"), __M2__> for __PartialStorage<__F0__, __M1__> {
    type Value = Cache;
    type Mapper = __M1__;
    type Output = __PartialStorage<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("cache")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.cache,
            __PartialStorage {
                database: self.database,
                cache: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("database")>
for __PartialStorage<IsPresent, __F1__> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl<__F0__: MapType> HasField<Symbol!("cache")>
for __PartialStorage<__F0__, IsPresent> {
    type Value = Cache;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialStorage<__F0__, __F1__> {
    type Delegate = Storage;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialStorage<__F0__, __F1__>
where
    Storage: IsProviderFor<__Component__, __Context__, __Params__>,
{}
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
        Config { name: "main".to_owned() }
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
impl<__Context__> OpenStorage for __Context__
where
    Self: HasField<Symbol!("config"), Value = Config>,
{
    fn open_storage(&self) -> Storage {
        let config: &Config = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("config")>,
        );
        Storage {
            database: Database {
                url: ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("db://{0}", config.name))
                }),
            },
            cache: Cache { capacity: 16 },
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
fn main() {
    let _: App = App::builder().build_storage().build_config().finalize_build();
}
