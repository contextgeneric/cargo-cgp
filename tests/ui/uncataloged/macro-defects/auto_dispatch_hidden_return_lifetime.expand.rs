#![feature(prelude_import)]
//! A `#[cgp_auto_dispatch]` trait method returning a `Cow<str>` with its lifetime elided.
//!
//! The walk's method takes the receiver's extractor rather than `&self`, so the return type's
//! hidden lifetime has no borrowed input to come from, and rustc reports `E0106`. Its help suggests
//! the lifetime the macro generated, a reserved name the program cannot write. The tool writes that
//! lifetime as `'_` instead. Its help then gives `Cow<'_, str>`, which compiles. This header must
//! not spell the generated name, or the source would write it.
//!
//! CGP error class: none yet; a failure of what a macro lowers, outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::borrow::Cow;
use cgp::prelude::*;
pub enum Named {
    Labeled(Labeled),
    Anonymous(Anonymous),
}
impl HasFields for Named {
    type Fields = Enum! { Labeled(Labeled), Anonymous(Anonymous) };
}
impl HasFieldsRef for Named {
    type FieldsRef<'__a> = Enum! { Labeled(&'__a Labeled), Anonymous(&'__a Anonymous) }
    where
        Self: '__a;
}
impl FromFields for Named {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Labeled(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Anonymous(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Named {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Labeled(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Anonymous(__field_0__) => {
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
impl ToFieldsRef for Named {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Labeled(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Anonymous(__field_0__) => {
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
impl FromVariant<Symbol!("Labeled")> for Named {
    type Value = Labeled;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Labeled")>,
        __value__: <Self as FromVariant<Symbol!("Labeled")>>::Value,
    ) -> Self {
        Self::Labeled(__value__)
    }
}
impl FromVariant<Symbol!("Anonymous")> for Named {
    type Value = Anonymous;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Anonymous")>,
        __value__: <Self as FromVariant<Symbol!("Anonymous")>>::Value,
    ) -> Self {
        Self::Anonymous(__value__)
    }
}
///The partial extractor for [`Named`].
pub enum __PartialNamed<__F0__: MapType, __F1__: MapType> {
    Labeled(<__F0__ as MapType>::Map<Labeled>),
    Anonymous(<__F1__ as MapType>::Map<Anonymous>),
}
///The borrowed partial extractor for [`Named`].
pub enum __PartialRefNamed<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Labeled(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Labeled>>),
    Anonymous(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Anonymous>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialNamed<__F0__, __F1__> {
    type Target = Named;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefNamed<'__a__, __R__, __F0__, __F1__> {
    type Target = Named;
}
impl HasExtractor for Named {
    type Extractor = __PartialNamed<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Labeled(__value__) => __PartialNamed::Labeled(__value__),
            Self::Anonymous(__value__) => __PartialNamed::Anonymous(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialNamed::Labeled(__value__) => Self::Labeled(__value__),
            __PartialNamed::Anonymous(__value__) => Self::Anonymous(__value__),
        }
    }
}
impl HasExtractorRef for Named {
    type ExtractorRef<'__a__> = __PartialRefNamed<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Labeled(__value__) => __PartialRefNamed::Labeled(__value__),
            Self::Anonymous(__value__) => __PartialRefNamed::Anonymous(__value__),
        }
    }
}
impl HasExtractorMut for Named {
    type ExtractorMut<'__a__> = __PartialRefNamed<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Labeled(__value__) => __PartialRefNamed::Labeled(__value__),
            Self::Anonymous(__value__) => __PartialRefNamed::Anonymous(__value__),
        }
    }
}
impl FinalizeExtract for __PartialNamed<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefNamed<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Labeled")>
for __PartialNamed<IsPresent, __F1__> {
    type Value = Labeled;
    type Remainder = __PartialNamed<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Labeled")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Labeled")>>::Value,
        <Self as ExtractField<Symbol!("Labeled")>>::Remainder,
    > {
        match self {
            __PartialNamed::Labeled(__value__) => ::core::result::Result::Ok(__value__),
            __PartialNamed::Anonymous(__value__) => {
                ::core::result::Result::Err(__PartialNamed::Anonymous(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Anonymous")>
for __PartialNamed<__F0__, IsPresent> {
    type Value = Anonymous;
    type Remainder = __PartialNamed<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Anonymous")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Anonymous")>>::Value,
        <Self as ExtractField<Symbol!("Anonymous")>>::Remainder,
    > {
        match self {
            __PartialNamed::Labeled(__value__) => {
                ::core::result::Result::Err(__PartialNamed::Labeled(__value__))
            }
            __PartialNamed::Anonymous(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Labeled")>
for __PartialRefNamed<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Labeled>;
    type Remainder = __PartialRefNamed<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Labeled")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Labeled")>>::Value,
        <Self as ExtractField<Symbol!("Labeled")>>::Remainder,
    > {
        match self {
            __PartialRefNamed::Labeled(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefNamed::Anonymous(__value__) => {
                ::core::result::Result::Err(__PartialRefNamed::Anonymous(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Anonymous")>
for __PartialRefNamed<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Anonymous>;
    type Remainder = __PartialRefNamed<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Anonymous")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Anonymous")>>::Value,
        <Self as ExtractField<Symbol!("Anonymous")>>::Remainder,
    > {
        match self {
            __PartialRefNamed::Labeled(__value__) => {
                ::core::result::Result::Err(__PartialRefNamed::Labeled(__value__))
            }
            __PartialRefNamed::Anonymous(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialNamed<__F0__, __F1__> {
    type Delegate = Named;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialNamed<__F0__, __F1__>
where
    Named: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefNamed<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Named;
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
for __PartialRefNamed<'__a__, __R__, __F0__, __F1__>
where
    Named: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Labeled {
    pub name: String,
}
pub struct Anonymous;
pub trait HasName {
    fn name(&self) -> Cow<str>;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasName__name<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> Cow<str>;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasName__name<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasName,
    __Rest__: __CgpDispatchWalk__HasName__name<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> Cow<str> {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasName>::name(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasName__name<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasName__name<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> Cow<str> {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__> HasName for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasName__name<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn name(&self) -> Cow<str> {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasName__name<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
impl HasName for Labeled {
    fn name(&self) -> Cow<str> {
        Cow::Borrowed(&self.name)
    }
}
impl HasName for Anonymous {
    fn name(&self) -> Cow<str> {
        Cow::Owned("anonymous".to_owned())
    }
}
fn main() {
    let _ = Named::Anonymous(Anonymous).name();
}
