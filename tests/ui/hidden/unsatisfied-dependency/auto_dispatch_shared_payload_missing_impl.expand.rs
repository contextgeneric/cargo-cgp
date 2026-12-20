#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` enum two of whose variants hold one payload type, which lacks the
//! trait.
//!
//! The variants `Small` and `Large` both hold `Square`, which does not implement `HasArea`. The
//! tree reaches two `[CGP-E130]` causes, one behind each variant's step, and one help implements
//! `HasArea` for `Square`. The headline merges the two causes as
//! ``[CGP-E003] the payloads `Square` and `Square` do not implement `HasArea` ``, which names the
//! payload twice.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Circle;
pub struct Square;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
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
pub enum Shape {
    Circle(Circle),
    Small(Square),
    Large(Square),
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(Circle), Small(Square), Large(Square) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle), Small(&'__a Square), Large(&'__a Square) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(rest: <Self as HasFields>::Fields) -> Self {
        match rest {
            Either::Left(field) => {
                let field = field.value;
                Self::Circle(field)
            }
            Either::Right(rest) => {
                match rest {
                    Either::Left(field) => {
                        let field = field.value;
                        Self::Small(field)
                    }
                    Either::Right(rest) => {
                        match rest {
                            Either::Left(field) => {
                                let field = field.value;
                                Self::Large(field)
                            }
                            Either::Right(rest) => match rest {}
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
            Self::Circle(field) => Either::Left(::core::convert::Into::into(field)),
            Self::Small(field) => {
                Either::Right(Either::Left(::core::convert::Into::into(field)))
            }
            Self::Large(field) => {
                Either::Right(
                    Either::Right(Either::Left(::core::convert::Into::into(field))),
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
            Self::Circle(field) => Either::Left(::core::convert::Into::into(field)),
            Self::Small(field) => {
                Either::Right(Either::Left(::core::convert::Into::into(field)))
            }
            Self::Large(field) => {
                Either::Right(
                    Either::Right(Either::Left(::core::convert::Into::into(field))),
                )
            }
        }
    }
}
impl FromVariant<Symbol!("Circle")> for Shape {
    type Value = Circle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        value: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(value)
    }
}
impl FromVariant<Symbol!("Small")> for Shape {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Small")>,
        value: <Self as FromVariant<Symbol!("Small")>>::Value,
    ) -> Self {
        Self::Small(value)
    }
}
impl FromVariant<Symbol!("Large")> for Shape {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Large")>,
        value: <Self as FromVariant<Symbol!("Large")>>::Value,
    ) -> Self {
        Self::Large(value)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType, __F2__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
    Small(<__F1__ as MapType>::Map<Square>),
    Large(<__F2__ as MapType>::Map<Square>),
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
    Small(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
    Large(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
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
            Self::Circle(value) => __PartialShape::Circle(value),
            Self::Small(value) => __PartialShape::Small(value),
            Self::Large(value) => __PartialShape::Large(value),
        }
    }
    fn from_extractor(extractor: <Self as HasExtractor>::Extractor) -> Self {
        match extractor {
            __PartialShape::Circle(value) => Self::Circle(value),
            __PartialShape::Small(value) => Self::Small(value),
            __PartialShape::Large(value) => Self::Large(value),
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
            Self::Circle(value) => __PartialRefShape::Circle(value),
            Self::Small(value) => __PartialRefShape::Small(value),
            Self::Large(value) => __PartialRefShape::Large(value),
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
            Self::Circle(value) => __PartialRefShape::Circle(value),
            Self::Small(value) => __PartialRefShape::Small(value),
            Self::Large(value) => __PartialRefShape::Large(value),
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
    ) -> Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(value) => Ok(value),
            __PartialShape::Small(value) => Err(__PartialShape::Small(value)),
            __PartialShape::Large(value) => Err(__PartialShape::Large(value)),
        }
    }
}
impl<__F0__: MapType, __F2__: MapType> ExtractField<Symbol!("Small")>
for __PartialShape<__F0__, IsPresent, __F2__> {
    type Value = Square;
    type Remainder = __PartialShape<__F0__, IsVoid, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Small")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Small")>>::Value,
        <Self as ExtractField<Symbol!("Small")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(value) => Err(__PartialShape::Circle(value)),
            __PartialShape::Small(value) => Ok(value),
            __PartialShape::Large(value) => Err(__PartialShape::Large(value)),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> ExtractField<Symbol!("Large")>
for __PartialShape<__F0__, __F1__, IsPresent> {
    type Value = Square;
    type Remainder = __PartialShape<__F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Large")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Large")>>::Value,
        <Self as ExtractField<Symbol!("Large")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(value) => Err(__PartialShape::Circle(value)),
            __PartialShape::Small(value) => Err(__PartialShape::Small(value)),
            __PartialShape::Large(value) => Ok(value),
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
    ) -> Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(value) => Ok(value),
            __PartialRefShape::Small(value) => Err(__PartialRefShape::Small(value)),
            __PartialRefShape::Large(value) => Err(__PartialRefShape::Large(value)),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F2__: MapType,
> ExtractField<Symbol!("Small")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent, __F2__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Small")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Small")>>::Value,
        <Self as ExtractField<Symbol!("Small")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(value) => Err(__PartialRefShape::Circle(value)),
            __PartialRefShape::Small(value) => Ok(value),
            __PartialRefShape::Large(value) => Err(__PartialRefShape::Large(value)),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> ExtractField<Symbol!("Large")>
for __PartialRefShape<'__a__, __R__, __F0__, __F1__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Large")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Large")>>::Value,
        <Self as ExtractField<Symbol!("Large")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(value) => Err(__PartialRefShape::Circle(value)),
            __PartialRefShape::Small(value) => Err(__PartialRefShape::Small(value)),
            __PartialRefShape::Large(value) => Ok(value),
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
