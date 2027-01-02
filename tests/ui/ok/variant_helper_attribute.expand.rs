#![feature(prelude_import)]
//! Clean compile: a variant helper attribute of another derive on a `#[derive(CgpData)]` enum.
//!
//! `#[default]` belongs to `#[derive(Default)]`, which the enum has. The extractor's companion
//! enums copy each variant but keep only its documentation, so the `#[default]` stays on `Mode`, as
//! the expansion shows. A `#[cfg]` or `#[cfg_attr]` needs no mention: the compiler evaluates both
//! before a derive sees its input, so neither reaches the filter.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub enum Mode {
    #[default]
    Off,
    On(u64),
}
#[automatically_derived]
impl ::core::default::Default for Mode {
    #[inline]
    fn default() -> Self {
        Self::Off
    }
}
impl HasFields for Mode {
    type Fields = Enum! { Off, On(u64) };
}
impl HasFieldsRef for Mode {
    type FieldsRef<'__a> = Enum! { Off, On(&'__a u64) }
    where
        Self: '__a;
}
impl FromFields for Mode {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let Nil = __field__.value;
                Self::Off
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::On(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Mode {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Off => {
                Either::Left(Field {
                    value: Nil,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::On(__field_0__) => {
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
impl ToFieldsRef for Mode {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Off => {
                Either::Left(Field {
                    value: Nil,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::On(__field_0__) => {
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
impl FromVariant<Symbol!("Off")> for Mode {
    type Value = Nil;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Off")>,
        _: <Self as FromVariant<Symbol!("Off")>>::Value,
    ) -> Self {
        Self::Off {}
    }
}
impl FromVariant<Symbol!("On")> for Mode {
    type Value = u64;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("On")>,
        __value__: <Self as FromVariant<Symbol!("On")>>::Value,
    ) -> Self {
        Self::On(__value__)
    }
}
///The partial extractor for [`Mode`].
pub enum __PartialMode<__F0__: MapType, __F1__: MapType> {
    Off(<__F0__ as MapType>::Map<Nil>),
    On(<__F1__ as MapType>::Map<u64>),
}
///The borrowed partial extractor for [`Mode`].
pub enum __PartialRefMode<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Off(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
    On(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialMode<__F0__, __F1__> {
    type Target = Mode;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefMode<'__a__, __R__, __F0__, __F1__> {
    type Target = Mode;
}
impl HasExtractor for Mode {
    type Extractor = __PartialMode<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Off { .. } => __PartialMode::Off(Nil),
            Self::On(__value__) => __PartialMode::On(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialMode::Off(_) => Self::Off {},
            __PartialMode::On(__value__) => Self::On(__value__),
        }
    }
}
impl HasExtractorRef for Mode {
    type ExtractorRef<'__a__> = __PartialRefMode<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Off { .. } => __PartialRefMode::Off(&Nil),
            Self::On(__value__) => __PartialRefMode::On(__value__),
        }
    }
}
impl HasExtractorMut for Mode {
    type ExtractorMut<'__a__> = __PartialRefMode<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Off { .. } => __PartialRefMode::Off(Box::leak(Box::new(Nil))),
            Self::On(__value__) => __PartialRefMode::On(__value__),
        }
    }
}
impl FinalizeExtract for __PartialMode<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefMode<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Off")> for __PartialMode<IsPresent, __F1__> {
    type Value = Nil;
    type Remainder = __PartialMode<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Off")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Off")>>::Value,
        <Self as ExtractField<Symbol!("Off")>>::Remainder,
    > {
        match self {
            __PartialMode::Off(__value__) => ::core::result::Result::Ok(__value__),
            __PartialMode::On(__value__) => {
                ::core::result::Result::Err(__PartialMode::On(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("On")> for __PartialMode<__F0__, IsPresent> {
    type Value = u64;
    type Remainder = __PartialMode<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("On")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("On")>>::Value,
        <Self as ExtractField<Symbol!("On")>>::Remainder,
    > {
        match self {
            __PartialMode::Off(__value__) => {
                ::core::result::Result::Err(__PartialMode::Off(__value__))
            }
            __PartialMode::On(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Off")>
for __PartialRefMode<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
    type Remainder = __PartialRefMode<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Off")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Off")>>::Value,
        <Self as ExtractField<Symbol!("Off")>>::Remainder,
    > {
        match self {
            __PartialRefMode::Off(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefMode::On(__value__) => {
                ::core::result::Result::Err(__PartialRefMode::On(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("On")>
for __PartialRefMode<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
    type Remainder = __PartialRefMode<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("On")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("On")>>::Value,
        <Self as ExtractField<Symbol!("On")>>::Remainder,
    > {
        match self {
            __PartialRefMode::Off(__value__) => {
                ::core::result::Result::Err(__PartialRefMode::Off(__value__))
            }
            __PartialRefMode::On(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialMode<__F0__, __F1__> {
    type Delegate = Mode;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialMode<__F0__, __F1__>
where
    Mode: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefMode<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Mode;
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
for __PartialRefMode<'__a__, __R__, __F0__, __F1__>
where
    Mode: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {}
