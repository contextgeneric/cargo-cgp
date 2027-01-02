#![feature(prelude_import)]
//! `#[cgp_auto_dispatch]` payloads of foreign types that name their variants.
//!
//! The variant `String` holds a `String`, and `Line` a `Vec<Line>`. Neither payload implements
//! `HasArea`, and an impl for either conflicts with the macro's blanket impl. A payload struct with
//! the name of its variant would hold itself here, so the `help` names them `StringPayload` and
//! `LinePayload`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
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
pub struct Circle;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
pub struct Line;
pub enum Shape {
    Circle(Circle),
    String(String),
    Line(Vec<Line>),
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(Circle), String(String), Line(Vec<Line>) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle), String(&'__a String), Line(&'__a Vec<Line>) }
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
                        Self::String(__field_0__)
                    }
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let __field_0__ = __field__.value;
                                Self::Line(__field_0__)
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
            Self::String(__field_0__) => {
                Either::Right(
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
            Self::Line(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Left(Field {
                            value: __field_0__,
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
            Self::String(__field_0__) => {
                Either::Right(
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
            Self::Line(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Left(Field {
                            value: __field_0__,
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
impl FromVariant<Symbol!("String")> for Shape {
    type Value = String;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("String")>,
        __value__: <Self as FromVariant<Symbol!("String")>>::Value,
    ) -> Self {
        Self::String(__value__)
    }
}
impl FromVariant<Symbol!("Line")> for Shape {
    type Value = Vec<Line>;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
        __value__: <Self as FromVariant<Symbol!("Line")>>::Value,
    ) -> Self {
        Self::Line(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType, __F2__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
    String(<__F1__ as MapType>::Map<String>),
    Line(<__F2__ as MapType>::Map<Vec<Line>>),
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
    String(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, String>>),
    Line(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Vec<Line>>>),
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
            Self::String(__value__) => __PartialShape::String(__value__),
            Self::Line(__value__) => __PartialShape::Line(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Circle(__value__) => Self::Circle(__value__),
            __PartialShape::String(__value__) => Self::String(__value__),
            __PartialShape::Line(__value__) => Self::Line(__value__),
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
            Self::String(__value__) => __PartialRefShape::String(__value__),
            Self::Line(__value__) => __PartialRefShape::Line(__value__),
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
            Self::String(__value__) => __PartialRefShape::String(__value__),
            Self::Line(__value__) => __PartialRefShape::Line(__value__),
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
            __PartialShape::String(__value__) => {
                ::core::result::Result::Err(__PartialShape::String(__value__))
            }
            __PartialShape::Line(__value__) => {
                ::core::result::Result::Err(__PartialShape::Line(__value__))
            }
        }
    }
}
impl<__F0__: MapType, __F2__: MapType> ExtractField<Symbol!("String")>
for __PartialShape<__F0__, IsPresent, __F2__> {
    type Value = String;
    type Remainder = __PartialShape<__F0__, IsVoid, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("String")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("String")>>::Value,
        <Self as ExtractField<Symbol!("String")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Circle(__value__))
            }
            __PartialShape::String(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Line(__value__) => {
                ::core::result::Result::Err(__PartialShape::Line(__value__))
            }
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> ExtractField<Symbol!("Line")>
for __PartialShape<__F0__, __F1__, IsPresent> {
    type Value = Vec<Line>;
    type Remainder = __PartialShape<__F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Circle(__value__))
            }
            __PartialShape::String(__value__) => {
                ::core::result::Result::Err(__PartialShape::String(__value__))
            }
            __PartialShape::Line(__value__) => ::core::result::Result::Ok(__value__),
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
            __PartialRefShape::String(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::String(__value__))
            }
            __PartialRefShape::Line(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Line(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F2__: MapType,
> ExtractField<Symbol!("String")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent, __F2__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, String>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("String")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("String")>>::Value,
        <Self as ExtractField<Symbol!("String")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
            }
            __PartialRefShape::String(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefShape::Line(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Line(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> ExtractField<Symbol!("Line")>
for __PartialRefShape<'__a__, __R__, __F0__, __F1__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Vec<Line>>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
            }
            __PartialRefShape::String(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::String(__value__))
            }
            __PartialRefShape::Line(__value__) => ::core::result::Result::Ok(__value__),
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
    let _ = Shape::Circle(Circle).area();
}
