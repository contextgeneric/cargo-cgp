#![feature(prelude_import)]
//! An enum with a lifetime parameter dispatched through `&self` for any lifetime.
//!
//! `UseDispatch`'s impl for a borrowed receiver bounds its walk `for<'__a__>` over the enum's
//! `ExtractorRef<'__a__>`, which requires the enum to outlive every `'__a__`. So `Borrowed<'a>`
//! dispatches through `&self` only as `Borrowed<'static>`, and the check for every `'a` fails with
//! two bare `E0477`s, for `Borrowed<'a>` and `Word<'a>`, that name no bound.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::prelude::*;
pub trait HasLength {
    fn length(&self) -> usize;
}
impl<__Context__> HasLength for __Context__
where
    __Context__: LengthGetter<__Context__>,
{
    fn length(&self) -> usize {
        <__Context__ as LengthGetter<__Context__>>::length(self)
    }
}
///Provider trait for [`HasLength`]. A provider imports this trait's component key, [`LengthGetterComponent`], beside it.
pub trait LengthGetter<
    __Context__,
>: IsProviderFor<LengthGetterComponent, __Context__, ()> {
    fn length(__context__: &__Context__) -> usize;
}
impl<__Provider__, __Context__> LengthGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LengthGetterComponent>
        + IsProviderFor<LengthGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LengthGetterComponent,
    >>::Delegate: LengthGetter<__Context__>,
{
    fn length(__context__: &__Context__) -> usize {
        <<__Provider__ as DelegateComponent<
            LengthGetterComponent,
        >>::Delegate as LengthGetter<__Context__>>::length(__context__)
    }
}
///Component marker for [`HasLength`].
pub struct LengthGetterComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__LengthGetter__length<'__a__, __Inner__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> usize;
}
impl<
    '__a__,
    __Inner__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__LengthGetter__length<'__a__, __Inner__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: LengthGetter<__Value__>,
    __Rest__: __CgpDispatchWalk__LengthGetter__length<
        '__a__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> usize {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as LengthGetter<__Value__>>::length(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__LengthGetter__length<
                    '__a__,
                    __Inner__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<
    '__a__,
    __Inner__,
    __Extractor__,
