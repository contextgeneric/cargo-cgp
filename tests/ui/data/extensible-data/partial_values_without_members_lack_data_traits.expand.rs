#![feature(prelude_import)]
//! A builder of a struct without fields and an extractor of an enum without variants, each given
//! where the struct or the enum belongs.
//!
//! `into_builder` takes the struct, and `downcast` the enum. Each block says that a builder or an
//! extractor does not implement the trait, and none asks for a derive on the generated type.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::CanDowncast;
use cgp::core::field::traits::{HasBuilder, HasExtractor, IntoBuilder};
use cgp::prelude::*;
pub struct App {}
impl HasFields for App {
    type Fields = Nil;
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Nil where Self: '__a;
}
impl FromFields for App {
    fn from_fields(Nil: Self::Fields) -> Self {
        Self {}
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Nil
    }
}
impl ToFieldsRef for App {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Nil
    }
}
///The partial builder for [`App`].
pub struct __PartialApp {}
impl HasBuilder for App {
    type Builder = __PartialApp;
    fn builder() -> Self::Builder {
        __PartialApp {}
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {}
    }
}
impl PartialData for __PartialApp {
    type Target = App;
}
impl FinalizeBuild for __PartialApp {
    fn finalize_build(self) -> Self::Target {
        App {}
    }
}
impl<__Component__> DelegateComponent<__Component__> for __PartialApp {
    type Delegate = App;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialApp
where
    App: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Never {}
impl HasFields for Never {
    type Fields = Void;
}
impl HasFieldsRef for Never {
    type FieldsRef<'__a> = Void where Self: '__a;
}
impl FromFields for Never {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {}
    }
}
impl ToFields for Never {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {}
    }
}
impl ToFieldsRef for Never {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match *self {}
    }
}
///The partial extractor for [`Never`].
pub enum __PartialNever {}
///The borrowed partial extractor for [`Never`].
pub enum __PartialRefNever {}
impl PartialData for __PartialNever {
    type Target = Never;
}
impl PartialData for __PartialRefNever {
    type Target = Never;
}
impl HasExtractor for Never {
    type Extractor = __PartialNever;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {}
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {}
    }
}
impl HasExtractorRef for Never {
    type ExtractorRef<'__a__> = __PartialRefNever where Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match *self {}
    }
}
impl HasExtractorMut for Never {
    type ExtractorMut<'__a__> = __PartialRefNever where Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match *self {}
    }
}
impl FinalizeExtract for __PartialNever {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl FinalizeExtract for __PartialRefNever {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__Component__> DelegateComponent<__Component__> for __PartialNever {
    type Delegate = Never;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialNever
where
    Never: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<__Component__> DelegateComponent<__Component__> for __PartialRefNever {
    type Delegate = Never;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialRefNever
where
    Never: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Shape {
    Circle(u8),
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(u8) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a u8) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Circle(__field_0__)
            }
            Either::Right(__rest__) => match __rest__ {}
        }
    }
}
impl ToFields for Shape {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Circle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl ToFieldsRef for Shape {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Circle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl FromVariant<Symbol!("Circle")> for Shape {
    type Value = u8;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType> {
    Circle(<__F0__ as MapType>::Map<u8>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u8>>),
}
impl<__F0__: MapType> PartialData for __PartialShape<__F0__> {
    type Target = Shape;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> PartialData
for __PartialRefShape<'__a__, __R__, __F0__> {
    type Target = Shape;
}
impl HasExtractor for Shape {
    type Extractor = __PartialShape<IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Circle(__value__) => __PartialShape::Circle(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Circle(__value__) => Self::Circle(__value__),
        }
    }
}
impl HasExtractorRef for Shape {
    type ExtractorRef<'__a__> = __PartialRefShape<'__a__, IsRef, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
        }
    }
}
impl HasExtractorMut for Shape {
    type ExtractorMut<'__a__> = __PartialRefShape<'__a__, IsMut, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
        }
    }
}
impl FinalizeExtract for __PartialShape<IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefShape<'__a__, __R__, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl ExtractField<Symbol!("Circle")> for __PartialShape<IsPresent> {
    type Value = u8;
    type Remainder = __PartialShape<IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef> ExtractField<Symbol!("Circle")>
for __PartialRefShape<'__a__, __R__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u8>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialShape<__F0__> {
    type Delegate = Shape;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialShape<__F0__>
where
    Shape: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefShape<'__a__, __R__, __F0__> {
    type Delegate = Shape;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefShape<'__a__, __R__, __F0__>
where
    Shape: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub fn narrow(shape: Never) {
    let _ = shape.to_extractor().downcast(PhantomData::<Shape>);
}
fn main() {
    let _ = App::builder().into_builder();
}
