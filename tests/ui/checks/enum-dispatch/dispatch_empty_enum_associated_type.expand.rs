#![feature(prelude_import)]
//! An enum without variants wired to `UseDispatch` for a component with an associated type.
//!
//! `UseDispatch` takes each associated type from the first variant's provider, and an enum without
//! variants has none. The tool's tree ends at `` `Sum![]: __Summarizer__type__Summary<App, UseContext>` ``,
//! the hidden helper's bound on the empty variant list, without a `[CGP-E001]` headline.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//!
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
pub enum Never {}
impl HasFields for Never {
    type Fields = Void;
}
impl HasFieldsRef for Never {
    type FieldsRef<'__a> = Void where Self: '__a;
}
impl FromFields for Never {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {}
    }
}
impl ToFields for Never {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {}
    }
}
impl ToFieldsRef for Never {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match *self {}
    }
}
///The partial extractor for [`Never`].
pub enum __PartialNever {}
///The borrowed partial extractor for [`Never`].
pub enum __PartialRefNever {}
impl PartialData for __PartialNever {
    type Target = Never;
}
impl PartialData for __PartialRefNever {
    type Target = Never;
}
impl HasExtractor for Never {
    type Extractor = __PartialNever;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {}
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {}
    }
}
impl HasExtractorRef for Never {
    type ExtractorRef<'__a__> = __PartialRefNever where Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match *self {}
    }
}
impl HasExtractorMut for Never {
    type ExtractorMut<'__a__> = __PartialRefNever where Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match *self {}
    }
}
impl FinalizeExtract for __PartialNever {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl FinalizeExtract for __PartialRefNever {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__Component__> DelegateComponent<__Component__> for __PartialNever {
    type Delegate = Never;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialNever
where
    Never: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<__Component__> DelegateComponent<__Component__> for __PartialRefNever {
    type Delegate = Never;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialRefNever
where
    Never: IsProviderFor<__Component__, __Context__, __Params__>,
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
> DelegateComponent<PathCons<SummarizerComponent, PathCons<Never, __Wildcard__>>>
for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<SummarizerComponent, PathCons<Never, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<SummarizerComponent, PathCons<Never, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<SummarizerComponent, Never> for App {}
fn main() {}
