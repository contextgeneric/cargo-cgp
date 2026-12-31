#![feature(prelude_import)]
//! A builder step whose source function needs a component the record does not wire.
//!
//! The partial record forwards every component to `App`. `App`'s table lacks `AuditorComponent`, so
//! the step's method does not apply. The call-site anchor types `App::builder()` as the partial
//! record and walks the step on it. The tree reaches `CanAudit` on the builder of `App`, named in
//! words, whose lookup forwards to `App`. The walk then continues with `App` as its context. The
//! block leads with ``[CGP-E051] missing wiring for `AuditorComponent` on `App` ``, with the help
//! to wire it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Cache {
    pub size: usize,
}
pub struct App {
    pub cache: Cache,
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
    type Fields = Struct! { cache: Cache };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { cache: &'__a Cache }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { cache: __field_0__.value }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.cache,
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
                value: &self.cache,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType> {
    pub cache: <__F0__ as MapType>::Map<Cache>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { cache: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp { cache: self.cache }
    }
}
impl<__F0__: MapType> PartialData for __PartialApp<__F0__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App { cache: self.cache }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("cache"), __M2__>
for __PartialApp<__M1__> {
    type Value = Cache;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("cache")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.cache, __PartialApp { cache: __value__ })
    }
}
impl HasField<Symbol!("cache")> for __PartialApp<IsPresent> {
    type Value = Cache;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("cache")>,
    ) -> &Self::Value {
        &self.cache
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
pub trait CanAudit {
    fn audit(&self) -> usize;
}
impl<__Context__> CanAudit for __Context__
where
    __Context__: Auditor<__Context__>,
{
    fn audit(&self) -> usize {
        <__Context__ as Auditor<__Context__>>::audit(self)
    }
}
///Provider trait for [`CanAudit`]. A provider imports this trait's component key, [`AuditorComponent`], beside it.
pub trait Auditor<__Context__>: IsProviderFor<AuditorComponent, __Context__, ()> {
    fn audit(__context__: &__Context__) -> usize;
}
impl<__Provider__, __Context__> Auditor<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AuditorComponent>
        + IsProviderFor<AuditorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AuditorComponent,
    >>::Delegate: Auditor<__Context__>,
{
    fn audit(__context__: &__Context__) -> usize {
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
    fn audit(__context__: &__Context__) -> usize {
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
    fn audit(__context__: &__Context__) -> usize {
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
///The trait for the `make_audited_cache` operation.
pub trait MakeAuditedCache {
    ///The `make_audited_cache` operation.
    fn make_audited_cache(&self) -> Cache;
}
impl<__Context__> MakeAuditedCache for __Context__
where
    Self: CanAudit,
{
    fn make_audited_cache(&self) -> Cache {
        Cache { size: self.audit() }
    }
}
///The builder step `build_audited_cache`, which inserts the value of `make_audited_cache`.
pub trait BuildAuditedCache: IsFieldBuilderStep<Symbol!("cache")> {
    ///The partial record after this step.
    type Output;
    ///Runs `make_audited_cache` and inserts its value into the record.
    fn build_audited_cache(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildAuditedCache for __Context__
where
    __Context__: MakeAuditedCache,
    __Context__: BuildField<Symbol!("cache"), Value = Cache, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_audited_cache(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as MakeAuditedCache>::make_audited_cache(
            &__context__,
        );
        <__Context__ as BuildField<
            Symbol!("cache"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _: App = App::builder().build_audited_cache().finalize_build();
}
