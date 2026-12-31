#![feature(prelude_import)]
//! Rejected derives on several enums: with two bad variants, under `#[derive(CgpVariant)]`, with a
//! type parameter, and inside a function.
//!
//! The tool drops the failure of each call on one of them, and the derives' errors show as rustc
//! wrote them. `#[derive(HasFields)]` accepts the variants of `Slab`, so its call keeps a
//! `[CGP-E003]` for the trait that `Slab` does lack.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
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
#[automatically_derived]
impl ::core::clone::Clone for Circle {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        Circle
    }
}
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
pub enum Shape {
    Circle(Circle),
    Rect { width: f64, height: f64 },
    Line(f64, f64),
}
pub enum Tile {
    Circle(Circle),
    Edge(f64, f64),
}
pub enum Slab {
    Circle(Circle),
    Edge(f64, f64),
}
impl HasFields for Slab {
    type Fields = Enum! { Circle(Circle), Edge(f64, f64) };
}
impl HasFieldsRef for Slab {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle), Edge(&'__a f64, &'__a f64) }
    where
        Self: '__a;
}
impl FromFields for Slab {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Circle(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let Cons(__field_0__, Cons(__field_1__, Nil)) = __field__.value;
                        Self::Edge(__field_0__.value, __field_1__.value)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Slab {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Circle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Edge(__field_0__, __field_1__) => {
                Either::Right(
                    Either::Left(Field {
                        value: Cons(
                            Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            },
                            Cons(
                                Field {
                                    value: __field_1__,
                                    phantom: ::core::marker::PhantomData,
                                },
                                Nil,
                            ),
                        ),
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
        }
    }
}
impl ToFieldsRef for Slab {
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
            Self::Edge(__field_0__, __field_1__) => {
                Either::Right(
                    Either::Left(Field {
                        value: Cons(
                            Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            },
                            Cons(
                                Field {
                                    value: __field_1__,
                                    phantom: ::core::marker::PhantomData,
                                },
                                Nil,
                            ),
                        ),
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
        }
    }
}
pub enum Pair<T> {
    Circle(T),
    Rect { width: f64, height: f64 },
}
fn main() {
    let _ = Shape::Circle(Circle).area();
    let _ = Tile::Circle(Circle).area();
    let _ = Slab::Circle(Circle).area();
    let _ = Pair::Circle(Circle).area();
    pub enum Local {
        Circle(Circle),
        Rect { width: f64, height: f64 },
    }
    (/*ERROR*/);
    let _ = Local::Circle(Circle).area();
}
