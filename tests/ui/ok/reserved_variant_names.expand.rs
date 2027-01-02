#![feature(prelude_import)]
//! Clean compile: an enum whose variants are named after the associated types the variant derives
//! implement, under `#[derive(CgpData)]`.
//!
//! The derives name `Value`, `Remainder`, `Extractor`, `ExtractorRef`, `ExtractorMut`, `Fields`, and
//! `FieldsRef` through qualified projections such as `<Self as ExtractField<Tag>>::Value`, which the
//! expansion shows, so a variant with any of those names cannot make a generated path ambiguous.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub enum Token {
    Value(u64),
    Remainder(u64),
    Extractor(String),
    ExtractorRef(String),
    ExtractorMut(String),
    Fields(bool),
    FieldsRef(char),
}
impl HasFields for Token {
    type Fields = Enum! { Value(u64), Remainder(u64), Extractor(String), ExtractorRef(String), ExtractorMut(String), Fields(bool), FieldsRef(char) };
}
impl HasFieldsRef for Token {
    type FieldsRef<'__a> = Enum! { Value(&'__a u64), Remainder(&'__a u64), Extractor(&'__a String), ExtractorRef(&'__a String), ExtractorMut(&'__a String), Fields(&'__a bool), FieldsRef(&'__a char) }
    where
        Self: '__a;
}
impl FromFields for Token {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Value(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Remainder(__field_0__)
                    }
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let __field_0__ = __field__.value;
                                Self::Extractor(__field_0__)
                            }
                            Either::Right(__rest__) => {
                                match __rest__ {
                                    Either::Left(__field__) => {
                                        let __field_0__ = __field__.value;
                                        Self::ExtractorRef(__field_0__)
                                    }
                                    Either::Right(__rest__) => {
                                        match __rest__ {
                                            Either::Left(__field__) => {
                                                let __field_0__ = __field__.value;
                                                Self::ExtractorMut(__field_0__)
                                            }
                                            Either::Right(__rest__) => {
                                                match __rest__ {
                                                    Either::Left(__field__) => {
                                                        let __field_0__ = __field__.value;
                                                        Self::Fields(__field_0__)
                                                    }
                                                    Either::Right(__rest__) => {
                                                        match __rest__ {
                                                            Either::Left(__field__) => {
                                                                let __field_0__ = __field__.value;
                                                                Self::FieldsRef(__field_0__)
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
                    }
                }
            }
        }
    }
}
impl ToFields for Token {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Value(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Remainder(__field_0__) => {
                Either::Right(
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
            Self::Extractor(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        }),
                    ),
                )
            }
            Self::ExtractorRef(__field_0__) => {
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
            Self::ExtractorMut(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Right(
                                Either::Left(Field {
                                    value: __field_0__,
                                    phantom: ::core::marker::PhantomData,
                                }),
                            ),
                        ),
                    ),
                )
            }
            Self::Fields(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Right(
                                Either::Right(
                                    Either::Left(Field {
                                        value: __field_0__,
                                        phantom: ::core::marker::PhantomData,
                                    }),
                                ),
                            ),
                        ),
                    ),
                )
            }
            Self::FieldsRef(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Right(
                                Either::Right(
                                    Either::Right(
                                        Either::Left(Field {
                                            value: __field_0__,
                                            phantom: ::core::marker::PhantomData,
                                        }),
                                    ),
                                ),
                            ),
                        ),
                    ),
                )
            }
        }
    }
}
impl ToFieldsRef for Token {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Value(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Remainder(__field_0__) => {
                Either::Right(
                    Either::Left(Field {
                        value: __field_0__,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
            Self::Extractor(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        }),
                    ),
                )
            }
            Self::ExtractorRef(__field_0__) => {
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
            Self::ExtractorMut(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Right(
                                Either::Left(Field {
                                    value: __field_0__,
                                    phantom: ::core::marker::PhantomData,
                                }),
                            ),
                        ),
                    ),
                )
            }
            Self::Fields(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Right(
                                Either::Right(
                                    Either::Left(Field {
                                        value: __field_0__,
                                        phantom: ::core::marker::PhantomData,
                                    }),
                                ),
                            ),
                        ),
                    ),
                )
            }
            Self::FieldsRef(__field_0__) => {
                Either::Right(
                    Either::Right(
                        Either::Right(
                            Either::Right(
                                Either::Right(
                                    Either::Right(
                                        Either::Left(Field {
                                            value: __field_0__,
                                            phantom: ::core::marker::PhantomData,
                                        }),
                                    ),
                                ),
                            ),
                        ),
                    ),
                )
            }
        }
    }
}
impl FromVariant<Symbol!("Value")> for Token {
    type Value = u64;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Value")>,
        __value__: <Self as FromVariant<Symbol!("Value")>>::Value,
    ) -> Self {
        Self::Value(__value__)
    }
}
impl FromVariant<Symbol!("Remainder")> for Token {
    type Value = u64;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Remainder")>,
        __value__: <Self as FromVariant<Symbol!("Remainder")>>::Value,
    ) -> Self {
        Self::Remainder(__value__)
    }
}
impl FromVariant<Symbol!("Extractor")> for Token {
    type Value = String;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Extractor")>,
        __value__: <Self as FromVariant<Symbol!("Extractor")>>::Value,
    ) -> Self {
        Self::Extractor(__value__)
    }
}
impl FromVariant<Symbol!("ExtractorRef")> for Token {
    type Value = String;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("ExtractorRef")>,
        __value__: <Self as FromVariant<Symbol!("ExtractorRef")>>::Value,
    ) -> Self {
        Self::ExtractorRef(__value__)
    }
}
impl FromVariant<Symbol!("ExtractorMut")> for Token {
    type Value = String;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("ExtractorMut")>,
        __value__: <Self as FromVariant<Symbol!("ExtractorMut")>>::Value,
    ) -> Self {
        Self::ExtractorMut(__value__)
    }
}
impl FromVariant<Symbol!("Fields")> for Token {
    type Value = bool;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Fields")>,
        __value__: <Self as FromVariant<Symbol!("Fields")>>::Value,
    ) -> Self {
        Self::Fields(__value__)
    }
}
impl FromVariant<Symbol!("FieldsRef")> for Token {
    type Value = char;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("FieldsRef")>,
        __value__: <Self as FromVariant<Symbol!("FieldsRef")>>::Value,
    ) -> Self {
        Self::FieldsRef(__value__)
    }
}
///The partial extractor for [`Token`].
pub enum __PartialToken<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> {
    Value(<__F0__ as MapType>::Map<u64>),
    Remainder(<__F1__ as MapType>::Map<u64>),
    Extractor(<__F2__ as MapType>::Map<String>),
    ExtractorRef(<__F3__ as MapType>::Map<String>),
    ExtractorMut(<__F4__ as MapType>::Map<String>),
    Fields(<__F5__ as MapType>::Map<bool>),
    FieldsRef(<__F6__ as MapType>::Map<char>),
}
///The borrowed partial extractor for [`Token`].
pub enum __PartialRefToken<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> {
    Value(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
    Remainder(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
    Extractor(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, String>>),
    ExtractorRef(<__F3__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, String>>),
    ExtractorMut(<__F4__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, String>>),
    Fields(<__F5__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, bool>>),
    FieldsRef(<__F6__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, char>>),
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> PartialData
for __PartialToken<__F0__, __F1__, __F2__, __F3__, __F4__, __F5__, __F6__> {
    type Target = Token;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> PartialData
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    __F3__,
    __F4__,
    __F5__,
    __F6__,
> {
    type Target = Token;
}
impl HasExtractor for Token {
    type Extractor = __PartialToken<
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
    >;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Value(__value__) => __PartialToken::Value(__value__),
            Self::Remainder(__value__) => __PartialToken::Remainder(__value__),
            Self::Extractor(__value__) => __PartialToken::Extractor(__value__),
            Self::ExtractorRef(__value__) => __PartialToken::ExtractorRef(__value__),
            Self::ExtractorMut(__value__) => __PartialToken::ExtractorMut(__value__),
            Self::Fields(__value__) => __PartialToken::Fields(__value__),
            Self::FieldsRef(__value__) => __PartialToken::FieldsRef(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialToken::Value(__value__) => Self::Value(__value__),
            __PartialToken::Remainder(__value__) => Self::Remainder(__value__),
            __PartialToken::Extractor(__value__) => Self::Extractor(__value__),
            __PartialToken::ExtractorRef(__value__) => Self::ExtractorRef(__value__),
            __PartialToken::ExtractorMut(__value__) => Self::ExtractorMut(__value__),
            __PartialToken::Fields(__value__) => Self::Fields(__value__),
            __PartialToken::FieldsRef(__value__) => Self::FieldsRef(__value__),
        }
    }
}
impl HasExtractorRef for Token {
    type ExtractorRef<'__a__> = __PartialRefToken<
        '__a__,
        IsRef,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
    >
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Value(__value__) => __PartialRefToken::Value(__value__),
            Self::Remainder(__value__) => __PartialRefToken::Remainder(__value__),
            Self::Extractor(__value__) => __PartialRefToken::Extractor(__value__),
            Self::ExtractorRef(__value__) => __PartialRefToken::ExtractorRef(__value__),
            Self::ExtractorMut(__value__) => __PartialRefToken::ExtractorMut(__value__),
            Self::Fields(__value__) => __PartialRefToken::Fields(__value__),
            Self::FieldsRef(__value__) => __PartialRefToken::FieldsRef(__value__),
        }
    }
}
impl HasExtractorMut for Token {
    type ExtractorMut<'__a__> = __PartialRefToken<
        '__a__,
        IsMut,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
        IsPresent,
    >
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Value(__value__) => __PartialRefToken::Value(__value__),
            Self::Remainder(__value__) => __PartialRefToken::Remainder(__value__),
            Self::Extractor(__value__) => __PartialRefToken::Extractor(__value__),
            Self::ExtractorRef(__value__) => __PartialRefToken::ExtractorRef(__value__),
            Self::ExtractorMut(__value__) => __PartialRefToken::ExtractorMut(__value__),
            Self::Fields(__value__) => __PartialRefToken::Fields(__value__),
            Self::FieldsRef(__value__) => __PartialRefToken::FieldsRef(__value__),
        }
    }
}
impl FinalizeExtract
for __PartialToken<IsVoid, IsVoid, IsVoid, IsVoid, IsVoid, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefToken<
    '__a__,
    __R__,
    IsVoid,
    IsVoid,
    IsVoid,
    IsVoid,
    IsVoid,
    IsVoid,
    IsVoid,
> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Value")>
for __PartialToken<IsPresent, __F1__, __F2__, __F3__, __F4__, __F5__, __F6__> {
    type Value = u64;
    type Remainder = __PartialToken<
        IsVoid,
        __F1__,
        __F2__,
        __F3__,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Value")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Value")>>::Value,
        <Self as ExtractField<Symbol!("Value")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => ::core::result::Result::Ok(__value__),
            __PartialToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialToken::Remainder(__value__))
            }
            __PartialToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialToken::Extractor(__value__))
            }
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorRef(__value__))
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorMut(__value__))
            }
            __PartialToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialToken::Fields(__value__))
            }
            __PartialToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Remainder")>
for __PartialToken<__F0__, IsPresent, __F2__, __F3__, __F4__, __F5__, __F6__> {
    type Value = u64;
    type Remainder = __PartialToken<
        __F0__,
        IsVoid,
        __F2__,
        __F3__,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Remainder")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Remainder")>>::Value,
        <Self as ExtractField<Symbol!("Remainder")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialToken::Value(__value__))
            }
            __PartialToken::Remainder(__value__) => ::core::result::Result::Ok(__value__),
            __PartialToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialToken::Extractor(__value__))
            }
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorRef(__value__))
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorMut(__value__))
            }
            __PartialToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialToken::Fields(__value__))
            }
            __PartialToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Extractor")>
