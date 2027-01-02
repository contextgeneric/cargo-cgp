#![feature(prelude_import)]
//! An enum wired to `UseDispatch` with a payload that is wired to `UseDispatch` too, and gives the
//! associated type another type.
//!
//! The dispatch of `Shape` takes `Summary` from `Dot`, whose provider gives `u32`. The payload
//! `Group` takes it from its own first variant, whose provider `SummarizeLine` gives `u64`. The
//! tool names the mismatch on `UseDispatch`, which the context wires for `Group`. Nothing names
//! `SummarizeLine`, whose type has to change, and no `help` asks to change `UseDispatch`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::prelude::*;
pub trait CanSummarize<T> {
    type Summary;
    fn summarize(&self, value: &T) -> Self::Summary;
}
impl<__Context__, T> CanSummarize<T> for __Context__
where
    __Context__: Summarizer<__Context__, T>,
{
    type Summary = <__Context__ as Summarizer<__Context__, T>>::Summary;
    fn summarize(&self, value: &T) -> Self::Summary {
        <__Context__ as Summarizer<__Context__, T>>::summarize(self, value)
    }
}
///Provider trait for [`CanSummarize`]. A provider imports this trait's component key, [`SummarizerComponent`], beside it.
pub trait Summarizer<
    __Context__,
    T,
