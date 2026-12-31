#![feature(prelude_import)]
//! A variant's payload wired to an aggregate provider whose entry gives another associated type.
//!
//! `App` wires `Pen` to `PenSummarizers`, an aggregate that opens `SummarizerComponent` and wires
//! `Pen` to `SummarizePen`. `SummarizePen` gives `Summary` as `u32`, and dispatch requires the
//! first variant's `String`. The mismatch names `SummarizePen`, which gives the type, rather than
//! the aggregate it is reached through. Its help says that dispatch takes `Summary` from the first
//! variant, so `SummarizePen` must give `String`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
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
pub enum Item {
    Book(Book),
    Pen(Pen),
}
impl HasFields for Item {
    type Fields = Enum! { Book(Book), Pen(Pen) };
}
impl HasFieldsRef for Item {
    type FieldsRef<'__a> = Enum! { Book(&'__a Book), Pen(&'__a Pen) }
    where
        Self: '__a;
}
impl FromFields for Item {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Book(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Pen(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Item {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Book(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Pen(__field_0__) => {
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
impl ToFieldsRef for Item {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Book(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Pen(__field_0__) => {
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
impl FromVariant<Symbol!("Book")> for Item {
    type Value = Book;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Book")>,
        __value__: <Self as FromVariant<Symbol!("Book")>>::Value,
    ) -> Self {
        Self::Book(__value__)
    }
}
impl FromVariant<Symbol!("Pen")> for Item {
    type Value = Pen;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Pen")>,
        __value__: <Self as FromVariant<Symbol!("Pen")>>::Value,
    ) -> Self {
        Self::Pen(__value__)
    }
}
///The partial extractor for [`Item`].
pub enum __PartialItem<__F0__: MapType, __F1__: MapType> {
    Book(<__F0__ as MapType>::Map<Book>),
    Pen(<__F1__ as MapType>::Map<Pen>),
}
///The borrowed partial extractor for [`Item`].
pub enum __PartialRefItem<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Book(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Book>>),
    Pen(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Pen>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialItem<__F0__, __F1__> {
    type Target = Item;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefItem<'__a__, __R__, __F0__, __F1__> {
    type Target = Item;
}
impl HasExtractor for Item {
    type Extractor = __PartialItem<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Book(__value__) => __PartialItem::Book(__value__),
            Self::Pen(__value__) => __PartialItem::Pen(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialItem::Book(__value__) => Self::Book(__value__),
            __PartialItem::Pen(__value__) => Self::Pen(__value__),
        }
    }
}
impl HasExtractorRef for Item {
    type ExtractorRef<'__a__> = __PartialRefItem<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Book(__value__) => __PartialRefItem::Book(__value__),
            Self::Pen(__value__) => __PartialRefItem::Pen(__value__),
        }
    }
}
impl HasExtractorMut for Item {
    type ExtractorMut<'__a__> = __PartialRefItem<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Book(__value__) => __PartialRefItem::Book(__value__),
            Self::Pen(__value__) => __PartialRefItem::Pen(__value__),
        }
    }
}
impl FinalizeExtract for __PartialItem<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefItem<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Book")>
for __PartialItem<IsPresent, __F1__> {
    type Value = Book;
    type Remainder = __PartialItem<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Book")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Book")>>::Value,
        <Self as ExtractField<Symbol!("Book")>>::Remainder,
    > {
        match self {
            __PartialItem::Book(__value__) => ::core::result::Result::Ok(__value__),
            __PartialItem::Pen(__value__) => {
                ::core::result::Result::Err(__PartialItem::Pen(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Pen")> for __PartialItem<__F0__, IsPresent> {
    type Value = Pen;
    type Remainder = __PartialItem<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Pen")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Pen")>>::Value,
        <Self as ExtractField<Symbol!("Pen")>>::Remainder,
    > {
        match self {
            __PartialItem::Book(__value__) => {
                ::core::result::Result::Err(__PartialItem::Book(__value__))
            }
            __PartialItem::Pen(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Book")>
for __PartialRefItem<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Book>;
    type Remainder = __PartialRefItem<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Book")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Book")>>::Value,
        <Self as ExtractField<Symbol!("Book")>>::Remainder,
    > {
        match self {
            __PartialRefItem::Book(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefItem::Pen(__value__) => {
                ::core::result::Result::Err(__PartialRefItem::Pen(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Pen")>
for __PartialRefItem<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Pen>;
    type Remainder = __PartialRefItem<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Pen")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Pen")>>::Value,
        <Self as ExtractField<Symbol!("Pen")>>::Remainder,
    > {
        match self {
            __PartialRefItem::Book(__value__) => {
                ::core::result::Result::Err(__PartialRefItem::Book(__value__))
            }
            __PartialRefItem::Pen(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialItem<__F0__, __F1__> {
    type Delegate = Item;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialItem<__F0__, __F1__>
where
    Item: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefItem<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Item;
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
for __PartialRefItem<'__a__, __R__, __F0__, __F1__>
where
    Item: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Book(pub u32);
pub struct Pen(pub u32);
impl<__Context__> Summarizer<__Context__, Book> for SummarizeBook {
    type Summary = String;
    fn summarize(__context__: &__Context__, value: &Book) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("book of {0} pages", value.0))
        })
    }
}
impl<__Context__> IsProviderFor<SummarizerComponent, __Context__, (Book)>
for SummarizeBook {}
///Provider `SummarizeBook` for [`Summarizer`].
pub struct SummarizeBook;
impl<__Context__> Summarizer<__Context__, Pen> for SummarizePen {
    type Summary = u32;
    fn summarize(__context__: &__Context__, value: &Pen) -> u32 {
        value.0
    }
}
impl<__Context__> IsProviderFor<SummarizerComponent, __Context__, (Pen)>
for SummarizePen {}
///Provider `SummarizePen` for [`Summarizer`].
pub struct SummarizePen;
///Wiring table `PenSummarizers`.
pub struct PenSummarizers;
impl DelegateComponent<SummarizerComponent> for PenSummarizers {
    type Delegate = RedirectLookup<PenSummarizers, Path!(@SummarizerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SummarizerComponent, __Context__, __Params__> for PenSummarizers
where
    RedirectLookup<
        PenSummarizers,
        Path!(@SummarizerComponent),
    >: IsProviderFor<SummarizerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Pen, __Wildcard__>>>
for PenSummarizers {
    type Delegate = SummarizePen;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Pen, __Wildcard__>>,
    __Context__,
    __Params__,
> for PenSummarizers
where
    SummarizePen: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Pen, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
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
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Book, __Wildcard__>>>
for App {
    type Delegate = SummarizeBook;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Book, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    SummarizeBook: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Book, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Pen, __Wildcard__>>> for App {
    type Delegate = PenSummarizers;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Pen, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    PenSummarizers: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Pen, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Item, __Wildcard__>>>
for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Item, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Item, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<SummarizerComponent, Item> for App {}
fn main() {}
