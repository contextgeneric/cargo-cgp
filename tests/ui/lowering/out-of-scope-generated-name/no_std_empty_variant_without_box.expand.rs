#![feature(prelude_import)]
//! `#[derive(CgpVariant)]` on an enum with a variant that has no fields, in a
//! `no_std` crate without `Box` in scope. The mutable extractor builds an empty
//! variant's `&mut Nil` payload with `Box::leak(Box::new(Nil))`, writing `Box`
//! bare so it resolves where the derive is used, because `cgp` links no `alloc`
//! and so cannot name `Box` itself. `extern crate std;` keeps the binary
//! linkable while `#![no_std]` drops the `std` prelude, so `Box` is not in
//! scope and the expansion fails to resolve it, at the empty variant `Closed`.
//! rustc names the missing `Box` and suggests the import, which is the fix: see
//! `ok/no_std_empty_variant.rs`.
//!
//! CGP error class: out-of-scope generated name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/out-of-scope-generated-name.md).
#![no_std]
extern crate core;
#[prelude_import]
use core::prelude::rust_2024::*;
extern crate std;
use cgp::prelude::*;
pub enum Status {
    Active(u64),
    Closed,
}
impl HasFields for Status {
    type Fields = Enum! { Active(u64), Closed };
}
impl HasFieldsRef for Status {
    type FieldsRef<'__a> = Enum! { Active(&'__a u64), Closed }
    where
        Self: '__a;
}
impl FromFields for Status {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Active(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let Nil = __field__.value;
                        Self::Closed
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Status {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Active(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Closed => {
                Either::Right(
                    Either::Left(Field {
                        value: Nil,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
        }
    }
}
impl ToFieldsRef for Status {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Active(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Closed => {
                Either::Right(
                    Either::Left(Field {
                        value: Nil,
                        phantom: ::core::marker::PhantomData,
                    }),
                )
            }
        }
    }
}
impl FromVariant<Symbol!("Active")> for Status {
    type Value = u64;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Active")>,
        __value__: <Self as FromVariant<Symbol!("Active")>>::Value,
    ) -> Self {
        Self::Active(__value__)
    }
}
impl FromVariant<Symbol!("Closed")> for Status {
    type Value = Nil;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Closed")>,
        _: <Self as FromVariant<Symbol!("Closed")>>::Value,
    ) -> Self {
        Self::Closed {}
    }
}
///The partial extractor for [`Status`].
pub enum __PartialStatus<__F0__: MapType, __F1__: MapType> {
    Active(<__F0__ as MapType>::Map<u64>),
    Closed(<__F1__ as MapType>::Map<Nil>),
}
///The borrowed partial extractor for [`Status`].
pub enum __PartialRefStatus<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> {
    Active(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
    Closed(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialStatus<__F0__, __F1__> {
    type Target = Status;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefStatus<'__a__, __R__, __F0__, __F1__> {
    type Target = Status;
}
impl HasExtractor for Status {
    type Extractor = __PartialStatus<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Active(__value__) => __PartialStatus::Active(__value__),
            Self::Closed { .. } => __PartialStatus::Closed(Nil),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialStatus::Active(__value__) => Self::Active(__value__),
            __PartialStatus::Closed(_) => Self::Closed {},
        }
    }
}
impl HasExtractorRef for Status {
    type ExtractorRef<'__a__> = __PartialRefStatus<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Active(__value__) => __PartialRefStatus::Active(__value__),
            Self::Closed { .. } => __PartialRefStatus::Closed(&Nil),
        }
    }
}
impl HasExtractorMut for Status {
    type ExtractorMut<'__a__> = __PartialRefStatus<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Active(__value__) => __PartialRefStatus::Active(__value__),
            Self::Closed { .. } => __PartialRefStatus::Closed(Box::leak(Box::new(Nil))),
        }
    }
}
impl FinalizeExtract for __PartialStatus<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefStatus<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Active")>
for __PartialStatus<IsPresent, __F1__> {
    type Value = u64;
    type Remainder = __PartialStatus<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Active")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Active")>>::Value,
        <Self as ExtractField<Symbol!("Active")>>::Remainder,
    > {
        match self {
            __PartialStatus::Active(__value__) => ::core::result::Result::Ok(__value__),
            __PartialStatus::Closed(__value__) => {
                ::core::result::Result::Err(__PartialStatus::Closed(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Closed")>
for __PartialStatus<__F0__, IsPresent> {
    type Value = Nil;
    type Remainder = __PartialStatus<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Closed")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Closed")>>::Value,
        <Self as ExtractField<Symbol!("Closed")>>::Remainder,
    > {
        match self {
            __PartialStatus::Active(__value__) => {
                ::core::result::Result::Err(__PartialStatus::Active(__value__))
            }
            __PartialStatus::Closed(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Active")>
for __PartialRefStatus<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
    type Remainder = __PartialRefStatus<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Active")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Active")>>::Value,
        <Self as ExtractField<Symbol!("Active")>>::Remainder,
    > {
        match self {
            __PartialRefStatus::Active(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefStatus::Closed(__value__) => {
                ::core::result::Result::Err(__PartialRefStatus::Closed(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Closed")>
for __PartialRefStatus<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
    type Remainder = __PartialRefStatus<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Closed")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Closed")>>::Value,
        <Self as ExtractField<Symbol!("Closed")>>::Remainder,
    > {
        match self {
            __PartialRefStatus::Active(__value__) => {
                ::core::result::Result::Err(__PartialRefStatus::Active(__value__))
            }
            __PartialRefStatus::Closed(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialStatus<__F0__, __F1__> {
    type Delegate = Status;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialStatus<__F0__, __F1__>
where
    Status: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefStatus<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Status;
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
for __PartialRefStatus<'__a__, __R__, __F0__, __F1__>
where
    Status: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {
    let _ = Status::Closed;
}