for __PartialToken<__F0__, __F1__, IsPresent, __F3__, __F4__, __F5__, __F6__> {
    type Value = String;
    type Remainder = __PartialToken<
        __F0__,
        __F1__,
        IsVoid,
        __F3__,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Extractor")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Extractor")>>::Value,
        <Self as ExtractField<Symbol!("Extractor")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialToken::Value(__value__))
            }
            __PartialToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialToken::Remainder(__value__))
            }
            __PartialToken::Extractor(__value__) => ::core::result::Result::Ok(__value__),
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorRef(__value__))
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorMut(__value__))
            }
            __PartialToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialToken::Fields(__value__))
            }
            __PartialToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("ExtractorRef")>
for __PartialToken<__F0__, __F1__, __F2__, IsPresent, __F4__, __F5__, __F6__> {
    type Value = String;
    type Remainder = __PartialToken<
        __F0__,
        __F1__,
        __F2__,
        IsVoid,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("ExtractorRef")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("ExtractorRef")>>::Value,
        <Self as ExtractField<Symbol!("ExtractorRef")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialToken::Value(__value__))
            }
            __PartialToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialToken::Remainder(__value__))
            }
            __PartialToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialToken::Extractor(__value__))
            }
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorMut(__value__))
            }
            __PartialToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialToken::Fields(__value__))
            }
            __PartialToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("ExtractorMut")>
