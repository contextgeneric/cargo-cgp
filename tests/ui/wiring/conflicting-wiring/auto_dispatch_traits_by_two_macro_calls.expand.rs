#![feature(prelude_import)]
//! A macro of the program that writes a `#[cgp_auto_dispatch]` trait with an impl for `String`,
//! called twice.
//!
//! Each call gives a conflict of its own, and both have the same two places in the macro. The tool
//! finds the impls of both calls at the carets, four in all, and keeps rustc's `E0119`s. They name
//! neither `#[cgp_auto_dispatch]` nor a fix. One call alone gets a `[CGP-E023]`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
macro_rules! area_of_text {
    () => {
        use cgp::prelude::*; #[cgp_auto_dispatch] pub trait HasArea { fn area(& self) ->
        f64; } impl HasArea for String { fn area(& self) -> f64 { 0.0 } }
    };
}
pub mod first {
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
    impl HasArea for String {
        fn area(&self) -> f64 {
            0.0
        }
    }
}
pub mod second {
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
    impl HasArea for String {
        fn area(&self) -> f64 {
            0.0
        }
    }
}
fn main() {}
