#![feature(prelude_import)]
//! Impls of `#[cgp_auto_dispatch]` traits for an extensible enum named `Nil`, and for one with a
//! type parameter.
//!
//! The tool knows CGP's `Nil` by its definition, so the program's own `Nil` is an extensible type
//! like any other. The second `[CGP-E023]` writes `Shape` with the argument of the impl.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).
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
pub enum Nil {
    Circle(Circle),
}
impl HasFields for Nil {
    type Fields = Enum! { Circle(Circle) };
}
impl HasFieldsRef for Nil {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle) }
    where
        Self: '__a;
}
impl FromFields for Nil {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Circle(__field_0__)
            }
            Either::Right(__rest__) => match __rest__ {}
        }
    }
}
impl ToFields for Nil {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Circle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
        }
    }
}
impl ToFieldsRef for Nil {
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
        }
    }
}
impl FromVariant<Symbol!("Circle")> for Nil {
    type Value = Circle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
///The partial extractor for [`Nil`].
pub enum __PartialNil<__F0__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
}
///The borrowed partial extractor for [`Nil`].
pub enum __PartialRefNil<'__a__, __R__: MapTypeRef, __F0__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
}
impl<__F0__: MapType> PartialData for __PartialNil<__F0__> {
    type Target = Nil;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> PartialData
for __PartialRefNil<'__a__, __R__, __F0__> {
    type Target = Nil;
}
impl HasExtractor for Nil {
    type Extractor = __PartialNil<IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Circle(__value__) => __PartialNil::Circle(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialNil::Circle(__value__) => Self::Circle(__value__),
        }
    }
}
impl HasExtractorRef for Nil {
    type ExtractorRef<'__a__> = __PartialRefNil<'__a__, IsRef, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefNil::Circle(__value__),
        }
    }
}
impl HasExtractorMut for Nil {
    type ExtractorMut<'__a__> = __PartialRefNil<'__a__, IsMut, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Circle(__value__) => __PartialRefNil::Circle(__value__),
        }
    }
}
impl FinalizeExtract for __PartialNil<IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefNil<'__a__, __R__, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl ExtractField<Symbol!("Circle")> for __PartialNil<IsPresent> {
    type Value = Circle;
    type Remainder = __PartialNil<IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialNil::Circle(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef> ExtractField<Symbol!("Circle")>
for __PartialRefNil<'__a__, __R__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
    type Remainder = __PartialRefNil<'__a__, __R__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefNil::Circle(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialNil<__F0__> {
    type Delegate = Nil;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialNil<__F0__>
where
    Nil: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefNil<'__a__, __R__, __F0__> {
    type Delegate = Nil;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefNil<'__a__, __R__, __F0__>
where
    Nil: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl HasArea for Nil {
    fn area(&self) -> f64 {
        0.0
    }
}
pub trait HasScaled<Scale> {
    fn scaled(&self, scale: Scale) -> f64;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasScaled__scaled<'__a__, Scale, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__, __arg_1__: Scale) -> f64;
}
impl<
    '__a__,
    Scale,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasScaled__scaled<'__a__, Scale, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasScaled<Scale>,
    __Rest__: __CgpDispatchWalk__HasScaled__scaled<
        '__a__,
        Scale,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__, __arg_1__: Scale) -> f64 {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasScaled<Scale>>::scaled(__value__, __arg_1__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasScaled__scaled<
                    '__a__,
                    Scale,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__, __arg_1__)
            }
        }
    }
}
impl<
    '__a__,
    Scale,
    __Extractor__,
