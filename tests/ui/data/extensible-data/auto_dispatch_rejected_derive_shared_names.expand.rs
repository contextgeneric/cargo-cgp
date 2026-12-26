#![feature(prelude_import)]
//! Rejected `#[derive(CgpData)]`s on enums whose names other enums without the derive share:
//! generic enums in two modules, enums in two functions, and enums in two methods of one trait
//! impl.
//!
//! The tool drops the failure of the first two pairs whole, so nothing tells that `tiles::Shape`
//! and the `Form` of `measure_plain` lack the derive. It keeps both failures in the methods,
//! although the one in `measure_rejected` only restates the derive's error.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
pub mod shapes {
    use cgp::prelude::*;
    pub enum Shape<T> {
        Circle(T),
        Rect { width: f64, height: f64 },
    }
}
pub mod tiles {
    pub enum Shape<T> {
        Circle(T),
    }
}
pub fn measure_shapes() {
    let _ = shapes::Shape::Circle(Circle).area();
    let _ = tiles::Shape::Circle(Circle).area();
}
pub fn measure_rejected() {
    enum Form {
        Circle(Circle),
        Line(f64, f64),
    }
    (/*ERROR*/);
    let _ = Form::Circle(Circle).area();
}
pub fn measure_plain() {
    enum Form {
        Circle(Circle),
    }
    let _ = Form::Circle(Circle).area();
}
pub struct App;
pub trait CanMeasure {
    fn measure_rejected(&self);
    fn measure_plain(&self);
}
impl CanMeasure for App {
    fn measure_rejected(&self) {
        enum Piece {
            Circle(Circle),
            Rect { width: f64, height: f64 },
        }
        (/*ERROR*/);
        let _ = Piece::Circle(Circle).area();
    }
    fn measure_plain(&self) {
        enum Piece {
            Circle(Circle),
        }
        let _ = Piece::Circle(Circle).area();
    }
}
fn main() {}
