#![feature(prelude_import)]
//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with a repeat expression of
//! an enum without `#[derive(CgpData)]`.
//!
//! The blanket impl needs the enum's `HasFields` and extractor, which `Shape` lacks without the
//! derive. Both types are `Copy`, as a repeat expression needs. The bound-call anchor types the
//! argument `&[Shape::Circle(Circle); 2]` as `&[Shape; 2]`, which fills `total`'s `&[T]`. The
//! anchor therefore walks `Shape: HasArea`. The block leads with
//! ``[CGP-E003] `Shape` does not implement `HasFields` and `HasExtractorRef` ``, and its help says
//! to derive `HasFields` and `ExtractField` on `Shape`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Circle;
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for Circle {}
#[automatically_derived]
impl ::core::clone::Clone for Circle {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        *self
    }
}
#[automatically_derived]
impl ::core::marker::Copy for Circle {}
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
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for Shape {}
#[automatically_derived]
impl ::core::clone::Clone for Shape {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        let _: ::core::clone::AssertParamIsClone<Circle>;
        *self
    }
}
#[automatically_derived]
impl ::core::marker::Copy for Shape {}
fn total<T: HasArea>(items: &[T]) -> f64 {
    items.iter().map(HasArea::area).sum()
}
fn main() {
    let _ = total(&[Shape::Circle(Circle); 2]);
}
