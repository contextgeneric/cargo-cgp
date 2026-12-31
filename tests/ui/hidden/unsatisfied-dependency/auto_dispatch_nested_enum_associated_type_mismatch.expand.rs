#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` enum with a payload that is such an enum itself, and gives the
//! associated type another type.
//!
//! The macro takes `Unit` from the first variant, `Dot`, whose `Unit` is `u32`. `Inner` implements
//! `HasUnit` by the macro too, and its `Unit` comes from its own first variant, `Line`, whose
//! `Unit` is `u64`. The program does not write the impl for `Inner`, so the tool names the mismatch
//! on `Line`, and its `help` names the impl for `Line` to change.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
pub struct Line;
impl HasUnit for Line {
    type Unit = u64;
    fn unit(&self) -> u64 {
        1
    }
}
pub enum Inner {
    Line(Line),
}
impl HasFields for Inner {
    type Fields = Enum! { Line(Line) };
}
impl HasFieldsRef for Inner {
    type FieldsRef<'__a> = Enum! { Line(&'__a Line) }
    where
        Self: '__a;
}
impl FromFields for Inner {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Line(__field_0__)
            }
            Either::Right(__rest__) => match __rest__ {}
        }
    }
}
impl ToFields for Inner {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Line(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl ToFieldsRef for Inner {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Line(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl FromVariant<Symbol!("Line")> for Inner {
    type Value = Line;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
        __value__: <Self as FromVariant<Symbol!("Line")>>::Value,
    ) -> Self {
        Self::Line(__value__)
    }
}
///The partial extractor for [`Inner`].
pub enum __PartialInner<__F0__: MapType> {
    Line(<__F0__ as MapType>::Map<Line>),
}
///The borrowed partial extractor for [`Inner`].
pub enum __PartialRefInner<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Line(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Line>>),
}
impl<__F0__: MapType> PartialData for __PartialInner<__F0__> {
    type Target = Inner;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> PartialData
for __PartialRefInner<'__a__, __R__, __F0__> {
    type Target = Inner;
}
impl HasExtractor for Inner {
    type Extractor = __PartialInner<IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Line(__value__) => __PartialInner::Line(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialInner::Line(__value__) => Self::Line(__value__),
        }
    }
}
impl HasExtractorRef for Inner {
    type ExtractorRef<'__a__> = __PartialRefInner<'__a__, IsRef, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Line(__value__) => __PartialRefInner::Line(__value__),
        }
    }
}
impl HasExtractorMut for Inner {
    type ExtractorMut<'__a__> = __PartialRefInner<'__a__, IsMut, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Line(__value__) => __PartialRefInner::Line(__value__),
        }
    }
}
impl FinalizeExtract for __PartialInner<IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefInner<'__a__, __R__, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl ExtractField<Symbol!("Line")> for __PartialInner<IsPresent> {
    type Value = Line;
    type Remainder = __PartialInner<IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialInner::Line(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef> ExtractField<Symbol!("Line")>
for __PartialRefInner<'__a__, __R__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Line>;
    type Remainder = __PartialRefInner<'__a__, __R__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialRefInner::Line(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialInner<__F0__> {
    type Delegate = Inner;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialInner<__F0__>
where
    Inner: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefInner<'__a__, __R__, __F0__> {
    type Delegate = Inner;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefInner<'__a__, __R__, __F0__>
where
    Inner: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Shape {
    Dot(Dot),
    Inner(Inner),
}
impl HasFields for Shape {
    type Fields = Enum! { Dot(Dot), Inner(Inner) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Dot(&'__a Dot), Inner(&'__a Inner) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Dot(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Inner(__field_0__)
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
            Self::Dot(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Inner(__field_0__) => {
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
            Self::Dot(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Inner(__field_0__) => {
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
impl FromVariant<Symbol!("Dot")> for Shape {
    type Value = Dot;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Dot")>,
        __value__: <Self as FromVariant<Symbol!("Dot")>>::Value,
    ) -> Self {
        Self::Dot(__value__)
    }
}
impl FromVariant<Symbol!("Inner")> for Shape {
    type Value = Inner;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Inner")>,
        __value__: <Self as FromVariant<Symbol!("Inner")>>::Value,
    ) -> Self {
        Self::Inner(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Dot(<__F0__ as MapType>::Map<Dot>),
    Inner(<__F1__ as MapType>::Map<Inner>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Dot(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Dot>>),
    Inner(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Inner>>),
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
            Self::Dot(__value__) => __PartialShape::Dot(__value__),
            Self::Inner(__value__) => __PartialShape::Inner(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Dot(__value__) => Self::Dot(__value__),
            __PartialShape::Inner(__value__) => Self::Inner(__value__),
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
            Self::Dot(__value__) => __PartialRefShape::Dot(__value__),
            Self::Inner(__value__) => __PartialRefShape::Inner(__value__),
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
            Self::Dot(__value__) => __PartialRefShape::Dot(__value__),
            Self::Inner(__value__) => __PartialRefShape::Inner(__value__),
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
impl<__F1__: MapType> ExtractField<Symbol!("Dot")>
for __PartialShape<IsPresent, __F1__> {
    type Value = Dot;
    type Remainder = __PartialShape<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Dot")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Dot")>>::Value,
        <Self as ExtractField<Symbol!("Dot")>>::Remainder,
    > {
        match self {
            __PartialShape::Dot(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Inner(__value__) => {
                ::core::result::Result::Err(__PartialShape::Inner(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Inner")>
for __PartialShape<__F0__, IsPresent> {
    type Value = Inner;
    type Remainder = __PartialShape<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Inner")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Inner")>>::Value,
        <Self as ExtractField<Symbol!("Inner")>>::Remainder,
    > {
        match self {
            __PartialShape::Dot(__value__) => {
                ::core::result::Result::Err(__PartialShape::Dot(__value__))
            }
            __PartialShape::Inner(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Dot")>
for __PartialRefShape<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Dot>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Dot")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Dot")>>::Value,
        <Self as ExtractField<Symbol!("Dot")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Dot(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefShape::Inner(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Inner(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Inner")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Inner>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Inner")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Inner")>>::Value,
        <Self as ExtractField<Symbol!("Inner")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Dot(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Dot(__value__))
            }
            __PartialRefShape::Inner(__value__) => ::core::result::Result::Ok(__value__),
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
