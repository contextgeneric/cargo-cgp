#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` trait implemented for `Nil`, the payload of an enum's fieldless
//! variant.
//!
//! `#[cgp_auto_dispatch]` implements `HasArea` for every type with `HasFields` and an extractor. An
//! impl for `Nil` conflicts with that blanket impl, since an upstream crate may add those traits
//! for `Nil`. The tool rewords rustc's `E0119` as `[CGP-E023]` and keeps its two carets. Its note
//! says that `Nil` may become an extensible type. Its help gives each fieldless variant a payload
//! struct, or dispatches the enum with `#[derive_dispatch]`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::types::Nil;
use cgp::prelude::*;
pub struct Circle;
pub struct Square;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
impl HasArea for Square {
    fn area(&self) -> f64 {
        4.0
    }
}
pub trait HasArea {
    fn area(&self) -> f64;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasArea__area<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> f64;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasArea__area<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasArea,
    __Rest__: __CgpDispatchWalk__HasArea__area<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasArea>::area(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasArea__area<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasArea__area<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__> HasArea for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasArea__area<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn area(&self) -> f64 {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasArea__area<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
impl HasArea for Nil {
    fn area(&self) -> f64 {
        0.0
    }
}
pub enum Shape {
    Circle(Circle),
    Square(Square),
    Empty,
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(Circle), Square(Square), Empty };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle), Square(&'__a Square), Empty }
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
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let Nil = __field__.value;
                                Self::Empty
                            }
                            Either::Right(__rest__) => match __rest__ {}
                        }
                    }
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
            Self::Empty => {
                Either::Right(
                    Either::Right(
                        Either::Left(Field {
                            value: Nil,
                            phantom: ::core::marker::PhantomData,
                        }),
                    ),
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
            Self::Empty => {
                Either::Right(
                    Either::Right(
                        Either::Left(Field {
                            value: Nil,
                            phantom: ::core::marker::PhantomData,
                        }),
                    ),
                )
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
impl FromVariant<Symbol!("Square")> for Shape {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
        __value__: <Self as FromVariant<Symbol!("Square")>>::Value,
    ) -> Self {
        Self::Square(__value__)
    }
}
impl FromVariant<Symbol!("Empty")> for Shape {
    type Value = Nil;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Empty")>,
        _: <Self as FromVariant<Symbol!("Empty")>>::Value,
    ) -> Self {
        Self::Empty {}
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType, __F2__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
    Square(<__F1__ as MapType>::Map<Square>),
    Empty(<__F2__ as MapType>::Map<Nil>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
    Square(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
    Empty(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> PartialData
for __PartialShape<__F0__, __F1__, __F2__> {
    type Target = Shape;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
> PartialData for __PartialRefShape<'__a__, __R__, __F0__, __F1__, __F2__> {
    type Target = Shape;
}
impl HasExtractor for Shape {
    type Extractor = __PartialShape<IsPresent, IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Circle(__value__) => __PartialShape::Circle(__value__),
            Self::Square(__value__) => __PartialShape::Square(__value__),
            Self::Empty { .. } => __PartialShape::Empty(Nil),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Circle(__value__) => Self::Circle(__value__),
            __PartialShape::Square(__value__) => Self::Square(__value__),
            __PartialShape::Empty(_) => Self::Empty {},
        }
    }
}
impl HasExtractorRef for Shape {
    type ExtractorRef<'__a__> = __PartialRefShape<
        '__a__,
        IsRef,
        IsPresent,
        IsPresent,
        IsPresent,
    >
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
            Self::Empty { .. } => __PartialRefShape::Empty(&Nil),
        }
    }
}
impl HasExtractorMut for Shape {
    type ExtractorMut<'__a__> = __PartialRefShape<
        '__a__,
        IsMut,
        IsPresent,
        IsPresent,
        IsPresent,
    >
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
            Self::Empty { .. } => __PartialRefShape::Empty(Box::leak(Box::new(Nil))),
        }
    }
}
impl FinalizeExtract for __PartialShape<IsVoid, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefShape<'__a__, __R__, IsVoid, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType, __F2__: MapType> ExtractField<Symbol!("Circle")>
for __PartialShape<IsPresent, __F1__, __F2__> {
    type Value = Circle;
    type Remainder = __PartialShape<IsVoid, __F1__, __F2__>;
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
            __PartialShape::Empty(__value__) => {
                ::core::result::Result::Err(__PartialShape::Empty(__value__))
            }
        }
    }
}
impl<__F0__: MapType, __F2__: MapType> ExtractField<Symbol!("Square")>
for __PartialShape<__F0__, IsPresent, __F2__> {
    type Value = Square;
    type Remainder = __PartialShape<__F0__, IsVoid, __F2__>;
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
            __PartialShape::Empty(__value__) => {
                ::core::result::Result::Err(__PartialShape::Empty(__value__))
            }
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> ExtractField<Symbol!("Empty")>
for __PartialShape<__F0__, __F1__, IsPresent> {
    type Value = Nil;
    type Remainder = __PartialShape<__F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Empty")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Empty")>>::Value,
        <Self as ExtractField<Symbol!("Empty")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Circle(__value__))
            }
            __PartialShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialShape::Square(__value__))
            }
            __PartialShape::Empty(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F1__: MapType,
    __F2__: MapType,
> ExtractField<Symbol!("Circle")>
for __PartialRefShape<'__a__, __R__, IsPresent, __F1__, __F2__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__, __F2__>;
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
            __PartialRefShape::Empty(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Empty(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F2__: MapType,
> ExtractField<Symbol!("Square")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent, __F2__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid, __F2__>;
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
            __PartialRefShape::Empty(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Empty(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> ExtractField<Symbol!("Empty")>
for __PartialRefShape<'__a__, __R__, __F0__, __F1__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Empty")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Empty")>>::Value,
        <Self as ExtractField<Symbol!("Empty")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
            }
            __PartialRefShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Square(__value__))
            }
            __PartialRefShape::Empty(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialShape<__F0__, __F1__, __F2__> {
    type Delegate = Shape;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialShape<__F0__, __F1__, __F2__>
where
    Shape: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefShape<'__a__, __R__, __F0__, __F1__, __F2__> {
    type Delegate = Shape;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefShape<'__a__, __R__, __F0__, __F1__, __F2__>
where
    Shape: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {
    let _ = Shape::Empty.area();
}
