#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` trait with an associated type, which the payload of the first variant
//! lacks.
//!
//! The macro takes `Unit` from the first variant through a hidden helper trait,
//! `__CgpDispatchType__HasUnit__Unit`. `Square` lacks `HasUnit`, so the helper is not implemented
//! either. The tool reaches the missing trait on both ways and words it differently on each: as the
//! bound `Square: HasUnit`, and as the payload that lacks the trait. The headline therefore states
//! neither.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasUnit {
    type Unit;
    fn unit(&self) -> Self::Unit;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchType__HasUnit__Unit {
    type Unit;
}
impl<__Tag__, __Value__, __Rest__> __CgpDispatchType__HasUnit__Unit
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: HasUnit,
{
    type Unit = <__Value__ as HasUnit>::Unit;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasUnit__unit<'__a__, __Extractor__, __Unit__> {
    fn dispatch(__arg_0__: __Extractor__) -> __Unit__;
}
impl<
    '__a__,
    __Extractor__,
    __Unit__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasUnit__unit<'__a__, __Extractor__, __Unit__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasUnit<Unit = __Unit__>,
    __Rest__: __CgpDispatchWalk__HasUnit__unit<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
        __Unit__,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> __Unit__ {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasUnit>::unit(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasUnit__unit<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                    __Unit__,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<
    '__a__,
    __Extractor__,
    __Unit__,
> __CgpDispatchWalk__HasUnit__unit<'__a__, __Extractor__, __Unit__> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> __Unit__ {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__, __Unit__> HasUnit for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    <__Variants__ as HasFields>::Fields: __CgpDispatchType__HasUnit__Unit<
        Unit = __Unit__,
    >,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasUnit__unit<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
        __Unit__,
    >,
{
    type Unit = __Unit__;
    fn unit(&self) -> Self::Unit {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasUnit__unit<
            '_,
            _,
            __Unit__,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
pub struct Dot;
impl HasUnit for Dot {
    type Unit = u32;
    fn unit(&self) -> u32 {
        1
    }
}
pub struct Square;
pub enum Shape {
    Square(Square),
    Dot(Dot),
}
impl HasFields for Shape {
    type Fields = Enum! { Square(Square), Dot(Dot) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Square(&'__a Square), Dot(&'__a Dot) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Square(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Dot(__field_0__)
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
            Self::Square(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Dot(__field_0__) => {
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
            Self::Square(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Dot(__field_0__) => {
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
impl FromVariant<Symbol!("Square")> for Shape {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
        __value__: <Self as FromVariant<Symbol!("Square")>>::Value,
    ) -> Self {
        Self::Square(__value__)
    }
}
impl FromVariant<Symbol!("Dot")> for Shape {
    type Value = Dot;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Dot")>,
        __value__: <Self as FromVariant<Symbol!("Dot")>>::Value,
    ) -> Self {
        Self::Dot(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Square(<__F0__ as MapType>::Map<Square>),
    Dot(<__F1__ as MapType>::Map<Dot>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Square(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
    Dot(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Dot>>),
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
            Self::Square(__value__) => __PartialShape::Square(__value__),
            Self::Dot(__value__) => __PartialShape::Dot(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Square(__value__) => Self::Square(__value__),
            __PartialShape::Dot(__value__) => Self::Dot(__value__),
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
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
            Self::Dot(__value__) => __PartialRefShape::Dot(__value__),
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
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
            Self::Dot(__value__) => __PartialRefShape::Dot(__value__),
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
impl<__F1__: MapType> ExtractField<Symbol!("Square")>
for __PartialShape<IsPresent, __F1__> {
    type Value = Square;
    type Remainder = __PartialShape<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialShape::Square(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Dot(__value__) => {
                ::core::result::Result::Err(__PartialShape::Dot(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Dot")>
for __PartialShape<__F0__, IsPresent> {
    type Value = Dot;
    type Remainder = __PartialShape<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Dot")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Dot")>>::Value,
        <Self as ExtractField<Symbol!("Dot")>>::Remainder,
    > {
        match self {
            __PartialShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialShape::Square(__value__))
            }
            __PartialShape::Dot(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Square")>
for __PartialRefShape<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Square(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefShape::Dot(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Dot(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Dot")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Dot>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Dot")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Dot")>>::Value,
        <Self as ExtractField<Symbol!("Dot")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Square(__value__))
            }
            __PartialRefShape::Dot(__value__) => ::core::result::Result::Ok(__value__),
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
pub fn read(shape: &Shape) {
    let _ = shape.unit();
}
fn main() {}
