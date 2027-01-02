#![feature(prelude_import)]
//! An impl of another crate's `#[cgp_auto_dispatch]` trait for an extensible enum.
//!
//! The macro's blanket impl is in the crate that declares `HasShape`, so rustc's `E0119` marks the
//! program's impl alone, and describes the blanket impl by its bounds on hidden traits. The
//! `[CGP-E023]` names the macro in their place, and its help removes the impl.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_dispatch_traits::HasShape;
pub struct Circle;
impl HasShape for Circle {
    fn area(&self) -> f64 {
        3.0
    }
    fn scale(&mut self, _factor: f64) {}
    fn into_name(self) -> &'static str {
        "circle"
    }
    fn label(&self, prefix: &str) -> String {
        prefix.to_owned()
    }
}
pub enum Shape {
    Circle(Circle),
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(Circle) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle) }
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
    type Value = Circle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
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
    type Value = Circle;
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
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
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
impl HasShape for Shape {
    fn area(&self) -> f64 {
        0.0
    }
    fn scale(&mut self, _factor: f64) {}
    fn into_name(self) -> &'static str {
        "shape"
    }
    fn label(&self, prefix: &str) -> String {
        prefix.to_owned()
    }
}
fn main() {}
