#![feature(prelude_import)]
//! A builder output with a field the merged target does not declare.
//!
//! `BuildAndMergeOutputs<App, Product![BuildDb, BuildHttp]>` merges `Http { url, timeout }` into an
//! `App` without `timeout`. The walk follows the merge into the builder's `BuildField` for each field
//! and reads the one `App` lacks: ``[CGP-E001] missing field `timeout` on `App` ``. No help adds the
//! field, since a merge can still leave another field unset (see `build_and_merge_missing_field`).
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
use cgp::extra::dispatch::BuildAndMergeOutputs;
use cgp::extra::handler::{Computer, ComputerComponent};
use cgp::prelude::*;
pub struct Db {
    pub db_path: String,
}
impl HasField<Symbol!("db_path")> for Db {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("db_path")>,
    ) -> &Self::Value {
        &self.db_path
    }
}
impl HasFieldMut<Symbol!("db_path")> for Db {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("db_path")>,
    ) -> &mut Self::Value {
        &mut self.db_path
    }
}
impl HasFields for Db {
    type Fields = Struct! { db_path: String };
}
impl HasFieldsRef for Db {
    type FieldsRef<'__a> = Struct! { db_path: &'__a String }
    where
        Self: '__a;
}
impl FromFields for Db {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { db_path: __field_0__.value }
    }
}
impl ToFields for Db {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.db_path,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
impl ToFieldsRef for Db {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.db_path,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`Db`].
pub struct __PartialDb<__F0__: MapType> {
    pub db_path: <__F0__ as MapType>::Map<String>,
}
impl HasBuilder for Db {
    type Builder = __PartialDb<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialDb { db_path: () }
    }
}
impl IntoBuilder for Db {
    type Builder = __PartialDb<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialDb {
            db_path: self.db_path,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialDb<__F0__> {
    type Target = Db;
}
impl FinalizeBuild for __PartialDb<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Db { db_path: self.db_path }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("db_path"), __M2__>
for __PartialDb<__M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialDb<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("db_path")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.db_path, __PartialDb { db_path: __value__ })
    }
}
impl HasField<Symbol!("db_path")> for __PartialDb<IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("db_path")>,
    ) -> &Self::Value {
        &self.db_path
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialDb<__F0__> {
    type Delegate = Db;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialDb<__F0__>
where
    Db: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct BuildDb;
impl<Context, Code, Input> Computer<Context, Code, Input> for BuildDb {
    type Output = Db;
    fn compute(_context: &Context, _code: PhantomData<Code>, _input: Input) -> Db {
        Db { db_path: "db".into() }
    }
}
impl<Context, Code, Input> IsProviderFor<ComputerComponent, Context, (Code, Input)>
for BuildDb {}
pub struct BuildHttp;
impl<Context, Code, Input> Computer<Context, Code, Input> for BuildHttp {
    type Output = Http;
    fn compute(_context: &Context, _code: PhantomData<Code>, _input: Input) -> Http {
        Http::default()
    }
}
impl<Context, Code, Input> IsProviderFor<ComputerComponent, Context, (Code, Input)>
for BuildHttp {}
pub struct App {
    pub db_path: String,
    pub url: String,
}
impl HasField<Symbol!("db_path")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("db_path")>,
    ) -> &Self::Value {
        &self.db_path
    }
}
impl HasFieldMut<Symbol!("db_path")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("db_path")>,
    ) -> &mut Self::Value {
        &mut self.db_path
    }
}
impl HasField<Symbol!("url")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
    }
}
impl HasFieldMut<Symbol!("url")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &mut Self::Value {
        &mut self.url
    }
}
impl HasFields for App {
    type Fields = Struct! { db_path: String, url: String };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { db_path: &'__a String, url: &'__a String }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            db_path: __field_0__.value,
            url: __field_1__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.db_path,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.url,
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
                value: &self.db_path,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.url,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType, __F1__: MapType> {
    pub db_path: <__F0__ as MapType>::Map<String>,
    pub url: <__F1__ as MapType>::Map<String>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            db_path: (),
            url: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            db_path: self.db_path,
            url: self.url,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialApp<__F0__, __F1__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            db_path: self.db_path,
            url: self.url,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("db_path"), __M2__> for __PartialApp<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("db_path")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.db_path,
            __PartialApp {
                db_path: __value__,
                url: self.url,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("url"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("url")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.url,
            __PartialApp {
                db_path: self.db_path,
                url: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("db_path")> for __PartialApp<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("db_path")>,
    ) -> &Self::Value {
        &self.db_path
    }
}
impl<__F0__: MapType> HasField<Symbol!("url")> for __PartialApp<__F0__, IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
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
pub struct AppBuilder;
impl DelegateComponent<ComputerComponent> for AppBuilder {
    type Delegate = BuildAndMergeOutputs<App, Product![BuildDb, BuildHttp]>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ComputerComponent, __Context__, __Params__> for AppBuilder
where
    BuildAndMergeOutputs<
        App,
        Product![BuildDb, BuildHttp],
    >: IsProviderFor<ComputerComponent, __Context__, __Params__>,
{}
trait __CheckAppBuilder<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppBuilder<ComputerComponent, ((), ())> for AppBuilder {}
fn main() {}
pub struct Http {
    pub url: String,
    pub timeout: u64,
}
#[automatically_derived]
impl ::core::default::Default for Http {
    #[inline]
    fn default() -> Self {
        Http {
            url: ::core::default::Default::default(),
            timeout: ::core::default::Default::default(),
        }
    }
}
impl HasField<Symbol!("url")> for Http {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
    }
}
impl HasFieldMut<Symbol!("url")> for Http {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &mut Self::Value {
        &mut self.url
    }
}
impl HasField<Symbol!("timeout")> for Http {
    type Value = u64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("timeout")>,
    ) -> &Self::Value {
        &self.timeout
    }
}
impl HasFieldMut<Symbol!("timeout")> for Http {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("timeout")>,
    ) -> &mut Self::Value {
        &mut self.timeout
    }
}
impl HasFields for Http {
    type Fields = Struct! { url: String, timeout: u64 };
}
impl HasFieldsRef for Http {
    type FieldsRef<'__a> = Struct! { url: &'__a String, timeout: &'__a u64 }
    where
        Self: '__a;
}
impl FromFields for Http {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            url: __field_0__.value,
            timeout: __field_1__.value,
        }
    }
}
impl ToFields for Http {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.url,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.timeout,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for Http {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.url,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.timeout,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`Http`].
pub struct __PartialHttp<__F0__: MapType, __F1__: MapType> {
    pub url: <__F0__ as MapType>::Map<String>,
    pub timeout: <__F1__ as MapType>::Map<u64>,
}
impl HasBuilder for Http {
    type Builder = __PartialHttp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialHttp {
            url: (),
            timeout: (),
        }
    }
}
impl IntoBuilder for Http {
    type Builder = __PartialHttp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialHttp {
            url: self.url,
            timeout: self.timeout,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialHttp<__F0__, __F1__> {
    type Target = Http;
}
impl FinalizeBuild for __PartialHttp<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Http {
            url: self.url,
            timeout: self.timeout,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("url"), __M2__> for __PartialHttp<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialHttp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("url")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.url,
            __PartialHttp {
                url: __value__,
                timeout: self.timeout,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("timeout"), __M2__> for __PartialHttp<__F0__, __M1__> {
    type Value = u64;
    type Mapper = __M1__;
    type Output = __PartialHttp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("timeout")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.timeout,
            __PartialHttp {
                url: self.url,
                timeout: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("url")> for __PartialHttp<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("url")>,
    ) -> &Self::Value {
        &self.url
    }
}
impl<__F0__: MapType> HasField<Symbol!("timeout")> for __PartialHttp<__F0__, IsPresent> {
    type Value = u64;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("timeout")>,
    ) -> &Self::Value {
        &self.timeout
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialHttp<__F0__, __F1__> {
    type Delegate = Http;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialHttp<__F0__, __F1__>
where
    Http: IsProviderFor<__Component__, __Context__, __Params__>,
{}
