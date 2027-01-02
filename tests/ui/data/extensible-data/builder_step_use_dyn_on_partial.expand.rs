#![feature(prelude_import)]
//! A builder step that calls a component wired to `UseDyn` on a partial record.
//!
//! The `greeter` field holds `dyn DynGreeter<Service>`. `UseDyn` on the partial record needs a
//! trait object over the partial record, so the step fails even once `greeter` is built. The
//! call-site anchor types the receiver as the builder with `greeter` set, through `build_field`.
//! The block leads with `[CGP-E051]` and the trait object's unmet `DynGreeter` bound over the
//! partial record. The tree's hops through `CanGreet` and `UseDyn<Symbol!("greeter")>` name the
//! builder in words, while the bound names the partial record's generated type. The help says that
//! dyn providers are not supported on a partial context, such as the builder of `Service` with
//! `greeter` set.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::sync::Arc;
use cgp::core::component::{AsDyn, UseDyn};
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
///Dyn-compatible trait for [`CanGreet`]. A context stores a value of it in a field and wires [`GreeterComponent`] to `UseDyn`.
pub trait DynGreeter<__Context__> {
    fn greet(&self, __context__: &__Context__) -> String;
}
impl<__Context__, __Provider__> DynGreeter<__Context__> for AsDyn<__Provider__>
where
    __Provider__: Greeter<__Context__>,
{
    fn greet(&self, __context__: &__Context__) -> String {
        <__Provider__ as Greeter<__Context__>>::greet(__context__)
    }
}
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> String {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__, __Tag__, __Value__, __Dyn__> Greeter<__Context__> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynGreeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <__Dyn__ as DynGreeter<
            __Context__,
        >>::greet(
            ::core::ops::Deref::deref(
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
            ),
            __context__,
        )
    }
}
impl<
    __Context__,
    __Tag__,
    __Value__,
    __Dyn__,
> IsProviderFor<GreeterComponent, __Context__, ()> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynGreeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub struct Service {
    pub greeter: Arc<dyn DynGreeter<Service>>,
    pub banner: String,
}
impl HasField<Symbol!("greeter")> for Service {
    type Value = Arc<dyn DynGreeter<Service>>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("greeter")>,
    ) -> &Self::Value {
        &self.greeter
    }
}
impl HasFieldMut<Symbol!("greeter")> for Service {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("greeter")>,
    ) -> &mut Self::Value {
        &mut self.greeter
    }
}
impl HasField<Symbol!("banner")> for Service {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("banner")>,
    ) -> &Self::Value {
        &self.banner
    }
}
impl HasFieldMut<Symbol!("banner")> for Service {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("banner")>,
    ) -> &mut Self::Value {
        &mut self.banner
    }
}
impl HasFields for Service {
    type Fields = Struct! { greeter: Arc<dyn DynGreeter<Service>>, banner: String };
}
impl HasFieldsRef for Service {
    type FieldsRef<'__a> = Struct! { greeter: &'__a Arc<dyn DynGreeter<Service>>, banner: &'__a String }
    where
        Self: '__a;
}
impl FromFields for Service {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            greeter: __field_0__.value,
            banner: __field_1__.value,
        }
    }
}
impl ToFields for Service {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.greeter,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.banner,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for Service {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.greeter,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.banner,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`Service`].
pub struct __PartialService<__F0__: MapType, __F1__: MapType> {
    pub greeter: <__F0__ as MapType>::Map<Arc<dyn DynGreeter<Service>>>,
    pub banner: <__F1__ as MapType>::Map<String>,
}
impl HasBuilder for Service {
    type Builder = __PartialService<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialService {
            greeter: (),
            banner: (),
        }
    }
}
impl IntoBuilder for Service {
    type Builder = __PartialService<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialService {
            greeter: self.greeter,
            banner: self.banner,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialService<__F0__, __F1__> {
    type Target = Service;
}
impl FinalizeBuild for __PartialService<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Service {
            greeter: self.greeter,
            banner: self.banner,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("greeter"), __M2__> for __PartialService<__M1__, __F1__> {
    type Value = Arc<dyn DynGreeter<Service>>;
    type Mapper = __M1__;
    type Output = __PartialService<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("greeter")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.greeter,
            __PartialService {
                greeter: __value__,
                banner: self.banner,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("banner"), __M2__> for __PartialService<__F0__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialService<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("banner")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.banner,
            __PartialService {
                greeter: self.greeter,
                banner: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("greeter")>
for __PartialService<IsPresent, __F1__> {
    type Value = Arc<dyn DynGreeter<Service>>;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("greeter")>,
    ) -> &Self::Value {
        &self.greeter
    }
}
impl<__F0__: MapType> HasField<Symbol!("banner")>
for __PartialService<__F0__, IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("banner")>,
    ) -> &Self::Value {
        &self.banner
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialService<__F0__, __F1__> {
    type Delegate = Service;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialService<__F0__, __F1__>
where
    Service: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Service {
    type Delegate = UseDyn<Symbol!("greeter")>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Service
where
    UseDyn<Symbol!("greeter")>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
///The trait for the `make_banner` operation.
pub trait MakeBanner {
    ///The `make_banner` operation.
    fn make_banner(&self) -> String;
}
impl<__Context__> MakeBanner for __Context__
where
    Self: CanGreet,
{
    fn make_banner(&self) -> String {
        self.greet()
    }
}
///The builder step `build_banner`, which inserts the value of `make_banner`.
pub trait BuildBanner: IsFieldBuilderStep<Symbol!("banner")> {
    ///The partial record after this step.
    type Output;
    ///Runs `make_banner` and inserts its value into the record.
    fn build_banner(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildBanner for __Context__
where
    __Context__: MakeBanner,
    __Context__: BuildField<Symbol!("banner"), Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_banner(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as MakeBanner>::make_banner(&__context__);
        <__Context__ as BuildField<
            Symbol!("banner"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let greeter: Arc<dyn DynGreeter<Service>> = Arc::new(AsDyn::<GreetHello>::new());
    let _: Service = Service::builder()
        .build_field(PhantomData::<Symbol!("greeter")>, greeter)
        .build_banner()
        .finalize_build();
}
