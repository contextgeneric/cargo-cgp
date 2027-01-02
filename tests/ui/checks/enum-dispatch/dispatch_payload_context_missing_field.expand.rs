#![feature(prelude_import)]
//! An enum wired to `UseDispatch` whose payload is a context that its provider needs a field from.
//!
//! Under receiver dispatch, each payload calls its own wiring of the component. `Square` wires
//! `AreaCalculatorComponent` to `RectangleArea`, whose implicit `height` argument `Square` lacks.
//! The tool's tree descends through the walk's step for `Square` and its wiring to
//! ``[CGP-E110] missing field `height` on `Square` ``, with a help to add the field.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::prelude::*;
pub trait HasArea {
    fn area(&self) -> f64;
}
impl<__Context__> HasArea for __Context__
where
    __Context__: AreaCalculator<__Context__>,
{
    fn area(&self) -> f64 {
        <__Context__ as AreaCalculator<__Context__>>::area(self)
    }
}
///Provider trait for [`HasArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
>: IsProviderFor<AreaCalculatorComponent, __Context__, ()> {
    fn area(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
///Component marker for [`HasArea`].
pub struct AreaCalculatorComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__AreaCalculator__area<'__a__, __Inner__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> f64;
}
impl<
    '__a__,
    __Inner__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__AreaCalculator__area<'__a__, __Inner__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: AreaCalculator<__Value__>,
    __Rest__: __CgpDispatchWalk__AreaCalculator__area<
        '__a__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as AreaCalculator<__Value__>>::area(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__AreaCalculator__area<
                    '__a__,
                    __Inner__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<
    '__a__,
    __Inner__,
    __Extractor__,
> __CgpDispatchWalk__AreaCalculator__area<'__a__, __Inner__, __Extractor__> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: HasArea,
{
    fn area(__context__: &__Context__) -> f64 {
        <__Context__ as HasArea>::area(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UseContext
where
    __Context__: HasArea,
{}
impl<__Context__, __Components__, __Path__> AreaCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
impl<__Context__, __Inner__> AreaCalculator<__Context__> for UseDispatch<__Inner__>
where
    __Context__: HasFields + HasExtractorRef,
    for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__AreaCalculator__area<
        '__a__,
        __Inner__,
        <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn area(__arg_0__: &__Context__) -> f64 {
        <<__Context__ as HasFields>::Fields as __CgpDispatchWalk__AreaCalculator__area<
            '_,
            __Inner__,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(__arg_0__))
    }
}
impl<__Context__, __Inner__> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for UseDispatch<__Inner__>
where
    __Context__: HasFields + HasExtractorRef,
    for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__AreaCalculator__area<
        '__a__,
        __Inner__,
        <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{}
impl<__Context__> AreaCalculator<__Context__> for RectangleArea
where
    CopyField: ValueGetter<__Context__, Symbol!("width"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{
    fn area(__context__: &__Context__) -> f64 {
        let width: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("width"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let height: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        width * height
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RectangleArea
where
    CopyField: ValueGetter<__Context__, Symbol!("width"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{}
///Provider `RectangleArea` for [`AreaCalculator`].
pub struct RectangleArea;
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
impl HasField<Symbol!("width")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &Self::Value {
        &self.width
    }
}
impl HasFieldMut<Symbol!("width")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &mut Self::Value {
        &mut self.width
    }
}
impl HasField<Symbol!("height")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &Self::Value {
        &self.height
    }
}
impl HasFieldMut<Symbol!("height")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &mut Self::Value {
        &mut self.height
    }
}
pub struct Square {
    pub width: f64,
}
impl HasField<Symbol!("width")> for Square {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &Self::Value {
        &self.width
    }
}
impl HasFieldMut<Symbol!("width")> for Square {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &mut Self::Value {
        &mut self.width
    }
}
impl DelegateComponent<AreaCalculatorComponent> for Rectangle {
    type Delegate = RectangleArea;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Rectangle
where
    RectangleArea: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
impl DelegateComponent<AreaCalculatorComponent> for Square {
    type Delegate = RectangleArea;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Square
where
    RectangleArea: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
pub enum Shape {
    Rectangle(Rectangle),
    Square(Square),
}
impl HasFields for Shape {
    type Fields = Enum! { Rectangle(Rectangle), Square(Square) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Rectangle(&'__a Rectangle), Square(&'__a Square) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Rectangle(__field_0__)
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
            Self::Rectangle(__field_0__) => {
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
            Self::Rectangle(__field_0__) => {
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
impl FromVariant<Symbol!("Rectangle")> for Shape {
    type Value = Rectangle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Rectangle")>,
        __value__: <Self as FromVariant<Symbol!("Rectangle")>>::Value,
    ) -> Self {
        Self::Rectangle(__value__)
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
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Rectangle(<__F0__ as MapType>::Map<Rectangle>),
    Square(<__F1__ as MapType>::Map<Square>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Rectangle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Rectangle>>),
    Square(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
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
            Self::Rectangle(__value__) => __PartialShape::Rectangle(__value__),
            Self::Square(__value__) => __PartialShape::Square(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Rectangle(__value__) => Self::Rectangle(__value__),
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
            Self::Rectangle(__value__) => __PartialRefShape::Rectangle(__value__),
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
            Self::Rectangle(__value__) => __PartialRefShape::Rectangle(__value__),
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
impl<__F1__: MapType> ExtractField<Symbol!("Rectangle")>
for __PartialShape<IsPresent, __F1__> {
    type Value = Rectangle;
    type Remainder = __PartialShape<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Rectangle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Rectangle")>>::Value,
        <Self as ExtractField<Symbol!("Rectangle")>>::Remainder,
    > {
        match self {
            __PartialShape::Rectangle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialShape::Square(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialShape<__F0__, IsPresent> {
    type Value = Square;
    type Remainder = __PartialShape<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialShape::Rectangle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Rectangle(__value__))
            }
            __PartialShape::Square(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Rectangle")>
for __PartialRefShape<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Rectangle>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Rectangle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Rectangle")>>::Value,
        <Self as ExtractField<Symbol!("Rectangle")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Rectangle(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Square(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Rectangle(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Rectangle(__value__))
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
impl DelegateComponent<AreaCalculatorComponent> for Shape {
    type Delegate = UseDispatch;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Shape
where
    UseDispatch: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
trait __CheckShape<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShape<AreaCalculatorComponent, ()> for Shape {}
fn main() {}
