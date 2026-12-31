#![feature(prelude_import)]
//! The result of a variant's second extraction, given to a function of another type.
//!
//! rustc reports two `E0308`s: one on the tag, since the variant is already ruled out, and one on
//! the argument of the function, which is the whole call or a borrow of it. The first reads as the
//! variant that is already extracted. The second is about the call's result, a mistake of its own,
//! so it stays as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{ExtractField, HasExtractor};
use cgp::prelude::*;
pub enum Shape {
    Circle(u32),
    Square(u64),
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(u32), Square(u64) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a u32), Square(&'__a u64) }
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
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Square(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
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
            Self::Square(__field_0__) => {
                Either::Right(
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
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
            Self::Square(__field_0__) => {
                Either::Right(
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
        }
    }
}
impl FromVariant<Symbol!("Circle")> for Shape {
    type Value = u32;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
impl FromVariant<Symbol!("Square")> for Shape {
    type Value = u64;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
        __value__: <Self as FromVariant<Symbol!("Square")>>::Value,
    ) -> Self {
        Self::Square(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<u32>),
    Square(<__F1__ as MapType>::Map<u64>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u32>>),
    Square(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialShape<__F0__, __F1__> {
    type Target = Shape;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefShape<'__a__, __R__, __F0__, __F1__> {
    type Target = Shape;
}
impl HasExtractor for Shape {
    type Extractor = __PartialShape<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Circle(__value__) => __PartialShape::Circle(__value__),
            Self::Square(__value__) => __PartialShape::Square(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Circle(__value__) => Self::Circle(__value__),
            __PartialShape::Square(__value__) => Self::Square(__value__),
        }
    }
}
impl HasExtractorRef for Shape {
    type ExtractorRef<'__a__> = __PartialRefShape<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
        }
    }
}
impl HasExtractorMut for Shape {
    type ExtractorMut<'__a__> = __PartialRefShape<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
        }
    }
}
impl FinalizeExtract for __PartialShape<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefShape<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Circle")>
for __PartialShape<IsPresent, __F1__> {
    type Value = u32;
    type Remainder = __PartialShape<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialShape::Square(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialShape<__F0__, IsPresent> {
    type Value = u64;
    type Remainder = __PartialShape<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Circle(__value__))
            }
            __PartialShape::Square(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Circle")>
for __PartialRefShape<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u32>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Square(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
            }
            __PartialRefShape::Square(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialShape<__F0__, __F1__> {
    type Delegate = Shape;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialShape<__F0__, __F1__>
where
    Shape: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefShape<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Shape;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefShape<'__a__, __R__, __F0__, __F1__>
where
    Shape: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn takes_text(_text: String) {}
fn borrows_text(_text: &mut String) {}
fn main() {
    if let Err(remainder) = Shape::Circle(1)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>)
    {
        takes_text(remainder.extract_field(PhantomData::<Symbol!("Circle")>));
    }
    if let Err(remainder) = Shape::Square(1)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Square")>)
    {
        borrows_text(&mut remainder.extract_field(PhantomData::<Symbol!("Square")>));
    }
}
