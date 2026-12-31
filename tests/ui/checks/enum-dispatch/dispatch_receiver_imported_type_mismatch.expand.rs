#![feature(prelude_import)]
//! An enum context wired to `UseDispatch` whose payload uses another error type than the enum.
//!
//! Under receiver dispatch, the method's imported `Error` belongs to the enum, so `UseDispatch`
//! requires each payload's `HasErrorType` to give the enum's own error type. `Mixed` uses `String`
//! and `Loud` uses `u8`. The tool's tree descends through the walk's step for `Loud` to
//! ``[CGP-E116] abstract type `Error` of `HasErrorType` on `Loud` is `u8`, but `String` is
//! required``. It gets no help about the first variant, since the enum, not the first variant,
//! gives the `Error` each payload must give.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;
pub trait CanValidate: HasErrorType {
    fn validate(&self) -> Result<(), <Self as HasErrorType>::Error>;
}
impl<__Context__> CanValidate for __Context__
where
    __Context__: HasErrorType,
    __Context__: Validator<__Context__>,
{
    fn validate(&self) -> Result<(), <Self as HasErrorType>::Error> {
        <__Context__ as Validator<__Context__>>::validate(self)
    }
}
///Provider trait for [`CanValidate`]. A provider imports this trait's component key, [`ValidatorComponent`], beside it.
pub trait Validator<__Context__>: IsProviderFor<ValidatorComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn validate(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> Validator<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<ValidatorComponent>
        + IsProviderFor<ValidatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ValidatorComponent,
    >>::Delegate: Validator<__Context__>,
{
    fn validate(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            ValidatorComponent,
        >>::Delegate as Validator<__Context__>>::validate(__context__)
    }
}
///Component marker for [`CanValidate`].
pub struct ValidatorComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__Validator__validate<
    '__a__,
    __Inner__,
    __Extractor__,
    __Error__,
> {
    fn dispatch(__arg_0__: __Extractor__) -> Result<(), __Error__>;
}
impl<
    '__a__,
    __Inner__,
    __Extractor__,
    __Error__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__Validator__validate<'__a__, __Inner__, __Extractor__, __Error__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: HasErrorType,
    __Value__: '__a__,
    __Value__: HasErrorType<Error = __Error__>,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: Validator<__Value__>,
    __Rest__: __CgpDispatchWalk__Validator__validate<
        '__a__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
        __Error__,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> Result<(), __Error__> {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as Validator<__Value__>>::validate(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__Validator__validate<
                    '__a__,
                    __Inner__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                    __Error__,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<
    '__a__,
    __Inner__,
    __Extractor__,
    __Error__,
> __CgpDispatchWalk__Validator__validate<'__a__, __Inner__, __Extractor__, __Error__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> Result<(), __Error__> {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Context__> Validator<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanValidate,
{
    fn validate(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanValidate>::validate(__context__)
    }
}
impl<__Context__> IsProviderFor<ValidatorComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanValidate,
{}
impl<__Context__, __Components__, __Path__> Validator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Validator<__Context__>,
{
    fn validate(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Validator<__Context__>>::validate(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ValidatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ValidatorComponent, __Context__, ()>
        + Validator<__Context__>,
{}
impl<__Context__, __Inner__> Validator<__Context__> for UseDispatch<__Inner__>
where
    __Context__: HasErrorType,
    __Context__: HasFields + HasExtractorRef,
    for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__Validator__validate<
        '__a__,
        __Inner__,
        <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
        <__Context__ as HasErrorType>::Error,
    >,
{
    fn validate(
        __arg_0__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Context__ as HasFields>::Fields as __CgpDispatchWalk__Validator__validate<
            '_,
            __Inner__,
            _,
            <__Context__ as HasErrorType>::Error,
        >>::dispatch(HasExtractorRef::extractor_ref(__arg_0__))
    }
}
impl<__Context__, __Inner__> IsProviderFor<ValidatorComponent, __Context__, ()>
for UseDispatch<__Inner__>
where
    __Context__: HasErrorType,
    __Context__: HasFields + HasExtractorRef,
    for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__Validator__validate<
        '__a__,
        __Inner__,
        <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
        <__Context__ as HasErrorType>::Error,
    >,
{}
pub struct Quiet;
pub struct Loud(pub u8);
impl CanValidate for Quiet {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}
impl CanValidate for Loud {
    fn validate(&self) -> Result<(), u8> {
        Err(self.0)
    }
}
impl DelegateComponent<ErrorTypeProviderComponent> for Quiet {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Quiet
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for Loud {
    type Delegate = UseType<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Loud
where
    UseType<u8>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
pub enum Mixed {
    Quiet(Quiet),
    Loud(Loud),
}
impl HasFields for Mixed {
    type Fields = Enum! { Quiet(Quiet), Loud(Loud) };
}
impl HasFieldsRef for Mixed {
    type FieldsRef<'__a> = Enum! { Quiet(&'__a Quiet), Loud(&'__a Loud) }
    where
        Self: '__a;
}
impl FromFields for Mixed {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Quiet(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Loud(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Mixed {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Quiet(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Loud(__field_0__) => {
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
impl ToFieldsRef for Mixed {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Quiet(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Loud(__field_0__) => {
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
impl FromVariant<Symbol!("Quiet")> for Mixed {
    type Value = Quiet;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Quiet")>,
        __value__: <Self as FromVariant<Symbol!("Quiet")>>::Value,
    ) -> Self {
        Self::Quiet(__value__)
    }
}
impl FromVariant<Symbol!("Loud")> for Mixed {
    type Value = Loud;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Loud")>,
        __value__: <Self as FromVariant<Symbol!("Loud")>>::Value,
    ) -> Self {
        Self::Loud(__value__)
    }
}
///The partial extractor for [`Mixed`].
pub enum __PartialMixed<__F0__: MapType, __F1__: MapType> {
    Quiet(<__F0__ as MapType>::Map<Quiet>),
    Loud(<__F1__ as MapType>::Map<Loud>),
}
///The borrowed partial extractor for [`Mixed`].
pub enum __PartialRefMixed<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Quiet(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Quiet>>),
    Loud(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Loud>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialMixed<__F0__, __F1__> {
    type Target = Mixed;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefMixed<'__a__, __R__, __F0__, __F1__> {
    type Target = Mixed;
}
impl HasExtractor for Mixed {
    type Extractor = __PartialMixed<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Quiet(__value__) => __PartialMixed::Quiet(__value__),
            Self::Loud(__value__) => __PartialMixed::Loud(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialMixed::Quiet(__value__) => Self::Quiet(__value__),
            __PartialMixed::Loud(__value__) => Self::Loud(__value__),
        }
    }
}
impl HasExtractorRef for Mixed {
    type ExtractorRef<'__a__> = __PartialRefMixed<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Quiet(__value__) => __PartialRefMixed::Quiet(__value__),
            Self::Loud(__value__) => __PartialRefMixed::Loud(__value__),
        }
    }
}
impl HasExtractorMut for Mixed {
    type ExtractorMut<'__a__> = __PartialRefMixed<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Quiet(__value__) => __PartialRefMixed::Quiet(__value__),
            Self::Loud(__value__) => __PartialRefMixed::Loud(__value__),
        }
    }
}
impl FinalizeExtract for __PartialMixed<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefMixed<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Quiet")>
for __PartialMixed<IsPresent, __F1__> {
    type Value = Quiet;
    type Remainder = __PartialMixed<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Quiet")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Quiet")>>::Value,
        <Self as ExtractField<Symbol!("Quiet")>>::Remainder,
    > {
        match self {
            __PartialMixed::Quiet(__value__) => ::core::result::Result::Ok(__value__),
            __PartialMixed::Loud(__value__) => {
                ::core::result::Result::Err(__PartialMixed::Loud(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Loud")>
for __PartialMixed<__F0__, IsPresent> {
    type Value = Loud;
    type Remainder = __PartialMixed<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Loud")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Loud")>>::Value,
        <Self as ExtractField<Symbol!("Loud")>>::Remainder,
    > {
        match self {
            __PartialMixed::Quiet(__value__) => {
                ::core::result::Result::Err(__PartialMixed::Quiet(__value__))
            }
            __PartialMixed::Loud(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Quiet")>
for __PartialRefMixed<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Quiet>;
    type Remainder = __PartialRefMixed<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Quiet")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Quiet")>>::Value,
        <Self as ExtractField<Symbol!("Quiet")>>::Remainder,
    > {
        match self {
            __PartialRefMixed::Quiet(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefMixed::Loud(__value__) => {
                ::core::result::Result::Err(__PartialRefMixed::Loud(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Loud")>
for __PartialRefMixed<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Loud>;
    type Remainder = __PartialRefMixed<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Loud")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Loud")>>::Value,
        <Self as ExtractField<Symbol!("Loud")>>::Remainder,
    > {
        match self {
            __PartialRefMixed::Quiet(__value__) => {
                ::core::result::Result::Err(__PartialRefMixed::Quiet(__value__))
            }
            __PartialRefMixed::Loud(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialMixed<__F0__, __F1__> {
    type Delegate = Mixed;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialMixed<__F0__, __F1__>
where
    Mixed: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefMixed<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Mixed;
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
for __PartialRefMixed<'__a__, __R__, __F0__, __F1__>
where
    Mixed: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for Mixed {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Mixed
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ValidatorComponent> for Mixed {
    type Delegate = UseDispatch;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ValidatorComponent, __Context__, __Params__> for Mixed
where
    UseDispatch: IsProviderFor<ValidatorComponent, __Context__, __Params__>,
{}
trait __CheckMixed<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMixed<ValidatorComponent, ()> for Mixed {}
fn main() {}