for __PartialToken<__F0__, __F1__, __F2__, __F3__, IsPresent, __F5__, __F6__> {
    type Value = String;
    type Remainder = __PartialToken<
        __F0__,
        __F1__,
        __F2__,
        __F3__,
        IsVoid,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("ExtractorMut")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("ExtractorMut")>>::Value,
        <Self as ExtractField<Symbol!("ExtractorMut")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialToken::Value(__value__))
            }
            __PartialToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialToken::Remainder(__value__))
            }
            __PartialToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialToken::Extractor(__value__))
            }
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorRef(__value__))
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialToken::Fields(__value__))
            }
            __PartialToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Fields")>
for __PartialToken<__F0__, __F1__, __F2__, __F3__, __F4__, IsPresent, __F6__> {
    type Value = bool;
    type Remainder = __PartialToken<
        __F0__,
        __F1__,
        __F2__,
        __F3__,
        __F4__,
        IsVoid,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Fields")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Fields")>>::Value,
        <Self as ExtractField<Symbol!("Fields")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialToken::Value(__value__))
            }
            __PartialToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialToken::Remainder(__value__))
            }
            __PartialToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialToken::Extractor(__value__))
            }
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorRef(__value__))
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorMut(__value__))
            }
            __PartialToken::Fields(__value__) => ::core::result::Result::Ok(__value__),
            __PartialToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
