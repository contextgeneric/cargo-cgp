#![feature(prelude_import)]
//! Dispatch traits declared in one crate, implemented and dispatched in another.
//!
//! `cgp-test-dispatch-traits` declares the `#[cgp_auto_dispatch]` traits and
//! nothing implementing them. This crate defines the payloads, implements the
//! foreign traits for them alongside the foreign enum-level blanket impl, derives
//! the enum, and calls every dispatched method on it. It also calls the foreign
//! `#[cgp_computer]` and `#[cgp_producer]` providers. The program compiles
//! clean, so the snapshot of cargo-cgp's output is empty.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{Computer, Producer, TryComputer};
use cgp::prelude::*;
use cgp_test_dispatch_traits::{CanDescribe, CheckedHalve, Double, HasShape, UnitScale};
pub struct Triangle {
    pub base: f64,
    pub height: f64,
}
pub struct Hexagon {
    pub side: f64,
}
pub enum Polygon {
    Triangle(Triangle),
    Hexagon(Hexagon),
}
impl HasFields for Polygon {
    type Fields = Enum! { Triangle(Triangle), Hexagon(Hexagon) };
}
impl HasFieldsRef for Polygon {
    type FieldsRef<'__a> = Enum! { Triangle(&'__a Triangle), Hexagon(&'__a Hexagon) }
    where
        Self: '__a;
}
impl FromFields for Polygon {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Triangle(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Hexagon(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Polygon {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Triangle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Hexagon(__field_0__) => {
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
impl ToFieldsRef for Polygon {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Triangle(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Hexagon(__field_0__) => {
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
impl FromVariant<Symbol!("Triangle")> for Polygon {
    type Value = Triangle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Triangle")>,
        __value__: <Self as FromVariant<Symbol!("Triangle")>>::Value,
    ) -> Self {
        Self::Triangle(__value__)
    }
}
impl FromVariant<Symbol!("Hexagon")> for Polygon {
    type Value = Hexagon;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Hexagon")>,
        __value__: <Self as FromVariant<Symbol!("Hexagon")>>::Value,
    ) -> Self {
        Self::Hexagon(__value__)
    }
}
///The partial extractor for [`Polygon`].
pub enum __PartialPolygon<__F0__: MapType, __F1__: MapType> {
    Triangle(<__F0__ as MapType>::Map<Triangle>),
    Hexagon(<__F1__ as MapType>::Map<Hexagon>),
}
///The borrowed partial extractor for [`Polygon`].
pub enum __PartialRefPolygon<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> {
    Triangle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Triangle>>),
    Hexagon(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Hexagon>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialPolygon<__F0__, __F1__> {
    type Target = Polygon;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefPolygon<'__a__, __R__, __F0__, __F1__> {
    type Target = Polygon;
}
impl HasExtractor for Polygon {
    type Extractor = __PartialPolygon<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Triangle(__value__) => __PartialPolygon::Triangle(__value__),
            Self::Hexagon(__value__) => __PartialPolygon::Hexagon(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialPolygon::Triangle(__value__) => Self::Triangle(__value__),
            __PartialPolygon::Hexagon(__value__) => Self::Hexagon(__value__),
        }
    }
}
impl HasExtractorRef for Polygon {
    type ExtractorRef<'__a__> = __PartialRefPolygon<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Triangle(__value__) => __PartialRefPolygon::Triangle(__value__),
            Self::Hexagon(__value__) => __PartialRefPolygon::Hexagon(__value__),
        }
    }
}
impl HasExtractorMut for Polygon {
    type ExtractorMut<'__a__> = __PartialRefPolygon<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Triangle(__value__) => __PartialRefPolygon::Triangle(__value__),
            Self::Hexagon(__value__) => __PartialRefPolygon::Hexagon(__value__),
        }
    }
}
impl FinalizeExtract for __PartialPolygon<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefPolygon<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Triangle")>
for __PartialPolygon<IsPresent, __F1__> {
    type Value = Triangle;
    type Remainder = __PartialPolygon<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Triangle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Triangle")>>::Value,
        <Self as ExtractField<Symbol!("Triangle")>>::Remainder,
    > {
        match self {
            __PartialPolygon::Triangle(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialPolygon::Hexagon(__value__) => {
                ::core::result::Result::Err(__PartialPolygon::Hexagon(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Hexagon")>
for __PartialPolygon<__F0__, IsPresent> {
    type Value = Hexagon;
    type Remainder = __PartialPolygon<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Hexagon")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Hexagon")>>::Value,
        <Self as ExtractField<Symbol!("Hexagon")>>::Remainder,
    > {
        match self {
            __PartialPolygon::Triangle(__value__) => {
                ::core::result::Result::Err(__PartialPolygon::Triangle(__value__))
            }
            __PartialPolygon::Hexagon(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Triangle")>
for __PartialRefPolygon<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Triangle>;
    type Remainder = __PartialRefPolygon<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Triangle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Triangle")>>::Value,
        <Self as ExtractField<Symbol!("Triangle")>>::Remainder,
    > {
        match self {
            __PartialRefPolygon::Triangle(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefPolygon::Hexagon(__value__) => {
                ::core::result::Result::Err(__PartialRefPolygon::Hexagon(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Hexagon")>
for __PartialRefPolygon<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Hexagon>;
    type Remainder = __PartialRefPolygon<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Hexagon")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Hexagon")>>::Value,
        <Self as ExtractField<Symbol!("Hexagon")>>::Remainder,
    > {
        match self {
            __PartialRefPolygon::Triangle(__value__) => {
                ::core::result::Result::Err(__PartialRefPolygon::Triangle(__value__))
            }
            __PartialRefPolygon::Hexagon(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialPolygon<__F0__, __F1__> {
    type Delegate = Polygon;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialPolygon<__F0__, __F1__>
where
    Polygon: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefPolygon<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Polygon;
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
for __PartialRefPolygon<'__a__, __R__, __F0__, __F1__>
where
    Polygon: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl HasShape for Triangle {
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
    fn scale(&mut self, factor: f64) {
        self.base *= factor;
        self.height *= factor;
    }
    fn into_name(self) -> &'static str {
        "triangle"
    }
    fn label(&self, prefix: &str) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{0} triangle", prefix))
        })
    }
}
impl HasShape for Hexagon {
    fn area(&self) -> f64 {
        2.5 * self.side * self.side
    }
    fn scale(&mut self, factor: f64) {
        self.side *= factor;
    }
    fn into_name(self) -> &'static str {
        "hexagon"
    }
    fn label(&self, prefix: &str) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{0} hexagon", prefix))
        })
    }
}
impl CanDescribe for Triangle {
    async fn describe(&self) -> String {
        "a triangle".to_owned()
    }
}
impl CanDescribe for Hexagon {
    async fn describe(&self) -> String {
        "a hexagon".to_owned()
    }
}
pub struct App;
impl DelegateComponent<ErrorTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
fn main() {
    let mut polygon = Polygon::Triangle(Triangle { base: 2.0, height: 3.0 });
    polygon.scale(2.0);
    {
        match (&polygon.area(), &12.0) {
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
        match (&polygon.label("big"), &"big triangle") {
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
    let _ = polygon.describe();
    {
        match (&polygon.into_name(), &"triangle") {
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
    let code = PhantomData::<()>;
    {
        match (&Double::compute(&App, code, 2.0), &4.0) {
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
        match (&CheckedHalve::try_compute(&App, code, 3), &Err("3 is odd".to_owned())) {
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
        match (&UnitScale::produce(&App, code), &1.0) {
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
