#![feature(prelude_import)]
//! A dispatched payload whose provider requires a `#[cgp_auto_dispatch]` trait of an enum, one of
//! whose payloads lacks it.
//!
//! `App` wires `EncodeArea` for the payload `Group` of `Shape`, and `EncodeArea` requires
//! `Group: HasArea`. The macro implements `HasArea` for `Group` by calling each variant's payload,
//! and `Square` lacks it. The tool goes through both dispatches, of `encode` and of `area`, and
//! names the payload `Square`.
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
pub struct Square;
pub enum Group {
    Circle(Circle),
    Square(Square),
}
impl HasFields for Group {
    type Fields = Enum! { Circle(Circle), Square(Square) };
}
impl HasFieldsRef for Group {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle), Square(&'__a Square) }
    where
        Self: '__a;
}
impl FromFields for Group {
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
impl ToFields for Group {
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
impl ToFieldsRef for Group {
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
impl FromVariant<Symbol!("Circle")> for Group {
    type Value = Circle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
impl FromVariant<Symbol!("Square")> for Group {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
        __value__: <Self as FromVariant<Symbol!("Square")>>::Value,
    ) -> Self {
        Self::Square(__value__)
    }
}
///The partial extractor for [`Group`].
pub enum __PartialGroup<__F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
    Square(<__F1__ as MapType>::Map<Square>),
}
///The borrowed partial extractor for [`Group`].
pub enum __PartialRefGroup<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
    Square(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialGroup<__F0__, __F1__> {
    type Target = Group;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefGroup<'__a__, __R__, __F0__, __F1__> {
    type Target = Group;
}
impl HasExtractor for Group {
    type Extractor = __PartialGroup<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Circle(__value__) => __PartialGroup::Circle(__value__),
            Self::Square(__value__) => __PartialGroup::Square(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialGroup::Circle(__value__) => Self::Circle(__value__),
            __PartialGroup::Square(__value__) => Self::Square(__value__),
        }
    }
}
impl HasExtractorRef for Group {
    type ExtractorRef<'__a__> = __PartialRefGroup<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefGroup::Circle(__value__),
            Self::Square(__value__) => __PartialRefGroup::Square(__value__),
        }
    }
}
impl HasExtractorMut for Group {
    type ExtractorMut<'__a__> = __PartialRefGroup<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefGroup::Circle(__value__),
            Self::Square(__value__) => __PartialRefGroup::Square(__value__),
        }
    }
}
impl FinalizeExtract for __PartialGroup<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefGroup<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Circle")>
for __PartialGroup<IsPresent, __F1__> {
    type Value = Circle;
    type Remainder = __PartialGroup<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialGroup::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialGroup::Square(__value__) => {
                ::core::result::Result::Err(__PartialGroup::Square(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialGroup<__F0__, IsPresent> {
    type Value = Square;
    type Remainder = __PartialGroup<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialGroup::Circle(__value__) => {
                ::core::result::Result::Err(__PartialGroup::Circle(__value__))
            }
            __PartialGroup::Square(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Circle")>
for __PartialRefGroup<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
    type Remainder = __PartialRefGroup<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefGroup::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefGroup::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefGroup::Square(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialRefGroup<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefGroup<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialRefGroup::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefGroup::Circle(__value__))
            }
            __PartialRefGroup::Square(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialGroup<__F0__, __F1__> {
    type Delegate = Group;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialGroup<__F0__, __F1__>
where
    Group: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefGroup<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Group;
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
for __PartialRefGroup<'__a__, __R__, __F0__, __F1__>
where
    Group: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Shape {
    Group(Group),
}
impl HasFields for Shape {
    type Fields = Enum! { Group(Group) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Group(&'__a Group) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Group(__field_0__)
            }
            Either::Right(__rest__) => match __rest__ {}
        }
    }
}
impl ToFields for Shape {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Group(__field_0__) => {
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
            Self::Group(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl FromVariant<Symbol!("Group")> for Shape {
    type Value = Group;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Group")>,
        __value__: <Self as FromVariant<Symbol!("Group")>>::Value,
    ) -> Self {
        Self::Group(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType> {
    Group(<__F0__ as MapType>::Map<Group>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Group(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Group>>),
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
            Self::Group(__value__) => __PartialShape::Group(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Group(__value__) => Self::Group(__value__),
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
            Self::Group(__value__) => __PartialRefShape::Group(__value__),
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
            Self::Group(__value__) => __PartialRefShape::Group(__value__),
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
impl ExtractField<Symbol!("Group")> for __PartialShape<IsPresent> {
    type Value = Group;
    type Remainder = __PartialShape<IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Group")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Group")>>::Value,
        <Self as ExtractField<Symbol!("Group")>>::Remainder,
    > {
        match self {
            __PartialShape::Group(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef> ExtractField<Symbol!("Group")>
for __PartialRefShape<'__a__, __R__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Group>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Group")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Group")>>::Value,
        <Self as ExtractField<Symbol!("Group")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Group(__value__) => ::core::result::Result::Ok(__value__),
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
pub trait CanEncode<T> {
    fn encode(&self, value: &T) -> f64;
}
impl<__Context__, T> CanEncode<T> for __Context__
where
    __Context__: Encoder<__Context__, T>,
{
    fn encode(&self, value: &T) -> f64 {
        <__Context__ as Encoder<__Context__, T>>::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<__Context__, T>: IsProviderFor<EncoderComponent, __Context__, (T)> {
    fn encode(__context__: &__Context__, value: &T) -> f64;
}
impl<__Provider__, __Context__, T> Encoder<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, T>,
{
    fn encode(__context__: &__Context__, value: &T) -> f64 {
        <<__Provider__ as DelegateComponent<
            EncoderComponent,
        >>::Delegate as Encoder<__Context__, T>>::encode(__context__, value)
    }
}
///Component marker for [`CanEncode`].
pub struct EncoderComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__Encoder__encode<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
> {
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> f64;
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__Encoder__encode<'__a__, __Context__, __Inner__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: Encoder<__Context__, __Value__>,
    __Rest__: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> f64 {
        match ExtractField::extract_field(
            __arg_1__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as Encoder<
                    __Context__,
                    __Value__,
                >>::encode(__arg_0__, __value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__Encoder__encode<
                    '__a__,
                    __Context__,
                    __Inner__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__arg_0__, __remainder__)
            }
        }
    }
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
> __CgpDispatchWalk__Encoder__encode<'__a__, __Context__, __Inner__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(_: &__Context__, __arg_1__: __Extractor__) -> f64 {
        FinalizeExtract::finalize_extract(__arg_1__)
    }
}
impl<__Context__, T> Encoder<__Context__, T> for UseContext
where
    __Context__: CanEncode<T>,
{
    fn encode(__context__: &__Context__, value: &T) -> f64 {
        <__Context__ as CanEncode<T>>::encode(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<EncoderComponent, __Context__, (T)> for UseContext
where
    __Context__: CanEncode<T>,
{}
impl<__Context__, T, __Components__, __Path__> Encoder<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Encoder<__Context__, T>,
{
    fn encode(__context__: &__Context__, value: &T) -> f64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Encoder<__Context__, T>>::encode(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<EncoderComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<EncoderComponent, __Context__, (T)>
        + Encoder<__Context__, T>,
{}
impl<__Context__, T, __Inner__> Encoder<__Context__, T> for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn encode(__arg_0__: &__Context__, __arg_1__: &T) -> f64 {
        <<T as HasFields>::Fields as __CgpDispatchWalk__Encoder__encode<
            '_,
            __Context__,
            __Inner__,
            _,
        >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
    }
}
impl<__Context__, T, __Inner__> IsProviderFor<EncoderComponent, __Context__, (T)>
for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{}
impl<__Context__, T: HasArea> Encoder<__Context__, T> for EncodeArea {
    fn encode(__context__: &__Context__, value: &T) -> f64 {
        value.area()
    }
}
impl<__Context__, T: HasArea> IsProviderFor<EncoderComponent, __Context__, (T)>
for EncodeArea {}
///Provider `EncodeArea` for [`Encoder`].
pub struct EncodeArea;
pub struct App;
impl DelegateComponent<EncoderComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@EncoderComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<EncoderComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@EncoderComponent),
    >: IsProviderFor<EncoderComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Group, __Wildcard__>>> for App {
    type Delegate = EncodeArea;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Group, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeArea: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Group, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Shape, __Wildcard__>>> for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Shape, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Shape, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<EncoderComponent, Shape> for App {}
fn main() {}
