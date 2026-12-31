#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` call on an enum that borrows its payload's data.
//!
//! `Tag<'a>` holds a borrowed `&str`. The macro's blanket impl bounds the receiver for every
//! lifetime, which implies `Tag<'static>`. `show` builds a `Tag` from its borrowed argument and
//! calls `label`, which fails with rustc's `E0521`, "borrowed data escapes outside of function".
//! The error's note names the macro's `'static` requirement. The tool keeps the error without
//! naming the fix: a receiver borrowed for a lifetime the trait declares.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasLabel {
    fn label(&self) -> String;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasLabel__label<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> String;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasLabel__label<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasLabel,
    __Rest__: __CgpDispatchWalk__HasLabel__label<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> String {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasLabel>::label(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasLabel__label<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasLabel__label<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> String {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__> HasLabel for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasLabel__label<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn label(&self) -> String {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasLabel__label<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
pub struct Name<'a>(pub &'a str);
pub struct Code(pub u32);
impl HasLabel for Name<'_> {
    fn label(&self) -> String {
        self.0.to_owned()
    }
}
impl HasLabel for Code {
    fn label(&self) -> String {
        self.0.to_string()
    }
}
pub enum Tag<'a> {
    Name(Name<'a>),
    Code(Code),
}
impl<'a> HasFields for Tag<'a> {
    type Fields = Enum! { Name(Name<'a>), Code(Code) };
}
impl<'a> HasFieldsRef for Tag<'a> {
    type FieldsRef<'__a> = Enum! { Name(&'__a Name<'a>), Code(&'__a Code) }
    where
        Self: '__a;
}
impl<'a> FromFields for Tag<'a> {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Name(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Code(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl<'a> ToFields for Tag<'a> {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Name(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Code(__field_0__) => {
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
impl<'a> ToFieldsRef for Tag<'a> {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Name(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Code(__field_0__) => {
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
impl<'a> FromVariant<Symbol!("Name")> for Tag<'a> {
    type Value = Name<'a>;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Name")>,
        __value__: <Self as FromVariant<Symbol!("Name")>>::Value,
    ) -> Self {
        Self::Name(__value__)
    }
}
impl<'a> FromVariant<Symbol!("Code")> for Tag<'a> {
    type Value = Code;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Code")>,
        __value__: <Self as FromVariant<Symbol!("Code")>>::Value,
    ) -> Self {
        Self::Code(__value__)
    }
}
///The partial extractor for [`Tag`].
pub enum __PartialTag<'a, __F0__: MapType, __F1__: MapType> {
    Name(<__F0__ as MapType>::Map<Name<'a>>),
    Code(<__F1__ as MapType>::Map<Code>),
}
///The borrowed partial extractor for [`Tag`].
pub enum __PartialRefTag<
    '__a__,
    'a: '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> {
    Name(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Name<'a>>>),
    Code(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Code>>),
}
impl<'a, __F0__: MapType, __F1__: MapType> PartialData
for __PartialTag<'a, __F0__, __F1__> {
    type Target = Tag<'a>;
}
impl<'__a__, 'a, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefTag<'__a__, 'a, __R__, __F0__, __F1__> {
    type Target = Tag<'a>;
}
impl<'a> HasExtractor for Tag<'a> {
    type Extractor = __PartialTag<'a, IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Name(__value__) => __PartialTag::Name(__value__),
            Self::Code(__value__) => __PartialTag::Code(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialTag::Name(__value__) => Self::Name(__value__),
            __PartialTag::Code(__value__) => Self::Code(__value__),
        }
    }
}
impl<'a> HasExtractorRef for Tag<'a> {
    type ExtractorRef<'__a__> = __PartialRefTag<'__a__, 'a, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Name(__value__) => __PartialRefTag::Name(__value__),
            Self::Code(__value__) => __PartialRefTag::Code(__value__),
        }
    }
}
impl<'a> HasExtractorMut for Tag<'a> {
    type ExtractorMut<'__a__> = __PartialRefTag<'__a__, 'a, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Name(__value__) => __PartialRefTag::Name(__value__),
            Self::Code(__value__) => __PartialRefTag::Code(__value__),
        }
    }
}
impl<'a> FinalizeExtract for __PartialTag<'a, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, 'a, __R__: MapTypeRef> FinalizeExtract
for __PartialRefTag<'__a__, 'a, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'a, __F1__: MapType> ExtractField<Symbol!("Name")>
for __PartialTag<'a, IsPresent, __F1__> {
    type Value = Name<'a>;
    type Remainder = __PartialTag<'a, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Name")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Name")>>::Value,
        <Self as ExtractField<Symbol!("Name")>>::Remainder,
    > {
        match self {
            __PartialTag::Name(__value__) => ::core::result::Result::Ok(__value__),
            __PartialTag::Code(__value__) => {
                ::core::result::Result::Err(__PartialTag::Code(__value__))
            }
        }
    }
}
impl<'a, __F0__: MapType> ExtractField<Symbol!("Code")>
for __PartialTag<'a, __F0__, IsPresent> {
    type Value = Code;
    type Remainder = __PartialTag<'a, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Code")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Code")>>::Value,
        <Self as ExtractField<Symbol!("Code")>>::Remainder,
    > {
        match self {
            __PartialTag::Name(__value__) => {
                ::core::result::Result::Err(__PartialTag::Name(__value__))
            }
            __PartialTag::Code(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, 'a, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Name")>
for __PartialRefTag<'__a__, 'a, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Name<'a>>;
    type Remainder = __PartialRefTag<'__a__, 'a, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Name")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Name")>>::Value,
        <Self as ExtractField<Symbol!("Name")>>::Remainder,
    > {
        match self {
            __PartialRefTag::Name(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefTag::Code(__value__) => {
                ::core::result::Result::Err(__PartialRefTag::Code(__value__))
            }
        }
    }
}
impl<'__a__, 'a, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Code")>
for __PartialRefTag<'__a__, 'a, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Code>;
    type Remainder = __PartialRefTag<'__a__, 'a, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Code")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Code")>>::Value,
        <Self as ExtractField<Symbol!("Code")>>::Remainder,
    > {
        match self {
            __PartialRefTag::Name(__value__) => {
                ::core::result::Result::Err(__PartialRefTag::Name(__value__))
            }
            __PartialRefTag::Code(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<
    'a,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialTag<'a, __F0__, __F1__> {
    type Delegate = Tag<'a>;
}
impl<
    'a,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialTag<'a, __F0__, __F1__>
where
    Tag<'a>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    'a: '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefTag<'__a__, 'a, __R__, __F0__, __F1__> {
    type Delegate = Tag<'a>;
}
impl<
    '__a__,
    'a: '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefTag<'__a__, 'a, __R__, __F0__, __F1__>
where
    Tag<'a>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn show(text: &str) -> String {
    Tag::Name(Name(text)).label()
}
fn main() {
    let owned = String::from("x");
    let _ = show(&owned);
}