> __CgpDispatchWalk__HasScaled__scaled<'__a__, Scale, __Extractor__> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__, _: Scale) -> f64 {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__, Scale> HasScaled<Scale> for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasScaled__scaled<
        '__a__,
        Scale,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn scaled(&self, __arg_1__: Scale) -> f64 {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasScaled__scaled<
            '_,
            Scale,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self), __arg_1__)
    }
}
impl<Scale> HasScaled<Scale> for Circle {
    fn scaled(&self, _scale: Scale) -> f64 {
        3.0
    }
}
pub mod shapes {
    use cgp::prelude::*;
    pub enum Shape<T> {
        Circle(super::Circle),
        Other(T),
    }
    impl<T> HasFields for Shape<T> {
        type Fields = Enum! { Circle(super::Circle), Other(T) };
    }
    impl<T> HasFieldsRef for Shape<T> {
        type FieldsRef<'__a> = Enum! { Circle(&'__a super::Circle), Other(&'__a T) }
        where
            Self: '__a;
    }
    impl<T> FromFields for Shape<T> {
        fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
            match __rest__ {
                Either::Left(__field__) => {
                    let __field_0__ = __field__.value;
                    Self::Circle(__field_0__)
                }
                Either::Right(__rest__) => {
                    match __rest__ {
                        Either::Left(__field__) => {
                            let __field_0__ = __field__.value;
                            Self::Other(__field_0__)
                        }
                        Either::Right(__rest__) => match __rest__ {}
                    }
                }
            }
        }
    }
    impl<T> ToFields for Shape<T> {
        fn to_fields(self) -> <Self as HasFields>::Fields {
            match self {
                Self::Circle(__field_0__) => {
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    })
                }
                Self::Other(__field_0__) => {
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
    impl<T> ToFieldsRef for Shape<T> {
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
                Self::Other(__field_0__) => {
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
    impl<T> FromVariant<Symbol!("Circle")> for Shape<T> {
        type Value = super::Circle;
        fn from_variant(
            _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
            __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
        ) -> Self {
            Self::Circle(__value__)
        }
    }
    impl<T> FromVariant<Symbol!("Other")> for Shape<T> {
        type Value = T;
        fn from_variant(
            _tag: ::core::marker::PhantomData<Symbol!("Other")>,
            __value__: <Self as FromVariant<Symbol!("Other")>>::Value,
        ) -> Self {
            Self::Other(__value__)
        }
    }
    ///The partial extractor for [`Shape`].
    pub enum __PartialShape<T, __F0__: MapType, __F1__: MapType> {
        Circle(<__F0__ as MapType>::Map<super::Circle>),
        Other(<__F1__ as MapType>::Map<T>),
    }
    ///The borrowed partial extractor for [`Shape`].
    pub enum __PartialRefShape<
        '__a__,
        __R__: MapTypeRef,
        T: '__a__,
        __F0__: MapType,
        __F1__: MapType,
    > {
        Circle(
            <__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, super::Circle>>,
        ),
        Other(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, T>>),
    }
    impl<T, __F0__: MapType, __F1__: MapType> PartialData
    for __PartialShape<T, __F0__, __F1__> {
        type Target = Shape<T>;
    }
    impl<'__a__, __R__: MapTypeRef, T, __F0__: MapType, __F1__: MapType> PartialData
    for __PartialRefShape<'__a__, __R__, T, __F0__, __F1__> {
        type Target = Shape<T>;
    }
    impl<T> HasExtractor for Shape<T> {
        type Extractor = __PartialShape<T, IsPresent, IsPresent>;
        fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
            match self {
                Self::Circle(__value__) => __PartialShape::Circle(__value__),
                Self::Other(__value__) => __PartialShape::Other(__value__),
            }
        }
        fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
            match __extractor__ {
                __PartialShape::Circle(__value__) => Self::Circle(__value__),
                __PartialShape::Other(__value__) => Self::Other(__value__),
            }
        }
    }
    impl<T> HasExtractorRef for Shape<T> {
        type ExtractorRef<'__a__> = __PartialRefShape<
            '__a__,
            IsRef,
            T,
            IsPresent,
            IsPresent,
        >
        where
            Self: '__a__;
        fn extractor_ref<'__a__>(
            &'__a__ self,
        ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
            match self {
                Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
                Self::Other(__value__) => __PartialRefShape::Other(__value__),
            }
        }
    }
    impl<T> HasExtractorMut for Shape<T> {
        type ExtractorMut<'__a__> = __PartialRefShape<
            '__a__,
            IsMut,
            T,
            IsPresent,
            IsPresent,
        >
        where
            Self: '__a__;
        fn extractor_mut<'__a__>(
            &'__a__ mut self,
        ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
            match self {
                Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
                Self::Other(__value__) => __PartialRefShape::Other(__value__),
            }
        }
    }
    impl<T> FinalizeExtract for __PartialShape<T, IsVoid, IsVoid> {
        fn finalize_extract<__T__>(self) -> __T__ {
            match self {}
        }
    }
    impl<'__a__, __R__: MapTypeRef, T> FinalizeExtract
    for __PartialRefShape<'__a__, __R__, T, IsVoid, IsVoid> {
        fn finalize_extract<__T__>(self) -> __T__ {
            match self {}
        }
    }
    impl<T, __F1__: MapType> ExtractField<Symbol!("Circle")>
    for __PartialShape<T, IsPresent, __F1__> {
        type Value = super::Circle;
        type Remainder = __PartialShape<T, IsVoid, __F1__>;
        fn extract_field(
            self,
            _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        ) -> ::core::result::Result<
            <Self as ExtractField<Symbol!("Circle")>>::Value,
            <Self as ExtractField<Symbol!("Circle")>>::Remainder,
        > {
            match self {
                __PartialShape::Circle(__value__) => {
                    ::core::result::Result::Ok(__value__)
                }
                __PartialShape::Other(__value__) => {
                    ::core::result::Result::Err(__PartialShape::Other(__value__))
                }
            }
        }
    }
    impl<T, __F0__: MapType> ExtractField<Symbol!("Other")>
    for __PartialShape<T, __F0__, IsPresent> {
        type Value = T;
        type Remainder = __PartialShape<T, __F0__, IsVoid>;
        fn extract_field(
            self,
            _tag: ::core::marker::PhantomData<Symbol!("Other")>,
        ) -> ::core::result::Result<
            <Self as ExtractField<Symbol!("Other")>>::Value,
            <Self as ExtractField<Symbol!("Other")>>::Remainder,
        > {
            match self {
                __PartialShape::Circle(__value__) => {
                    ::core::result::Result::Err(__PartialShape::Circle(__value__))
                }
                __PartialShape::Other(__value__) => ::core::result::Result::Ok(__value__),
            }
        }
    }
    impl<'__a__, __R__: MapTypeRef, T, __F1__: MapType> ExtractField<Symbol!("Circle")>
    for __PartialRefShape<'__a__, __R__, T, IsPresent, __F1__> {
        type Value = <__R__ as MapTypeRef>::Map<'__a__, super::Circle>;
        type Remainder = __PartialRefShape<'__a__, __R__, T, IsVoid, __F1__>;
        fn extract_field(
            self,
            _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        ) -> ::core::result::Result<
            <Self as ExtractField<Symbol!("Circle")>>::Value,
            <Self as ExtractField<Symbol!("Circle")>>::Remainder,
        > {
            match self {
                __PartialRefShape::Circle(__value__) => {
                    ::core::result::Result::Ok(__value__)
                }
                __PartialRefShape::Other(__value__) => {
                    ::core::result::Result::Err(__PartialRefShape::Other(__value__))
                }
            }
        }
    }
    impl<'__a__, __R__: MapTypeRef, T, __F0__: MapType> ExtractField<Symbol!("Other")>
    for __PartialRefShape<'__a__, __R__, T, __F0__, IsPresent> {
        type Value = <__R__ as MapTypeRef>::Map<'__a__, T>;
        type Remainder = __PartialRefShape<'__a__, __R__, T, __F0__, IsVoid>;
        fn extract_field(
            self,
            _tag: ::core::marker::PhantomData<Symbol!("Other")>,
        ) -> ::core::result::Result<
            <Self as ExtractField<Symbol!("Other")>>::Value,
            <Self as ExtractField<Symbol!("Other")>>::Remainder,
        > {
            match self {
                __PartialRefShape::Circle(__value__) => {
                    ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
                }
                __PartialRefShape::Other(__value__) => {
                    ::core::result::Result::Ok(__value__)
                }
            }
        }
    }
    impl<
        T,
        __F0__: MapType,
        __F1__: MapType,
        __Component__,
    > DelegateComponent<__Component__> for __PartialShape<T, __F0__, __F1__> {
        type Delegate = Shape<T>;
    }
    impl<
        T,
        __F0__: MapType,
        __F1__: MapType,
        __Component__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<__Component__, __Context__, __Params__>
    for __PartialShape<T, __F0__, __F1__>
    where
        Shape<T>: IsProviderFor<__Component__, __Context__, __Params__>,
    {}
    impl<
        '__a__,
        __R__: MapTypeRef,
        T: '__a__,
        __F0__: MapType,
        __F1__: MapType,
        __Component__,
    > DelegateComponent<__Component__>
    for __PartialRefShape<'__a__, __R__, T, __F0__, __F1__> {
        type Delegate = Shape<T>;
    }
    impl<
        '__a__,
        __R__: MapTypeRef,
        T: '__a__,
        __F0__: MapType,
        __F1__: MapType,
        __Component__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<__Component__, __Context__, __Params__>
    for __PartialRefShape<'__a__, __R__, T, __F0__, __F1__>
    where
        Shape<T>: IsProviderFor<__Component__, __Context__, __Params__>,
    {}
}
impl HasScaled<f64> for shapes::Shape<Circle> {
    fn scaled(&self, _scale: f64) -> f64 {
        0.0
    }
}
fn main() {}
