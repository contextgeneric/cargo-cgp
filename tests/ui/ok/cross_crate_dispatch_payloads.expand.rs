#![feature(prelude_import)]
//! Dispatch traits, payloads, and enums spread over three crates.
//!
//! `cgp-test-dispatch-traits` declares the `#[cgp_auto_dispatch]` traits,
//! `cgp-test-dispatch-shapes` implements them for its payloads `Circle` and
//! `Square` and derives an enum `Shape` over them, and this crate both calls the
//! dispatched methods on that foreign enum and derives its own enum over the same
//! foreign payloads, which gains the traits through the blanket impl declared two
//! crates up. The program compiles clean, so the snapshot of cargo-cgp's output is
//! empty.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_dispatch_shapes::{Circle, Shape, Square};
use cgp_test_dispatch_traits::{CanDescribe, HasShape};
pub enum Tile {
    Square(Square),
    Circle(Circle),
}
impl HasFields for Tile {
    type Fields = Enum! { Square(Square), Circle(Circle) };
}
impl HasFieldsRef for Tile {
    type FieldsRef<'__a> = Enum! { Square(&'__a Square), Circle(&'__a Circle) }
    where
        Self: '__a;
}
impl FromFields for Tile {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Square(__field_0__)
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
impl ToFields for Tile {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Square(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Circle(__field_0__) => {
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
impl ToFieldsRef for Tile {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Square(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Circle(__field_0__) => {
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
impl FromVariant<Symbol!("Square")> for Tile {
    type Value = Square;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
        __value__: <Self as FromVariant<Symbol!("Square")>>::Value,
    ) -> Self {
        Self::Square(__value__)
    }
}
impl FromVariant<Symbol!("Circle")> for Tile {
    type Value = Circle;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}
///The partial extractor for [`Tile`].
pub enum __PartialTile<__F0__: MapType, __F1__: MapType> {
    Square(<__F0__ as MapType>::Map<Square>),
    Circle(<__F1__ as MapType>::Map<Circle>),
}
///The borrowed partial extractor for [`Tile`].
pub enum __PartialRefTile<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Square(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Square>>),
    Circle(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialTile<__F0__, __F1__> {
    type Target = Tile;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefTile<'__a__, __R__, __F0__, __F1__> {
    type Target = Tile;
}
impl HasExtractor for Tile {
    type Extractor = __PartialTile<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Square(__value__) => __PartialTile::Square(__value__),
            Self::Circle(__value__) => __PartialTile::Circle(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialTile::Square(__value__) => Self::Square(__value__),
            __PartialTile::Circle(__value__) => Self::Circle(__value__),
        }
    }
}
impl HasExtractorRef for Tile {
    type ExtractorRef<'__a__> = __PartialRefTile<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Square(__value__) => __PartialRefTile::Square(__value__),
            Self::Circle(__value__) => __PartialRefTile::Circle(__value__),
        }
    }
}
impl HasExtractorMut for Tile {
    type ExtractorMut<'__a__> = __PartialRefTile<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Square(__value__) => __PartialRefTile::Square(__value__),
            Self::Circle(__value__) => __PartialRefTile::Circle(__value__),
        }
    }
}
impl FinalizeExtract for __PartialTile<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefTile<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Square")>
for __PartialTile<IsPresent, __F1__> {
    type Value = Square;
    type Remainder = __PartialTile<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialTile::Square(__value__) => ::core::result::Result::Ok(__value__),
            __PartialTile::Circle(__value__) => {
                ::core::result::Result::Err(__PartialTile::Circle(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Circle")>
for __PartialTile<__F0__, IsPresent> {
    type Value = Circle;
    type Remainder = __PartialTile<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialTile::Square(__value__) => {
                ::core::result::Result::Err(__PartialTile::Square(__value__))
            }
            __PartialTile::Circle(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Square")>
for __PartialRefTile<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Square>;
    type Remainder = __PartialRefTile<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Square")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Square")>>::Value,
        <Self as ExtractField<Symbol!("Square")>>::Remainder,
    > {
        match self {
            __PartialRefTile::Square(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefTile::Circle(__value__) => {
                ::core::result::Result::Err(__PartialRefTile::Circle(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Circle")>
for __PartialRefTile<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
    type Remainder = __PartialRefTile<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialRefTile::Square(__value__) => {
                ::core::result::Result::Err(__PartialRefTile::Square(__value__))
            }
            __PartialRefTile::Circle(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialTile<__F0__, __F1__> {
    type Delegate = Tile;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialTile<__F0__, __F1__>
where
    Tile: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefTile<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Tile;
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
for __PartialRefTile<'__a__, __R__, __F0__, __F1__>
where
    Tile: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {
    let mut shape = Shape::Circle(Circle { radius: 1.0 });
    shape.scale(2.0);
    {
        match (&shape.area(), &12.0) {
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
        match (&shape.into_name(), &"circle") {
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
    let tile = Tile::Square(Square { side: 3.0 });
    {
        match (&tile.area(), &9.0) {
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
        match (&tile.label("a"), &"a square") {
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
        match (&tile.into_name(), &"square") {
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