> __CgpDispatchWalk__LengthGetter__length<'__a__, __Inner__, __Extractor__> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> usize {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Context__> LengthGetter<__Context__> for UseContext
where
    __Context__: HasLength,
{
    fn length(__context__: &__Context__) -> usize {
        <__Context__ as HasLength>::length(__context__)
    }
}
impl<__Context__> IsProviderFor<LengthGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasLength,
{}
impl<__Context__, __Components__, __Path__> LengthGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: LengthGetter<__Context__>,
{
    fn length(__context__: &__Context__) -> usize {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as LengthGetter<__Context__>>::length(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LengthGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LengthGetterComponent, __Context__, ()>
        + LengthGetter<__Context__>,
{}
impl<__Context__, __Inner__> LengthGetter<__Context__> for UseDispatch<__Inner__>
where
    __Context__: HasFields + HasExtractorRef,
    for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__LengthGetter__length<
        '__a__,
        __Inner__,
        <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn length(__arg_0__: &__Context__) -> usize {
        <<__Context__ as HasFields>::Fields as __CgpDispatchWalk__LengthGetter__length<
            '_,
            __Inner__,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(__arg_0__))
    }
}
impl<__Context__, __Inner__> IsProviderFor<LengthGetterComponent, __Context__, ()>
for UseDispatch<__Inner__>
where
    __Context__: HasFields + HasExtractorRef,
    for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__LengthGetter__length<
        '__a__,
        __Inner__,
        <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{}
pub enum Borrowed<'a> {
    Word(Word<'a>),
    Count(Count),
}
impl<'a> HasFields for Borrowed<'a> {
    type Fields = Enum! { Word(Word<'a>), Count(Count) };
}
impl<'a> HasFieldsRef for Borrowed<'a> {
    type FieldsRef<'__a> = Enum! { Word(&'__a Word<'a>), Count(&'__a Count) }
    where
        Self: '__a;
}
impl<'a> FromFields for Borrowed<'a> {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Word(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Count(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl<'a> ToFields for Borrowed<'a> {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Word(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Count(__field_0__) => {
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
impl<'a> ToFieldsRef for Borrowed<'a> {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Word(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Count(__field_0__) => {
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
impl<'a> FromVariant<Symbol!("Word")> for Borrowed<'a> {
    type Value = Word<'a>;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Word")>,
        __value__: <Self as FromVariant<Symbol!("Word")>>::Value,
    ) -> Self {
        Self::Word(__value__)
    }
}
impl<'a> FromVariant<Symbol!("Count")> for Borrowed<'a> {
    type Value = Count;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Count")>,
        __value__: <Self as FromVariant<Symbol!("Count")>>::Value,
    ) -> Self {
        Self::Count(__value__)
    }
}
///The partial extractor for [`Borrowed`].
pub enum __PartialBorrowed<'a, __F0__: MapType, __F1__: MapType> {
    Word(<__F0__ as MapType>::Map<Word<'a>>),
    Count(<__F1__ as MapType>::Map<Count>),
}
///The borrowed partial extractor for [`Borrowed`].
pub enum __PartialRefBorrowed<
    '__a__,
    'a: '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> {
    Word(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Word<'a>>>),
    Count(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Count>>),
}
impl<'a, __F0__: MapType, __F1__: MapType> PartialData
for __PartialBorrowed<'a, __F0__, __F1__> {
    type Target = Borrowed<'a>;
}
impl<'__a__, 'a, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefBorrowed<'__a__, 'a, __R__, __F0__, __F1__> {
    type Target = Borrowed<'a>;
}
impl<'a> HasExtractor for Borrowed<'a> {
    type Extractor = __PartialBorrowed<'a, IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Word(__value__) => __PartialBorrowed::Word(__value__),
            Self::Count(__value__) => __PartialBorrowed::Count(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialBorrowed::Word(__value__) => Self::Word(__value__),
            __PartialBorrowed::Count(__value__) => Self::Count(__value__),
        }
    }
}
impl<'a> HasExtractorRef for Borrowed<'a> {
    type ExtractorRef<'__a__> = __PartialRefBorrowed<
        '__a__,
        'a,
        IsRef,
        IsPresent,
        IsPresent,
    >
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Word(__value__) => __PartialRefBorrowed::Word(__value__),
            Self::Count(__value__) => __PartialRefBorrowed::Count(__value__),
        }
    }
}
impl<'a> HasExtractorMut for Borrowed<'a> {
    type ExtractorMut<'__a__> = __PartialRefBorrowed<
        '__a__,
        'a,
        IsMut,
        IsPresent,
        IsPresent,
    >
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Word(__value__) => __PartialRefBorrowed::Word(__value__),
            Self::Count(__value__) => __PartialRefBorrowed::Count(__value__),
        }
    }
}
impl<'a> FinalizeExtract for __PartialBorrowed<'a, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, 'a, __R__: MapTypeRef> FinalizeExtract
for __PartialRefBorrowed<'__a__, 'a, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'a, __F1__: MapType> ExtractField<Symbol!("Word")>
for __PartialBorrowed<'a, IsPresent, __F1__> {
    type Value = Word<'a>;
    type Remainder = __PartialBorrowed<'a, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Word")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Word")>>::Value,
        <Self as ExtractField<Symbol!("Word")>>::Remainder,
    > {
        match self {
            __PartialBorrowed::Word(__value__) => ::core::result::Result::Ok(__value__),
            __PartialBorrowed::Count(__value__) => {
                ::core::result::Result::Err(__PartialBorrowed::Count(__value__))
            }
        }
    }
}
impl<'a, __F0__: MapType> ExtractField<Symbol!("Count")>
for __PartialBorrowed<'a, __F0__, IsPresent> {
    type Value = Count;
    type Remainder = __PartialBorrowed<'a, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Count")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Count")>>::Value,
        <Self as ExtractField<Symbol!("Count")>>::Remainder,
    > {
        match self {
            __PartialBorrowed::Word(__value__) => {
                ::core::result::Result::Err(__PartialBorrowed::Word(__value__))
            }
            __PartialBorrowed::Count(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, 'a, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Word")>
for __PartialRefBorrowed<'__a__, 'a, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Word<'a>>;
    type Remainder = __PartialRefBorrowed<'__a__, 'a, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Word")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Word")>>::Value,
        <Self as ExtractField<Symbol!("Word")>>::Remainder,
    > {
        match self {
            __PartialRefBorrowed::Word(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            __PartialRefBorrowed::Count(__value__) => {
                ::core::result::Result::Err(__PartialRefBorrowed::Count(__value__))
            }
        }
    }
}
impl<'__a__, 'a, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Count")>
for __PartialRefBorrowed<'__a__, 'a, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Count>;
    type Remainder = __PartialRefBorrowed<'__a__, 'a, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Count")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Count")>>::Value,
        <Self as ExtractField<Symbol!("Count")>>::Remainder,
    > {
        match self {
            __PartialRefBorrowed::Word(__value__) => {
                ::core::result::Result::Err(__PartialRefBorrowed::Word(__value__))
            }
            __PartialRefBorrowed::Count(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
        }
    }
}
impl<
    'a,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialBorrowed<'a, __F0__, __F1__> {
    type Delegate = Borrowed<'a>;
}
impl<
    'a,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialBorrowed<'a, __F0__, __F1__>
where
    Borrowed<'a>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    'a: '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefBorrowed<'__a__, 'a, __R__, __F0__, __F1__> {
    type Delegate = Borrowed<'a>;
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
for __PartialRefBorrowed<'__a__, 'a, __R__, __F0__, __F1__>
where
    Borrowed<'a>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Word<'a>(pub &'a str);
pub struct Count(pub usize);
impl HasLength for Word<'_> {
    fn length(&self) -> usize {
        self.0.len()
    }
}
impl HasLength for Count {
    fn length(&self) -> usize {
        self.0
    }
}
impl<'a> DelegateComponent<LengthGetterComponent> for Borrowed<'a> {
    type Delegate = UseDispatch;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LengthGetterComponent, __Context__, __Params__> for Borrowed<'a>
where
    UseDispatch: IsProviderFor<LengthGetterComponent, __Context__, __Params__>,
{}
trait __CheckBorrowed<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<'a> __CheckBorrowed<LengthGetterComponent, ()> for Borrowed<'a> {}
fn main() {}
