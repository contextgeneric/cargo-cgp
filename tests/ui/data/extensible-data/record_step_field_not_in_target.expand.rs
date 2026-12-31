#![feature(prelude_import)]
//! A record step whose record holds a field that the target context lacks.
//!
//! `Storage` holds `database` and `logger`, and `App` holds only `database`. `build_storage`
//! inserts every field of `Storage`. The call-site anchor types `App::builder()` as the partial
//! record and walks the step on it. The block leads with
//! ``[CGP-E051] missing field `logger` on `App` ``, through `CanBuildFrom<Storage>` and the
//! `BuildField` for `logger`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Database {
    pub url: String,
}
pub struct Logger {
    pub level: u8,
}
pub struct Storage {
    pub database: Database,
    pub logger: Logger,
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
impl HasField<Symbol!("logger")> for Storage {
    type Value = Logger;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("logger")>,
    ) -> &Self::Value {
        &self.logger
    }
}
impl HasFieldMut<Symbol!("logger")> for Storage {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("logger")>,
    ) -> &mut Self::Value {
        &mut self.logger
    }
}
impl HasFields for Storage {
    type Fields = Struct! { database: Database, logger: Logger };
}
impl HasFieldsRef for Storage {
    type FieldsRef<'__a> = Struct! { database: &'__a Database, logger: &'__a Logger }
    where
        Self: '__a;
}
impl FromFields for Storage {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            database: __field_0__.value,
            logger: __field_1__.value,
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
                    value: self.logger,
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
                    value: &self.logger,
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
    pub logger: <__F1__ as MapType>::Map<Logger>,
}
impl HasBuilder for Storage {
    type Builder = __PartialStorage<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialStorage {
            database: (),
            logger: (),
        }
    }
}
impl IntoBuilder for Storage {
    type Builder = __PartialStorage<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialStorage {
            database: self.database,
            logger: self.logger,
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
            logger: self.logger,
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
                logger: self.logger,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("logger"), __M2__> for __PartialStorage<__F0__, __M1__> {
    type Value = Logger;
    type Mapper = __M1__;
    type Output = __PartialStorage<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("logger")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.logger,
            __PartialStorage {
                database: self.database,
                logger: __value__,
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
impl<__F0__: MapType> HasField<Symbol!("logger")>
for __PartialStorage<__F0__, IsPresent> {
    type Value = Logger;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("logger")>,
    ) -> &Self::Value {
        &self.logger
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
    pub database: Database,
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
    type Fields = Struct! { database: Database };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { database: &'__a Database }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self {
            database: __field_0__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.database,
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
                value: &self.database,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType> {
    pub database: <__F0__ as MapType>::Map<Database>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { database: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            database: self.database,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialApp<__F0__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App { database: self.database }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("database"), __M2__>
for __PartialApp<__M1__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("database")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.database,
            __PartialApp {
                database: __value__,
            },
        )
    }
}
impl HasField<Symbol!("database")> for __PartialApp<IsPresent> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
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
///The trait for the `open_storage` operation.
pub trait OpenStorage {
    ///The `open_storage` operation.
    fn open_storage(&self) -> Storage;
}
impl<__Context__> OpenStorage for __Context__ {
    fn open_storage(&self) -> Storage {
        Storage {
            database: Database {
                url: "db://main".to_owned(),
            },
            logger: Logger { level: 1 },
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
    let _: App = App::builder().build_storage().finalize_build();
}
