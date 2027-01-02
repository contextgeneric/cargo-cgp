#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` payload that holds two more dispatched enums, and gives the associated
//! type another type.
//!
//! `Group<Core>` takes `Unit` from its first variant, which holds the enum `Core`, and `Core` takes
//! it from `Line`, whose `Unit` is `u64`. The macro writes the impls for both enums, so the tool
//! names the mismatch on `Line`, and its `help` names the impl for `Line` to change.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
pub enum Core {
    Line(Line),
}
impl HasFields for Core {
    type Fields = Enum! { Line(Line) };
}
impl HasFieldsRef for Core {
    type FieldsRef<'__a> = Enum! { Line(&'__a Line) }
    where
        Self: '__a;
}
impl FromFields for Core {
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
impl ToFields for Core {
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
impl ToFieldsRef for Core {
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
impl FromVariant<Symbol!("Line")> for Core {
    type Value = Line;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
        __value__: <Self as FromVariant<Symbol!("Line")>>::Value,
    ) -> Self {
        Self::Line(__value__)
    }
}
///The partial extractor for [`Core`].
pub enum __PartialCore<__F0__: MapType> {
    Line(<__F0__ as MapType>::Map<Line>),
}
///The borrowed partial extractor for [`Core`].
pub enum __PartialRefCore<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Line(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Line>>),
}
impl<__F0__: MapType> PartialData for __PartialCore<__F0__> {
    type Target = Core;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> PartialData
for __PartialRefCore<'__a__, __R__, __F0__> {
    type Target = Core;
}
impl HasExtractor for Core {
    type Extractor = __PartialCore<IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Line(__value__) => __PartialCore::Line(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialCore::Line(__value__) => Self::Line(__value__),
        }
    }
}
impl HasExtractorRef for Core {
    type ExtractorRef<'__a__> = __PartialRefCore<'__a__, IsRef, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Line(__value__) => __PartialRefCore::Line(__value__),
        }
    }
}
impl HasExtractorMut for Core {
    type ExtractorMut<'__a__> = __PartialRefCore<'__a__, IsMut, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Line(__value__) => __PartialRefCore::Line(__value__),
        }
    }
}
impl FinalizeExtract for __PartialCore<IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefCore<'__a__, __R__, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl ExtractField<Symbol!("Line")> for __PartialCore<IsPresent> {
    type Value = Line;
    type Remainder = __PartialCore<IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialCore::Line(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef> ExtractField<Symbol!("Line")>
for __PartialRefCore<'__a__, __R__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Line>;
    type Remainder = __PartialRefCore<'__a__, __R__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialRefCore::Line(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialCore<__F0__> {
    type Delegate = Core;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialCore<__F0__>
where
    Core: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefCore<'__a__, __R__, __F0__> {
    type Delegate = Core;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefCore<'__a__, __R__, __F0__>
where
    Core: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Group<T> {
    First(T),
}
impl<T> HasFields for Group<T> {
    type Fields = Enum! { First(T) };
}
impl<T> HasFieldsRef for Group<T> {
    type FieldsRef<'__a> = Enum! { First(&'__a T) }
    where
        Self: '__a;
}
impl<T> FromFields for Group<T> {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::First(__field_0__)
            }
            Either::Right(__rest__) => match __rest__ {}
        }
    }
}
impl<T> ToFields for Group<T> {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::First(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl<T> ToFieldsRef for Group<T> {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::First(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl<T> FromVariant<Symbol!("First")> for Group<T> {
    type Value = T;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("First")>,
        __value__: <Self as FromVariant<Symbol!("First")>>::Value,
    ) -> Self {
        Self::First(__value__)
    }
}
///The partial extractor for [`Group`].
pub enum __PartialGroup<T, __F0__: MapType> {
    First(<__F0__ as MapType>::Map<T>),
}
///The borrowed partial extractor for [`Group`].
pub enum __PartialRefGroup<'__a__, __R__: MapTypeRef, T: '__a__, __F0__: MapType> {
    First(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, T>>),
}
impl<T, __F0__: MapType> PartialData for __PartialGroup<T, __F0__> {
    type Target = Group<T>;
}
impl<'__a__, __R__: MapTypeRef, T, __F0__: MapType> PartialData
for __PartialRefGroup<'__a__, __R__, T, __F0__> {
    type Target = Group<T>;
}
impl<T> HasExtractor for Group<T> {
    type Extractor = __PartialGroup<T, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::First(__value__) => __PartialGroup::First(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialGroup::First(__value__) => Self::First(__value__),
        }
    }
}
impl<T> HasExtractorRef for Group<T> {
    type ExtractorRef<'__a__> = __PartialRefGroup<'__a__, IsRef, T, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::First(__value__) => __PartialRefGroup::First(__value__),
        }
    }
}
impl<T> HasExtractorMut for Group<T> {
    type ExtractorMut<'__a__> = __PartialRefGroup<'__a__, IsMut, T, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::First(__value__) => __PartialRefGroup::First(__value__),
        }
    }
}
impl<T> FinalizeExtract for __PartialGroup<T, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef, T> FinalizeExtract
for __PartialRefGroup<'__a__, __R__, T, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<T> ExtractField<Symbol!("First")> for __PartialGroup<T, IsPresent> {
    type Value = T;
    type Remainder = __PartialGroup<T, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("First")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("First")>>::Value,
        <Self as ExtractField<Symbol!("First")>>::Remainder,
    > {
        match self {
            __PartialGroup::First(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, T> ExtractField<Symbol!("First")>
for __PartialRefGroup<'__a__, __R__, T, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, T>;
    type Remainder = __PartialRefGroup<'__a__, __R__, T, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("First")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("First")>>::Value,
        <Self as ExtractField<Symbol!("First")>>::Remainder,
    > {
        match self {
            __PartialRefGroup::First(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<T, __F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialGroup<T, __F0__> {
    type Delegate = Group<T>;
}
impl<
    T,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialGroup<T, __F0__>
where
    Group<T>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    T: '__a__,
    __F0__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefGroup<'__a__, __R__, T, __F0__> {
    type Delegate = Group<T>;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    T: '__a__,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefGroup<'__a__, __R__, T, __F0__>
where
    Group<T>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Shape {
    Dot(Dot),
    Group(Group<Core>),
}
impl HasFields for Shape {
    type Fields = Enum! { Dot(Dot), Group(Group<Core>) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Dot(&'__a Dot), Group(&'__a Group<Core>) }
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
                        Self::Group(__field_0__)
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
            Self::Group(__field_0__) => {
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
            Self::Group(__field_0__) => {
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
impl FromVariant<Symbol!("Group")> for Shape {
    type Value = Group<Core>;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Group")>,
        __value__: <Self as FromVariant<Symbol!("Group")>>::Value,
    ) -> Self {
        Self::Group(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Dot(<__F0__ as MapType>::Map<Dot>),
    Group(<__F1__ as MapType>::Map<Group<Core>>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Dot(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Dot>>),
    Group(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Group<Core>>>),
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
            Self::Group(__value__) => __PartialShape::Group(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Dot(__value__) => Self::Dot(__value__),
            __PartialShape::Group(__value__) => Self::Group(__value__),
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
            Self::Group(__value__) => __PartialRefShape::Group(__value__),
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
            Self::Group(__value__) => __PartialRefShape::Group(__value__),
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
            __PartialShape::Group(__value__) => {
                ::core::result::Result::Err(__PartialShape::Group(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Group")>
for __PartialShape<__F0__, IsPresent> {
    type Value = Group<Core>;
    type Remainder = __PartialShape<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Group")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Group")>>::Value,
        <Self as ExtractField<Symbol!("Group")>>::Remainder,
    > {
        match self {
            __PartialShape::Dot(__value__) => {
                ::core::result::Result::Err(__PartialShape::Dot(__value__))
            }
            __PartialShape::Group(__value__) => ::core::result::Result::Ok(__value__),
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
            __PartialRefShape::Group(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Group(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Group")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Group<Core>>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Group")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Group")>>::Value,
        <Self as ExtractField<Symbol!("Group")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Dot(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Dot(__value__))
            }
            __PartialRefShape::Group(__value__) => ::core::result::Result::Ok(__value__),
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
