#![feature(prelude_import)]
//! `#[cgp_auto_dispatch]` across the method shapes its expansion distinguishes:
//! a `&self` method, a `&mut self` method taking an argument, a by-value `self`
//! method, a method borrowing through an elided lifetime, and an async method
//! stacked with `#[async_trait]`. The program compiles clean, so the snapshot of
//! cargo-cgp's output is empty; the `.expand.rs` pins the enum-level blanket
//! impls and the per-variant computers the macro generates, each a helper
//! function with its provider impl and promotion wiring.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Circle {
    pub radius: f64,
}
pub struct Square {
    pub side: f64,
}
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
impl HasFields for Shape {
    type Fields = Enum! { Circle(Circle), Square(Square) };
}
impl HasFieldsRef for Shape {
    type FieldsRef<'__a> = Enum! { Circle(&'__a Circle), Square(&'__a Square) }
    where
        Self: '__a;
}
impl FromFields for Shape {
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
                        Self::Square(__field_0__)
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
            Self::Circle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Square(__field_0__) => {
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
            Self::Circle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Square(__field_0__) => {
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
impl FromVariant<Symbol!("Circle")> for Shape {
    type Value = Circle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
impl FromVariant<Symbol!("Square")> for Shape {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
        __value__: <Self as FromVariant<Symbol!("Square")>>::Value,
    ) -> Self {
        Self::Square(__value__)
    }
}
///The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
    Square(<__F1__ as MapType>::Map<Square>),
}
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
    Square(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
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
            Self::Circle(__value__) => __PartialShape::Circle(__value__),
            Self::Square(__value__) => __PartialShape::Square(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialShape::Circle(__value__) => Self::Circle(__value__),
            __PartialShape::Square(__value__) => Self::Square(__value__),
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
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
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
            Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
            Self::Square(__value__) => __PartialRefShape::Square(__value__),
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
impl<__F1__: MapType> ExtractField<Symbol!("Circle")>
for __PartialShape<IsPresent, __F1__> {
    type Value = Circle;
    type Remainder = __PartialShape<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialShape::Square(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialShape<__F0__, IsPresent> {
    type Value = Square;
    type Remainder = __PartialShape<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Circle(__value__))
            }
            __PartialShape::Square(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Circle")>
for __PartialRefShape<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
    type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefShape::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Square(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Square")>
for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialRefShape::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
            }
            __PartialRefShape::Square(__value__) => ::core::result::Result::Ok(__value__),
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
pub trait HasShape {
    fn area(&self) -> f64;
    fn scale(&mut self, factor: f64);
    fn into_name(self) -> &'static str;
    fn label(&self, prefix: &str) -> String;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasShape__area<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> f64;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasShape__area<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasShape,
    __Rest__: __CgpDispatchWalk__HasShape__area<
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
                <__Value__ as HasShape>::area(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasShape__area<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasShape__area<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasShape__scale<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__, __arg_1__: f64);
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasShape__scale<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ mut __Value__>,
    __Value__: HasShape,
    __Rest__: __CgpDispatchWalk__HasShape__scale<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__, __arg_1__: f64) {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasShape>::scale(__value__, __arg_1__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasShape__scale<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__, __arg_1__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasShape__scale<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__, _: f64) {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasShape__into_name<__Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> &'static str;
}
impl<
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasShape__into_name<__Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Extractor__: ExtractField<__Tag__, Value = __Value__>,
    __Value__: HasShape,
    __Rest__: __CgpDispatchWalk__HasShape__into_name<
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> &'static str {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasShape>::into_name(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasShape__into_name<
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<__Extractor__> __CgpDispatchWalk__HasShape__into_name<__Extractor__> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> &'static str {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasShape__label<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__, __arg_1__: &str) -> String;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasShape__label<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasShape,
    __Rest__: __CgpDispatchWalk__HasShape__label<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__, __arg_1__: &str) -> String {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasShape>::label(__value__, __arg_1__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasShape__label<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__, __arg_1__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasShape__label<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__, _: &str) -> String {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__> HasShape for __Variants__
where
    __Variants__: HasFields + HasExtractorRef + HasExtractorMut + HasExtractor,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasShape__area<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasShape__scale<
        '__a__,
        <__Variants__ as HasExtractorMut>::ExtractorMut<'__a__>,
    >,
    <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasShape__into_name<
        <__Variants__ as HasExtractor>::Extractor,
    >,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasShape__label<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn area(&self) -> f64 {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasShape__area<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
    fn scale(&mut self, __arg_1__: f64) {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasShape__scale<
            '_,
            _,
        >>::dispatch(HasExtractorMut::extractor_mut(self), __arg_1__)
    }
    fn into_name(self) -> &'static str {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasShape__into_name<
            _,
        >>::dispatch(HasExtractor::to_extractor(self))
    }
    fn label(&self, __arg_1__: &str) -> String {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasShape__label<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self), __arg_1__)
    }
}
#[allow(async_fn_in_trait)]
pub trait CanDescribe {
    async fn describe(&self) -> String;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__CanDescribe__describe<__Extractor__> {
    fn dispatch(
        __arg_0__: __Extractor__,
    ) -> impl ::core::future::Future<Output = String>;
}
impl<
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__CanDescribe__describe<__Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Extractor__: ExtractField<__Tag__>,
    <__Extractor__ as ExtractField<__Tag__>>::Value: ::core::borrow::Borrow<__Value__>,
    __Value__: CanDescribe,
    __Rest__: __CgpDispatchWalk__CanDescribe__describe<
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(
        __arg_0__: __Extractor__,
    ) -> impl ::core::future::Future<Output = String> {
        async move {
            match ExtractField::extract_field(
                __arg_0__,
                ::core::marker::PhantomData::<__Tag__>,
            ) {
                ::core::result::Result::Ok(__value__) => {
                    <__Value__ as CanDescribe>::describe(
                            ::core::borrow::Borrow::<__Value__>::borrow(&__value__),
                        )
                        .await
                }
                ::core::result::Result::Err(__remainder__) => {
                    <__Rest__ as __CgpDispatchWalk__CanDescribe__describe<
                        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                    >>::dispatch(__remainder__)
                        .await
                }
            }
        }
    }
}
impl<__Extractor__> __CgpDispatchWalk__CanDescribe__describe<__Extractor__> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(
        __arg_0__: __Extractor__,
    ) -> impl ::core::future::Future<Output = String> {
        async move { FinalizeExtract::finalize_extract(__arg_0__) }
    }
}
impl<__Variants__> CanDescribe for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanDescribe__describe<
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    async fn describe(&self) -> String {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanDescribe__describe<
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
            .await
    }
}
impl HasShape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.radius * self.radius
    }
    fn scale(&mut self, factor: f64) {
        self.radius *= factor;
    }
    fn into_name(self) -> &'static str {
        "circle"
    }
    fn label(&self, prefix: &str) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{0} circle", prefix))
        })
    }
}
impl HasShape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn scale(&mut self, factor: f64) {
        self.side *= factor;
    }
    fn into_name(self) -> &'static str {
        "square"
    }
    fn label(&self, prefix: &str) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{0} square", prefix))
        })
    }
}
impl CanDescribe for Circle {
    async fn describe(&self) -> String {
        "a circle".to_owned()
    }
}
impl CanDescribe for Square {
    async fn describe(&self) -> String {
        "a square".to_owned()
    }
}
fn main() {
    let mut shape = Shape::Square(Square { side: 2.0 });
    shape.scale(2.0);
    {
        match (&shape.area(), &16.0) {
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
    {
        match (&shape.label("big"), &"big square") {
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
    let _ = shape.describe();
    {
        match (&shape.into_name(), &"square") {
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
