#![feature(prelude_import)]
//! A provider impl for `UseDispatch` beside the one that `#[derive_dispatch]` writes.
//!
//! The macro's impl covers every extensible type, and `String` may become one, so the two overlap.
//! The macro's impl has a dispatch walk among its bounds, as that of `#[cgp_auto_dispatch]` has. It
//! shares its place with the other impls that `#[cgp_component]` writes, so the tool finds more
//! than two impls at the carets. It keeps rustc's `E0119` on `Encoder`, which names neither the
//! macro nor a fix, and drops the one on `IsProviderFor`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::prelude::*;
pub trait CanEncode<T> {
    fn encode(&self, value: &T) -> String;
}
impl<__Context__, T> CanEncode<T> for __Context__
where
    __Context__: Encoder<__Context__, T>,
{
    fn encode(&self, value: &T) -> String {
        <__Context__ as Encoder<__Context__, T>>::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<__Context__, T>: IsProviderFor<EncoderComponent, __Context__, (T)> {
    fn encode(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> Encoder<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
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
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> String;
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
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> String {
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
    fn dispatch(_: &__Context__, __arg_1__: __Extractor__) -> String {
        FinalizeExtract::finalize_extract(__arg_1__)
    }
}
impl<__Context__, T> Encoder<__Context__, T> for UseContext
where
    __Context__: CanEncode<T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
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
    fn encode(__context__: &__Context__, value: &T) -> String {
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
    fn encode(__arg_0__: &__Context__, __arg_1__: &T) -> String {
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
impl<__Context__> Encoder<__Context__, String> for UseDispatch {
    fn encode(__context__: &__Context__, value: &String) -> String {
        value.clone()
    }
}
impl<__Context__> IsProviderFor<EncoderComponent, __Context__, (String)>
for UseDispatch {}
fn main() {}
