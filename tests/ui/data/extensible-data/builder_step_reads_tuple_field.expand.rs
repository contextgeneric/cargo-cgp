#![feature(prelude_import)]
//! A builder step on a tuple struct that reads a field by its position before it is set.
//!
//! `build_name` reads the field `0` of `Server` through a getter wired to `Index<0>`, and the
//! builder does not hold it. The block leads with ``[CGP-E051] field `0` of `Server` is not set ``.
//! Its `help` names `build_port`, which sets the field by the same position.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::UseField;
use cgp::core::field::traits::HasBuilder;
use cgp::core::field::types::Index;
use cgp::prelude::*;
pub struct Server(pub u16, pub String);
impl HasField<Index<0>> for Server {
    type Value = u16;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl HasFieldMut<Index<0>> for Server {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<0>>,
    ) -> &mut Self::Value {
        &mut self.0
    }
}
impl HasField<Index<1>> for Server {
    type Value = String;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<1>>) -> &Self::Value {
        &self.1
    }
}
impl HasFieldMut<Index<1>> for Server {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<1>>,
    ) -> &mut Self::Value {
        &mut self.1
    }
}
impl HasFields for Server {
    type Fields = Struct!(u16, String);
}
impl HasFieldsRef for Server {
    type FieldsRef<'__a> = Struct!(&'__a u16, &'__a String) where Self: '__a;
}
impl FromFields for Server {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self(__field_0__.value, __field_1__.value)
    }
}
impl ToFields for Server {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.0,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.1,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for Server {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.0,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.1,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`Server`].
pub struct __PartialServer<__F0__: MapType, __F1__: MapType>(
    pub <__F0__ as MapType>::Map<u16>,
    pub <__F1__ as MapType>::Map<String>,
);
impl HasBuilder for Server {
    type Builder = __PartialServer<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialServer { 0: (), 1: () }
    }
}
impl IntoBuilder for Server {
    type Builder = __PartialServer<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialServer {
            0: self.0,
            1: self.1,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialServer<__F0__, __F1__> {
    type Target = Server;
}
impl FinalizeBuild for __PartialServer<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Server { 0: self.0, 1: self.1 }
    }
}
impl<__M1__: MapType, __M2__: MapType, __F1__: MapType> UpdateField<Index<0>, __M2__>
for __PartialServer<__M1__, __F1__> {
    type Value = u16;
    type Mapper = __M1__;
    type Output = __PartialServer<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Index<0>>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.0,
            __PartialServer {
                0: __value__,
                1: self.1,
            },
        )
    }
}
impl<__F0__: MapType, __M1__: MapType, __M2__: MapType> UpdateField<Index<1>, __M2__>
for __PartialServer<__F0__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialServer<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Index<1>>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.1,
            __PartialServer {
                0: self.0,
                1: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Index<0>> for __PartialServer<IsPresent, __F1__> {
    type Value = u16;
    fn get_field(&self, tag: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl<__F0__: MapType> HasField<Index<1>> for __PartialServer<__F0__, IsPresent> {
    type Value = String;
    fn get_field(&self, tag: ::core::marker::PhantomData<Index<1>>) -> &Self::Value {
        &self.1
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialServer<__F0__, __F1__> {
    type Delegate = Server;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialServer<__F0__, __F1__>
where
    Server: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub trait HasPort {
    fn port(&self) -> &u16;
}
impl<__Context__> HasPort for __Context__
where
    __Context__: PortGetter<__Context__>,
{
    fn port(&self) -> &u16 {
        <__Context__ as PortGetter<__Context__>>::port(self)
    }
}
///Provider trait for [`HasPort`]. A provider imports this trait's component key, [`PortGetterComponent`], beside it.
pub trait PortGetter<__Context__>: IsProviderFor<PortGetterComponent, __Context__, ()> {
    fn port(__context__: &__Context__) -> &u16;
}
impl<__Provider__, __Context__> PortGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<PortGetterComponent>
        + IsProviderFor<PortGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        PortGetterComponent,
    >>::Delegate: PortGetter<__Context__>,
{
    fn port(__context__: &__Context__) -> &u16 {
        <<__Provider__ as DelegateComponent<
            PortGetterComponent,
        >>::Delegate as PortGetter<__Context__>>::port(__context__)
    }
}
///Component marker for [`HasPort`].
pub struct PortGetterComponent;
impl<__Context__> PortGetter<__Context__> for UseContext
where
    __Context__: HasPort,
{
    fn port(__context__: &__Context__) -> &u16 {
        <__Context__ as HasPort>::port(__context__)
    }
}
impl<__Context__> IsProviderFor<PortGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasPort,
{}
impl<__Context__, __Components__, __Path__> PortGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: PortGetter<__Context__>,
{
    fn port(__context__: &__Context__) -> &u16 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as PortGetter<__Context__>>::port(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PortGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PortGetterComponent, __Context__, ()>
        + PortGetter<__Context__>,
{}
impl<__Context__> PortGetter<__Context__> for UseFields
where
    __Context__: HasField<Symbol!("port"), Value = u16>,
{
    fn port(__context__: &__Context__) -> &u16 {
        HasField::get_field(__context__, ::core::marker::PhantomData::<Symbol!("port")>)
    }
}
impl<__Context__> IsProviderFor<PortGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasField<Symbol!("port"), Value = u16>,
{}
impl<__Context__, __Tag__> PortGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = u16>,
{
    fn port(__context__: &__Context__) -> &u16 {
        HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>)
    }
}
impl<__Context__, __Tag__> IsProviderFor<PortGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = u16>,
{}
impl<__Context__, __Provider__> PortGetter<__Context__> for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, PortGetterComponent, Value = u16>,
{
    fn port(__context__: &__Context__) -> &u16 {
        __Provider__::get_field(
            __context__,
            ::core::marker::PhantomData::<PortGetterComponent>,
        )
    }
}
impl<__Context__, __Provider__> IsProviderFor<PortGetterComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, PortGetterComponent, Value = u16>,
{}
impl DelegateComponent<PortGetterComponent> for Server {
    type Delegate = UseField<Index<0>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PortGetterComponent, __Context__, __Params__> for Server
where
    UseField<Index<0>>: IsProviderFor<PortGetterComponent, __Context__, __Params__>,
{}
///The trait for the `default_port` operation.
pub trait DefaultPort {
    ///The `default_port` operation.
    fn default_port(&self) -> u16;
}
impl<__Context__> DefaultPort for __Context__ {
    fn default_port(&self) -> u16 {
        8080
    }
}
///The builder step `build_port`, which inserts the value of `default_port`.
pub trait BuildPort: IsFieldBuilderStep<Index<0>> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_port` and inserts its value into the record.
    fn build_port(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildPort for __Context__
where
    __Context__: DefaultPort,
    __Context__: BuildField<Index<0>, Value = u16, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_port(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultPort>::default_port(&__context__);
        <__Context__ as BuildField<
            Index<0>,
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `name_by_port` operation.
pub trait NameByPort {
    ///The `name_by_port` operation.
    fn name_by_port(&self) -> String;
}
impl<__Context__> NameByPort for __Context__
where
    Self: HasPort,
{
    fn name_by_port(&self) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("server-{0}", self.port()))
        })
    }
}
///The builder step `build_name`, which inserts the value of `name_by_port`.
pub trait BuildName: IsFieldBuilderStep<Index<1>> {
    ///The partial record after this step.
    type Output;
    ///Runs `name_by_port` and inserts its value into the record.
    fn build_name(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildName for __Context__
where
    __Context__: NameByPort,
    __Context__: BuildField<Index<1>, Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_name(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as NameByPort>::name_by_port(&__context__);
        <__Context__ as BuildField<
            Index<1>,
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = Server::builder().build_name();
}