> ExtractField<Symbol!("FieldsRef")>
for __PartialToken<__F0__, __F1__, __F2__, __F3__, __F4__, __F5__, IsPresent> {
    type Value = char;
    type Remainder = __PartialToken<
        __F0__,
        __F1__,
        __F2__,
        __F3__,
        __F4__,
        __F5__,
        IsVoid,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("FieldsRef")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("FieldsRef")>>::Value,
        <Self as ExtractField<Symbol!("FieldsRef")>>::Remainder,
    > {
        match self {
            __PartialToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialToken::Value(__value__))
            }
            __PartialToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialToken::Remainder(__value__))
            }
            __PartialToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialToken::Extractor(__value__))
            }
            __PartialToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorRef(__value__))
            }
            __PartialToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialToken::ExtractorMut(__value__))
            }
            __PartialToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialToken::Fields(__value__))
            }
            __PartialToken::FieldsRef(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Value")>
for __PartialRefToken<
    '__a__,
    __R__,
    IsPresent,
    __F1__,
    __F2__,
    __F3__,
    __F4__,
    __F5__,
    __F6__,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        IsVoid,
        __F1__,
        __F2__,
        __F3__,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Value")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Value")>>::Value,
        <Self as ExtractField<Symbol!("Value")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Remainder(__value__))
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Extractor(__value__))
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorRef(__value__))
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorMut(__value__))
            }
            __PartialRefToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Fields(__value__))
            }
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Remainder")>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    IsPresent,
    __F2__,
    __F3__,
    __F4__,
    __F5__,
    __F6__,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        __F0__,
        IsVoid,
        __F2__,
        __F3__,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Remainder")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Remainder")>>::Value,
        <Self as ExtractField<Symbol!("Remainder")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Value(__value__))
            }
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Extractor(__value__))
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorRef(__value__))
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorMut(__value__))
            }
            __PartialRefToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Fields(__value__))
            }
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Extractor")>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    IsPresent,
    __F3__,
    __F4__,
    __F5__,
    __F6__,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, String>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        __F0__,
        __F1__,
        IsVoid,
        __F3__,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Extractor")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Extractor")>>::Value,
        <Self as ExtractField<Symbol!("Extractor")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Value(__value__))
            }
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Remainder(__value__))
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorRef(__value__))
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorMut(__value__))
            }
            __PartialRefToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Fields(__value__))
            }
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("ExtractorRef")>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    IsPresent,
    __F4__,
    __F5__,
    __F6__,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, String>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        __F0__,
        __F1__,
        __F2__,
        IsVoid,
        __F4__,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("ExtractorRef")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("ExtractorRef")>>::Value,
        <Self as ExtractField<Symbol!("ExtractorRef")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Value(__value__))
            }
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Remainder(__value__))
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Extractor(__value__))
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorMut(__value__))
            }
            __PartialRefToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Fields(__value__))
            }
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F5__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("ExtractorMut")>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    __F3__,
    IsPresent,
    __F5__,
    __F6__,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, String>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        __F0__,
        __F1__,
        __F2__,
        __F3__,
        IsVoid,
        __F5__,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("ExtractorMut")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("ExtractorMut")>>::Value,
        <Self as ExtractField<Symbol!("ExtractorMut")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Value(__value__))
            }
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Remainder(__value__))
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Extractor(__value__))
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorRef(__value__))
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Fields(__value__))
            }
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F6__: MapType,
> ExtractField<Symbol!("Fields")>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    __F3__,
    __F4__,
    IsPresent,
    __F6__,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, bool>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        __F0__,
        __F1__,
        __F2__,
        __F3__,
        __F4__,
        IsVoid,
        __F6__,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Fields")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Fields")>>::Value,
        <Self as ExtractField<Symbol!("Fields")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Value(__value__))
            }
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Remainder(__value__))
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Extractor(__value__))
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorRef(__value__))
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorMut(__value__))
            }
            __PartialRefToken::Fields(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::FieldsRef(__value__))
            }
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
> ExtractField<Symbol!("FieldsRef")>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    __F3__,
    __F4__,
    __F5__,
    IsPresent,
> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, char>;
    type Remainder = __PartialRefToken<
        '__a__,
        __R__,
        __F0__,
        __F1__,
        __F2__,
        __F3__,
        __F4__,
        __F5__,
        IsVoid,
    >;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("FieldsRef")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("FieldsRef")>>::Value,
        <Self as ExtractField<Symbol!("FieldsRef")>>::Remainder,
    > {
        match self {
            __PartialRefToken::Value(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Value(__value__))
            }
            __PartialRefToken::Remainder(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Remainder(__value__))
            }
            __PartialRefToken::Extractor(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Extractor(__value__))
            }
            __PartialRefToken::ExtractorRef(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorRef(__value__))
            }
            __PartialRefToken::ExtractorMut(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::ExtractorMut(__value__))
            }
            __PartialRefToken::Fields(__value__) => {
                ::core::result::Result::Err(__PartialRefToken::Fields(__value__))
            }
            __PartialRefToken::FieldsRef(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialToken<__F0__, __F1__, __F2__, __F3__, __F4__, __F5__, __F6__> {
    type Delegate = Token;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialToken<__F0__, __F1__, __F2__, __F3__, __F4__, __F5__, __F6__>
where
    Token: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    __F3__,
    __F4__,
    __F5__,
    __F6__,
> {
    type Delegate = Token;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __F4__: MapType,
    __F5__: MapType,
    __F6__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefToken<
    '__a__,
    __R__,
    __F0__,
    __F1__,
    __F2__,
    __F3__,
    __F4__,
    __F5__,
    __F6__,
>
where
    Token: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {}