>: IsProviderFor<SummarizerComponent, __Context__, (T)> {
    type Summary;
    fn summarize(__context__: &__Context__, value: &T) -> Self::Summary;
}
impl<__Provider__, __Context__, T> Summarizer<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<SummarizerComponent>
        + IsProviderFor<SummarizerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        SummarizerComponent,
    >>::Delegate: Summarizer<__Context__, T>,
{
    type Summary = <<__Provider__ as DelegateComponent<
        SummarizerComponent,
    >>::Delegate as Summarizer<__Context__, T>>::Summary;
    fn summarize(__context__: &__Context__, value: &T) -> Self::Summary {
        <<__Provider__ as DelegateComponent<
            SummarizerComponent,
        >>::Delegate as Summarizer<__Context__, T>>::summarize(__context__, value)
    }
}
///Component marker for [`CanSummarize`].
pub struct SummarizerComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchType__Summarizer__Summary<__Context__, __Inner__> {
    type Summary;
}
impl<
    __Context__,
    __Inner__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchType__Summarizer__Summary<__Context__, __Inner__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Inner__: Summarizer<__Context__, __Value__>,
{
    type Summary = <__Inner__ as Summarizer<__Context__, __Value__>>::Summary;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__Summarizer__summarize<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Summary__,
> {
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> __Summary__;
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Summary__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__Summarizer__summarize<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Summary__,
> for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: Summarizer<__Context__, __Value__, Summary = __Summary__>,
    __Rest__: __CgpDispatchWalk__Summarizer__summarize<
        '__a__,
        __Context__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
        __Summary__,
    >,
{
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> __Summary__ {
        match ExtractField::extract_field(
            __arg_1__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as Summarizer<
                    __Context__,
                    __Value__,
                >>::summarize(__arg_0__, __value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__Summarizer__summarize<
                    '__a__,
                    __Context__,
                    __Inner__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                    __Summary__,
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
    __Summary__,
> __CgpDispatchWalk__Summarizer__summarize<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Summary__,
> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(_: &__Context__, __arg_1__: __Extractor__) -> __Summary__ {
        FinalizeExtract::finalize_extract(__arg_1__)
    }
}
impl<__Context__, T> Summarizer<__Context__, T> for UseContext
where
    __Context__: CanSummarize<T>,
{
    type Summary = <__Context__ as CanSummarize<T>>::Summary;
    fn summarize(__context__: &__Context__, value: &T) -> Self::Summary {
        <__Context__ as CanSummarize<T>>::summarize(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<SummarizerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanSummarize<T>,
{}
impl<__Context__, T, __Components__, __Path__> Summarizer<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Summarizer<__Context__, T>,
{
    type Summary = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate as Summarizer<__Context__, T>>::Summary;
    fn summarize(__context__: &__Context__, value: &T) -> Self::Summary {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Summarizer<__Context__, T>>::summarize(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<SummarizerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<SummarizerComponent, __Context__, (T)>
        + Summarizer<__Context__, T>,
{}
impl<__Context__, T, __Inner__, __Summary__> Summarizer<__Context__, T>
for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    <T as HasFields>::Fields: __CgpDispatchType__Summarizer__Summary<
        __Context__,
        __Inner__,
        Summary = __Summary__,
    >,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Summarizer__summarize<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
        __Summary__,
    >,
{
    type Summary = __Summary__;
    fn summarize(__arg_0__: &__Context__, __arg_1__: &T) -> Self::Summary {
        <<T as HasFields>::Fields as __CgpDispatchWalk__Summarizer__summarize<
            '_,
            __Context__,
            __Inner__,
            _,
            __Summary__,
        >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
    }
}
impl<
    __Context__,
    T,
    __Inner__,
    __Summary__,
> IsProviderFor<SummarizerComponent, __Context__, (T)> for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    <T as HasFields>::Fields: __CgpDispatchType__Summarizer__Summary<
        __Context__,
        __Inner__,
        Summary = __Summary__,
    >,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Summarizer__summarize<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
        __Summary__,
    >,
{}
pub struct Dot;
pub struct Line;
impl<__Context__> Summarizer<__Context__, Dot> for SummarizeDot {
    type Summary = u32;
    fn summarize(__context__: &__Context__, _value: &Dot) -> u32 {
        1
    }
}
impl<__Context__> IsProviderFor<SummarizerComponent, __Context__, (Dot)>
for SummarizeDot {}
///Provider `SummarizeDot` for [`Summarizer`].
pub struct SummarizeDot;
impl<__Context__> Summarizer<__Context__, Line> for SummarizeLine {
    type Summary = u64;
    fn summarize(__context__: &__Context__, _value: &Line) -> u64 {
        1
    }
}
impl<__Context__> IsProviderFor<SummarizerComponent, __Context__, (Line)>
for SummarizeLine {}
///Provider `SummarizeLine` for [`Summarizer`].
pub struct SummarizeLine;
pub enum Group {
    Line(Line),
}
impl HasFields for Group {
    type Fields = Enum! { Line(Line) };
}
impl HasFieldsRef for Group {
    type FieldsRef<'__a> = Enum! { Line(&'__a Line) }
    where
        Self: '__a;
}
impl FromFields for Group {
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
impl ToFields for Group {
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
impl ToFieldsRef for Group {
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
impl FromVariant<Symbol!("Line")> for Group {
    type Value = Line;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
        __value__: <Self as FromVariant<Symbol!("Line")>>::Value,
    ) -> Self {
        Self::Line(__value__)
    }
}
///The partial extractor for [`Group`].
pub enum __PartialGroup<__F0__: MapType> {
    Line(<__F0__ as MapType>::Map<Line>),
}
///The borrowed partial extractor for [`Group`].
pub enum __PartialRefGroup<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Line(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Line>>),
}
impl<__F0__: MapType> PartialData for __PartialGroup<__F0__> {
    type Target = Group;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> PartialData
for __PartialRefGroup<'__a__, __R__, __F0__> {
    type Target = Group;
}
impl HasExtractor for Group {
    type Extractor = __PartialGroup<IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Line(__value__) => __PartialGroup::Line(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialGroup::Line(__value__) => Self::Line(__value__),
        }
    }
}
impl HasExtractorRef for Group {
    type ExtractorRef<'__a__> = __PartialRefGroup<'__a__, IsRef, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Line(__value__) => __PartialRefGroup::Line(__value__),
        }
    }
}
impl HasExtractorMut for Group {
    type ExtractorMut<'__a__> = __PartialRefGroup<'__a__, IsMut, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Line(__value__) => __PartialRefGroup::Line(__value__),
        }
    }
}
impl FinalizeExtract for __PartialGroup<IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefGroup<'__a__, __R__, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl ExtractField<Symbol!("Line")> for __PartialGroup<IsPresent> {
    type Value = Line;
    type Remainder = __PartialGroup<IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialGroup::Line(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef> ExtractField<Symbol!("Line")>
for __PartialRefGroup<'__a__, __R__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Line>;
    type Remainder = __PartialRefGroup<'__a__, __R__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Line")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Line")>>::Value,
        <Self as ExtractField<Symbol!("Line")>>::Remainder,
    > {
        match self {
            __PartialRefGroup::Line(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialGroup<__F0__> {
    type Delegate = Group;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialGroup<__F0__>
where
    Group: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefGroup<'__a__, __R__, __F0__> {
    type Delegate = Group;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefGroup<'__a__, __R__, __F0__>
where
    Group: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub enum Shape {
    Dot(Dot),
    Group(Group),
}
impl HasFields for Shape {
    type Fields = Enum! { Dot(Dot), Group(Group) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Dot(&'__a Dot), Group(&'__a Group) }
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
    type Value = Group;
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
    Group(<__F1__ as MapType>::Map<Group>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Dot(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Dot>>),
    Group(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Group>>),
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
    type Value = Group;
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
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Group>;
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
pub struct App;
impl DelegateComponent<SummarizerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@SummarizerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SummarizerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@SummarizerComponent),
    >: IsProviderFor<SummarizerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Dot, __Wildcard__>>> for App {
    type Delegate = SummarizeDot;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Dot, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    SummarizeDot: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Dot, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Line, __Wildcard__>>>
for App {
    type Delegate = SummarizeLine;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Line, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    SummarizeLine: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Line, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Group, __Wildcard__>>>
for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Group, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Group, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Shape, __Wildcard__>>>
for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Shape, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Shape, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<SummarizerComponent, Shape> for App {}
fn main() {}
