#![feature(prelude_import)]
//! A builder step whose source fails for two causes of different kinds.
//!
//! `make_cache` reads `config` before any step sets it. It also calls `CanAudit`, which `App` does
//! not wire. The causes differ in kind, so the headline keeps the class sentence with their count.
//! The headline names the step `BuildCache` and the builder of `App` in words, under `[CGP-E051]`.
//! The tree reaches the missing `AuditorComponent` on `App` through the partial record's
//! forwarding, and reads the unset `config` as ``[CGP-E119] field `config` of `App` is not set ``.
//! None of the program's steps sets `config`, so only the wiring has a help.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub struct Config;
pub struct Cache;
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
pub trait CanAudit {
    fn audit(&self);
}
impl<__Context__> CanAudit for __Context__
where
    __Context__: Auditor<__Context__>,
{
    fn audit(&self) {
        <__Context__ as Auditor<__Context__>>::audit(self)
    }
}
///Provider trait for [`CanAudit`]. A provider imports this trait's component key, [`AuditorComponent`], beside it.
pub trait Auditor<__Context__>: IsProviderFor<AuditorComponent, __Context__, ()> {
    fn audit(__context__: &__Context__);
}
impl<__Provider__, __Context__> Auditor<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AuditorComponent>
        + IsProviderFor<AuditorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AuditorComponent,
    >>::Delegate: Auditor<__Context__>,
{
    fn audit(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            AuditorComponent,
        >>::Delegate as Auditor<__Context__>>::audit(__context__)
    }
}
///Component marker for [`CanAudit`].
pub struct AuditorComponent;
impl<__Context__> Auditor<__Context__> for UseContext
where
    __Context__: CanAudit,
{
    fn audit(__context__: &__Context__) {
        <__Context__ as CanAudit>::audit(__context__)
    }
}
impl<__Context__> IsProviderFor<AuditorComponent, __Context__, ()> for UseContext
where
    __Context__: CanAudit,
{}
impl<__Context__, __Components__, __Path__> Auditor<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Auditor<__Context__>,
{
    fn audit(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Auditor<__Context__>>::audit(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AuditorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AuditorComponent, __Context__, ()>
        + Auditor<__Context__>,
{}
///The trait for the `make_cache` operation.
pub trait MakeCache {
    ///The `make_cache` operation.
    fn make_cache(&self) -> Cache;
}
impl<__Context__> MakeCache for __Context__
where
    Self: CanAudit,
    Self: HasField<Symbol!("config"), Value = Config>,
{
    fn make_cache(&self) -> Cache {
        let config: &Config = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("config")>,
        );
        let _ = config;
        self.audit();
        Cache
    }
}
///The builder step `build_cache`, which inserts the value of `make_cache`.
pub trait BuildCache: IsFieldBuilderStep<Symbol!("cache")> {
    ///The partial record after this step.
    type Output;
    ///Runs `make_cache` and inserts its value into the record.
    fn build_cache(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildCache for __Context__
where
    __Context__: MakeCache,
    __Context__: BuildField<Symbol!("cache"), Value = Cache, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_cache(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as MakeCache>::make_cache(&__context__);
        <__Context__ as BuildField<
            Symbol!("cache"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = App::builder().build_cache();
}
