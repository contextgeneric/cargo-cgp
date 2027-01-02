#![feature(prelude_import)]
//! CGP's `Struct!` and `Enum!` shape macros written by hand compile cleanly, and the expansion
//! snapshot shows the expand pass printing every field list in the same form.
//!
//! `Person` and `Shape` derive `HasFields`, whose `Fields` the expansion prints as
//! `Struct! { name: String, age: u8 }` and as an `Enum!` with each variant in its shortest
//! spelling. `rebuild` names the record shape in its bound, and `App` keys an `open` dispatch entry
//! by a shape, so the snapshot also shows a written shape surviving expansion unchanged.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::FromFields;
use cgp::prelude::*;
pub struct Person {
    pub name: String,
    pub age: u8,
}
impl HasFields for Person {
    type Fields = Struct! { name: String, age: u8 };
}
impl HasFieldsRef for Person {
    type FieldsRef<'__a> = Struct! { name: &'__a String, age: &'__a u8 }
    where
        Self: '__a;
}
impl FromFields for Person {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            name: __field_0__.value,
            age: __field_1__.value,
        }
    }
}
impl ToFields for Person {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.age,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for Person {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.age,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
pub struct Pair(pub u8, pub u16);
impl HasFields for Pair {
    type Fields = Struct!(u8, u16);
}
impl HasFieldsRef for Pair {
    type FieldsRef<'__a> = Struct!(&'__a u8, &'__a u16) where Self: '__a;
}
impl FromFields for Pair {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self(__field_0__.value, __field_1__.value)
    }
}
impl ToFields for Pair {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.0,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.1,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for Pair {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.0,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.1,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
pub enum Shape {
    Empty,
    Rect { width: f64, height: f64 },
    Pair(u8, u16),
    Circle(f64),
}
impl HasFields for Shape {
    type Fields = Enum! { Empty, Rect { width: f64, height: f64 }, Pair(u8, u16), Circle(f64) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Empty, Rect { width: &'__a f64, height: &'__a f64 }, Pair(&'__a u8, &'__a u16), Circle(&'__a f64) }
    where
        Self: '__a;
}
impl FromFields for Shape {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let Nil = __field__.value;
                Self::Empty
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let Cons(__field_0__, Cons(__field_1__, Nil)) = __field__.value;
                        Self::Rect {
                            width: __field_0__.value,
                            height: __field_1__.value,
                        }
                    }
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let Cons(__field_0__, Cons(__field_1__, Nil)) = __field__
                                    .value;
                                Self::Pair(__field_0__.value, __field_1__.value)
                            }
                            Either::Right(__rest__) => {
                                match __rest__ {
                                    Either::Left(__field__) => {
                                        let __field_0__ = __field__.value;
                                        Self::Circle(__field_0__)
                                    }
                                    Either::Right(__rest__) => match __rest__ {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
impl ToFields for Shape {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Empty => {
                Either::Left(Field {
                    value: Nil,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Rect { width: __field_0__, height: __field_1__ } => {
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
            Self::Pair(__field_0__, __field_1__) => {
                Either::Right(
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
                    ),
                )
            }
            Self::Circle(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Left(Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            }),
                        ),
                    ),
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
            Self::Empty => {
                Either::Left(Field {
                    value: Nil,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Rect { width: __field_0__, height: __field_1__ } => {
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
            Self::Pair(__field_0__, __field_1__) => {
                Either::Right(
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
                    ),
                )
            }
            Self::Circle(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Left(Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            }),
                        ),
                    ),
                )
            }
        }
    }
}
pub fn rebuild<T>(
    fields: Struct! { name: String, age: u8 },
) -> T
where
    T: FromFields<
        Fields = Struct! { name: String, age: u8 },
    >,
{
    T::from_fields(fields)
}
pub trait CanDescribeShape<Shape> {
    fn describe_shape(&self) -> &'static str;
}
impl<__Context__, Shape> CanDescribeShape<Shape> for __Context__
where
    __Context__: ShapeDescriber<__Context__, Shape>,
{
    fn describe_shape(&self) -> &'static str {
        <__Context__ as ShapeDescriber<__Context__, Shape>>::describe_shape(self)
    }
}
///Provider trait for [`CanDescribeShape`]. A provider imports this trait's component key, [`ShapeDescriberComponent`], beside it.
pub trait ShapeDescriber<
    __Context__,
    Shape,
>: IsProviderFor<ShapeDescriberComponent, __Context__, (Shape)> {
    fn describe_shape(__context__: &__Context__) -> &'static str;
}
impl<__Provider__, __Context__, Shape> ShapeDescriber<__Context__, Shape>
for __Provider__
where
    __Provider__: DelegateComponent<ShapeDescriberComponent>
        + IsProviderFor<ShapeDescriberComponent, __Context__, (Shape)>,
    <__Provider__ as DelegateComponent<
        ShapeDescriberComponent,
    >>::Delegate: ShapeDescriber<__Context__, Shape>,
{
    fn describe_shape(__context__: &__Context__) -> &'static str {
        <<__Provider__ as DelegateComponent<
            ShapeDescriberComponent,
        >>::Delegate as ShapeDescriber<__Context__, Shape>>::describe_shape(__context__)
    }
}
///Component marker for [`CanDescribeShape`].
pub struct ShapeDescriberComponent;
impl<__Context__, Shape> ShapeDescriber<__Context__, Shape> for UseContext
where
    __Context__: CanDescribeShape<Shape>,
{
    fn describe_shape(__context__: &__Context__) -> &'static str {
        <__Context__ as CanDescribeShape<Shape>>::describe_shape(__context__)
    }
}
impl<__Context__, Shape> IsProviderFor<ShapeDescriberComponent, __Context__, (Shape)>
for UseContext
where
    __Context__: CanDescribeShape<Shape>,
{}
impl<__Context__, Shape, __Components__, __Path__> ShapeDescriber<__Context__, Shape>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: ShapeDescriber<__Context__, Shape>,
{
    fn describe_shape(__context__: &__Context__) -> &'static str {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate as ShapeDescriber<__Context__, Shape>>::describe_shape(__context__)
    }
}
impl<
    __Context__,
    Shape,
    __Components__,
    __Path__,
> IsProviderFor<ShapeDescriberComponent, __Context__, (Shape)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: IsProviderFor<ShapeDescriberComponent, __Context__, (Shape)>
        + ShapeDescriber<__Context__, Shape>,
{}
impl<__Context__, Shape> ShapeDescriber<__Context__, Shape> for DescribePoint {
    fn describe_shape(__context__: &__Context__) -> &'static str {
        "point"
    }
}
impl<__Context__, Shape> IsProviderFor<ShapeDescriberComponent, __Context__, (Shape)>
for DescribePoint {}
///Provider `DescribePoint` for [`ShapeDescriber`].
pub struct DescribePoint;
pub struct App;
impl DelegateComponent<ShapeDescriberComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ShapeDescriberComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShapeDescriberComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ShapeDescriberComponent),
    >: IsProviderFor<ShapeDescriberComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        ShapeDescriberComponent,
        PathCons<
            Struct! { x: f64, y: f64 },
            __Wildcard__,
        >,
    >,
> for App {
    type Delegate = DescribePoint;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        ShapeDescriberComponent,
        PathCons<
            Struct! { x: f64, y: f64 },
            __Wildcard__,
        >,
    >,
    __Context__,
    __Params__,
> for App
where
    DescribePoint: IsProviderFor<
        PathCons<
            ShapeDescriberComponent,
            PathCons<
                Struct! { x: f64, y: f64 },
                __Wildcard__,
            >,
        >,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<
    ShapeDescriberComponent,
    Struct! { x: f64, y: f64 },
> for App {}
fn main() {
    let person: Person = rebuild(Cons("Ada".to_owned().into(), Cons(36u8.into(), Nil)));
    {
        match (&person.age, &36) {
            (left_val, right_val) => {
                if !(*left_val == *right_val) {
                    let kind = ::core::panicking::AssertKind::Eq;
                    ::core::panicking::assert_failed(
                        kind,
                        &*left_val,
                        &*right_val,
                        ::core::option::Option::None,
                    );
                }
            }
        }
    };
}
