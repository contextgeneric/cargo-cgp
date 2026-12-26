#![feature(prelude_import)]
//! An enum dispatched through `UseDispatch` with two mistakes in its variants.
//!
//! `EncodeBar` gives another `Output` than `EncodeFoo`, the provider of the first variant's
//! payload, and no provider is wired for `Baz`. The tool reports the unwired `Baz` alone. The
//! mistake on `EncodeBar` shows once `Baz` is wired.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::prelude::*;
pub trait CanEncode<T> {
    type Output;
    fn encode(&self, value: &T) -> Self::Output;
}
impl<__Context__, T> CanEncode<T> for __Context__
where
    __Context__: Encoder<__Context__, T>,
{
    type Output = <__Context__ as Encoder<__Context__, T>>::Output;
    fn encode(&self, value: &T) -> Self::Output {
        __Context__::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<__Context__, T>: IsProviderFor<EncoderComponent, __Context__, (T)> {
    type Output;
    fn encode(__context__: &__Context__, value: &T) -> Self::Output;
}
impl<__Provider__, __Context__, T> Encoder<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, T>,
{
    type Output = <<__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate as Encoder<__Context__, T>>::Output;
    fn encode(__context__: &__Context__, value: &T) -> Self::Output {
        <__Provider__ as DelegateComponent<
            EncoderComponent,
        >>::Delegate::encode(__context__, value)
    }
}
///Component marker for [`CanEncode`].
pub struct EncoderComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchType__Encoder__Output<__Context__, __Inner__> {
    type Output;
}
impl<
    __Context__,
    __Inner__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchType__Encoder__Output<__Context__, __Inner__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Inner__: Encoder<__Context__, __Value__>,
{
    type Output = <__Inner__ as Encoder<__Context__, __Value__>>::Output;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__Encoder__encode<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Output__,
> {
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> __Output__;
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Output__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__Encoder__encode<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Output__,
> for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: Encoder<__Context__, __Value__, Output = __Output__>,
    __Rest__: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
        __Output__,
    >,
{
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> __Output__ {
        match ExtractField::extract_field(
            __arg_1__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as Encoder<
                    __Context__,
                    __Value__,
                >>::encode(__arg_0__, __value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__Encoder__encode<
                    '__a__,
                    __Context__,
                    __Inner__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                    __Output__,
                >>::dispatch(__arg_0__, __remainder__)
            }
        }
    }
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Output__,
> __CgpDispatchWalk__Encoder__encode<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Output__,
> for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(_: &__Context__, __arg_1__: __Extractor__) -> __Output__ {
        FinalizeExtract::finalize_extract(__arg_1__)
    }
}
impl<__Context__, T> Encoder<__Context__, T> for UseContext
where
    __Context__: CanEncode<T>,
{
    type Output = <__Context__ as CanEncode<T>>::Output;
    fn encode(__context__: &__Context__, value: &T) -> Self::Output {
        __Context__::encode(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<EncoderComponent, __Context__, (T)> for UseContext
where
    __Context__: CanEncode<T>,
{}
impl<__Context__, T, __Components__, __Path__> Encoder<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Encoder<__Context__, T>,
{
    type Output = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate as Encoder<__Context__, T>>::Output;
    fn encode(__context__: &__Context__, value: &T) -> Self::Output {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate::encode(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<EncoderComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<EncoderComponent, __Context__, (T)>
        + Encoder<__Context__, T>,
{}
impl<__Context__, T, __Inner__, __Output__> Encoder<__Context__, T>
for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    <T as HasFields>::Fields: __CgpDispatchType__Encoder__Output<
        __Context__,
        __Inner__,
        Output = __Output__,
    >,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
        __Output__,
    >,
{
    type Output = __Output__;
    fn encode(__arg_0__: &__Context__, __arg_1__: &T) -> Self::Output {
        <<T as HasFields>::Fields as __CgpDispatchWalk__Encoder__encode<
            '_,
            __Context__,
            __Inner__,
            _,
            __Output__,
        >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
    }
}
impl<
    __Context__,
    T,
    __Inner__,
    __Output__,
> IsProviderFor<EncoderComponent, __Context__, (T)> for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    <T as HasFields>::Fields: __CgpDispatchType__Encoder__Output<
        __Context__,
        __Inner__,
        Output = __Output__,
    >,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
        __Output__,
    >,
{}
pub struct Foo;
pub struct Bar;
pub struct Baz;
pub enum FooBarBaz {
    Foo(Foo),
    Bar(Bar),
    Baz(Baz),
}
impl HasFields for FooBarBaz {
    type Fields = Enum! { Foo(Foo), Bar(Bar), Baz(Baz) };
}
impl HasFieldsRef for FooBarBaz {
    type FieldsRef<'__a> = Enum! { Foo(&'__a Foo), Bar(&'__a Bar), Baz(&'__a Baz) }
    where
        Self: '__a;
}
impl FromFields for FooBarBaz {
    fn from_fields(rest: <Self as HasFields>::Fields) -> Self {
        match rest {
            Either::Left(field) => {
                let field = field.value;
                Self::Foo(field)
            }
            Either::Right(rest) => {
                match rest {
                    Either::Left(field) => {
                        let field = field.value;
                        Self::Bar(field)
                    }
                    Either::Right(rest) => {
                        match rest {
                            Either::Left(field) => {
                                let field = field.value;
                                Self::Baz(field)
                            }
                            Either::Right(rest) => match rest {}
                        }
                    }
                }
            }
        }
    }
}
impl ToFields for FooBarBaz {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Foo(field) => Either::Left(::core::convert::Into::into(field)),
            Self::Bar(field) => {
                Either::Right(Either::Left(::core::convert::Into::into(field)))
            }
            Self::Baz(field) => {
                Either::Right(
                    Either::Right(Either::Left(::core::convert::Into::into(field))),
                )
            }
        }
    }
}
impl ToFieldsRef for FooBarBaz {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Foo(field) => Either::Left(::core::convert::Into::into(field)),
            Self::Bar(field) => {
                Either::Right(Either::Left(::core::convert::Into::into(field)))
            }
            Self::Baz(field) => {
                Either::Right(
                    Either::Right(Either::Left(::core::convert::Into::into(field))),
                )
            }
        }
    }
}
impl FromVariant<Symbol!("Foo")> for FooBarBaz {
    type Value = Foo;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Foo")>,
        value: <Self as FromVariant<Symbol!("Foo")>>::Value,
    ) -> Self {
        Self::Foo(value)
    }
}
impl FromVariant<Symbol!("Bar")> for FooBarBaz {
    type Value = Bar;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Bar")>,
        value: <Self as FromVariant<Symbol!("Bar")>>::Value,
    ) -> Self {
        Self::Bar(value)
    }
}
impl FromVariant<Symbol!("Baz")> for FooBarBaz {
    type Value = Baz;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Baz")>,
        value: <Self as FromVariant<Symbol!("Baz")>>::Value,
    ) -> Self {
        Self::Baz(value)
    }
}
///The partial extractor for [`FooBarBaz`].
pub enum __PartialFooBarBaz<__F0__: MapType, __F1__: MapType, __F2__: MapType> {
    Foo(<__F0__ as MapType>::Map<Foo>),
    Bar(<__F1__ as MapType>::Map<Bar>),
    Baz(<__F2__ as MapType>::Map<Baz>),
}
///The borrowed partial extractor for [`FooBarBaz`].
pub enum __PartialRefFooBarBaz<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
> {
    Foo(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Foo>>),
    Bar(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Bar>>),
    Baz(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Baz>>),
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> PartialData
for __PartialFooBarBaz<__F0__, __F1__, __F2__> {
    type Target = FooBarBaz;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
> PartialData for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__> {
    type Target = FooBarBaz;
}
impl HasExtractor for FooBarBaz {
    type Extractor = __PartialFooBarBaz<IsPresent, IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Foo(value) => __PartialFooBarBaz::Foo(value),
            Self::Bar(value) => __PartialFooBarBaz::Bar(value),
            Self::Baz(value) => __PartialFooBarBaz::Baz(value),
        }
    }
    fn from_extractor(extractor: <Self as HasExtractor>::Extractor) -> Self {
        match extractor {
            __PartialFooBarBaz::Foo(value) => Self::Foo(value),
            __PartialFooBarBaz::Bar(value) => Self::Bar(value),
            __PartialFooBarBaz::Baz(value) => Self::Baz(value),
        }
    }
}
impl HasExtractorRef for FooBarBaz {
    type ExtractorRef<'__a__> = __PartialRefFooBarBaz<
        '__a__,
        IsRef,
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
            Self::Foo(value) => __PartialRefFooBarBaz::Foo(value),
            Self::Bar(value) => __PartialRefFooBarBaz::Bar(value),
            Self::Baz(value) => __PartialRefFooBarBaz::Baz(value),
        }
    }
}
impl HasExtractorMut for FooBarBaz {
    type ExtractorMut<'__a__> = __PartialRefFooBarBaz<
        '__a__,
        IsMut,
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
            Self::Foo(value) => __PartialRefFooBarBaz::Foo(value),
            Self::Bar(value) => __PartialRefFooBarBaz::Bar(value),
            Self::Baz(value) => __PartialRefFooBarBaz::Baz(value),
        }
    }
}
impl FinalizeExtract for __PartialFooBarBaz<IsVoid, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefFooBarBaz<'__a__, __R__, IsVoid, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType, __F2__: MapType> ExtractField<Symbol!("Foo")>
for __PartialFooBarBaz<IsPresent, __F1__, __F2__> {
    type Value = Foo;
    type Remainder = __PartialFooBarBaz<IsVoid, __F1__, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Foo")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Foo")>>::Value,
        <Self as ExtractField<Symbol!("Foo")>>::Remainder,
    > {
        match self {
            __PartialFooBarBaz::Foo(value) => Ok(value),
            __PartialFooBarBaz::Bar(value) => Err(__PartialFooBarBaz::Bar(value)),
            __PartialFooBarBaz::Baz(value) => Err(__PartialFooBarBaz::Baz(value)),
        }
    }
}
impl<__F0__: MapType, __F2__: MapType> ExtractField<Symbol!("Bar")>
for __PartialFooBarBaz<__F0__, IsPresent, __F2__> {
    type Value = Bar;
    type Remainder = __PartialFooBarBaz<__F0__, IsVoid, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Bar")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Bar")>>::Value,
        <Self as ExtractField<Symbol!("Bar")>>::Remainder,
    > {
        match self {
            __PartialFooBarBaz::Foo(value) => Err(__PartialFooBarBaz::Foo(value)),
            __PartialFooBarBaz::Bar(value) => Ok(value),
            __PartialFooBarBaz::Baz(value) => Err(__PartialFooBarBaz::Baz(value)),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> ExtractField<Symbol!("Baz")>
for __PartialFooBarBaz<__F0__, __F1__, IsPresent> {
    type Value = Baz;
    type Remainder = __PartialFooBarBaz<__F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Baz")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Baz")>>::Value,
        <Self as ExtractField<Symbol!("Baz")>>::Remainder,
    > {
        match self {
            __PartialFooBarBaz::Foo(value) => Err(__PartialFooBarBaz::Foo(value)),
            __PartialFooBarBaz::Bar(value) => Err(__PartialFooBarBaz::Bar(value)),
            __PartialFooBarBaz::Baz(value) => Ok(value),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F1__: MapType,
    __F2__: MapType,
> ExtractField<Symbol!("Foo")>
for __PartialRefFooBarBaz<'__a__, __R__, IsPresent, __F1__, __F2__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Foo>;
    type Remainder = __PartialRefFooBarBaz<'__a__, __R__, IsVoid, __F1__, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Foo")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Foo")>>::Value,
        <Self as ExtractField<Symbol!("Foo")>>::Remainder,
    > {
        match self {
            __PartialRefFooBarBaz::Foo(value) => Ok(value),
            __PartialRefFooBarBaz::Bar(value) => Err(__PartialRefFooBarBaz::Bar(value)),
            __PartialRefFooBarBaz::Baz(value) => Err(__PartialRefFooBarBaz::Baz(value)),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F2__: MapType,
> ExtractField<Symbol!("Bar")>
for __PartialRefFooBarBaz<'__a__, __R__, __F0__, IsPresent, __F2__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Bar>;
    type Remainder = __PartialRefFooBarBaz<'__a__, __R__, __F0__, IsVoid, __F2__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Bar")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Bar")>>::Value,
        <Self as ExtractField<Symbol!("Bar")>>::Remainder,
    > {
        match self {
            __PartialRefFooBarBaz::Foo(value) => Err(__PartialRefFooBarBaz::Foo(value)),
            __PartialRefFooBarBaz::Bar(value) => Ok(value),
            __PartialRefFooBarBaz::Baz(value) => Err(__PartialRefFooBarBaz::Baz(value)),
        }
    }
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
> ExtractField<Symbol!("Baz")>
for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Baz>;
    type Remainder = __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Baz")>,
    ) -> Result<
        <Self as ExtractField<Symbol!("Baz")>>::Value,
        <Self as ExtractField<Symbol!("Baz")>>::Remainder,
    > {
        match self {
            __PartialRefFooBarBaz::Foo(value) => Err(__PartialRefFooBarBaz::Foo(value)),
            __PartialRefFooBarBaz::Bar(value) => Err(__PartialRefFooBarBaz::Bar(value)),
            __PartialRefFooBarBaz::Baz(value) => Ok(value),
        }
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialFooBarBaz<__F0__, __F1__, __F2__> {
    type Delegate = FooBarBaz;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialFooBarBaz<__F0__, __F1__, __F2__>
where
    FooBarBaz: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
> DelegateComponent<__Component__>
for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__> {
    type Delegate = FooBarBaz;
}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__>
where
    FooBarBaz: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<__Context__> Encoder<__Context__, Foo> for EncodeFoo {
    type Output = u8;
    fn encode(__context__: &__Context__, _value: &Foo) -> u8 {
        0
    }
}
impl<__Context__> IsProviderFor<EncoderComponent, __Context__, (Foo)> for EncodeFoo {}
///Provider `EncodeFoo` for [`Encoder`].
pub struct EncodeFoo;
impl<__Context__> Encoder<__Context__, Bar> for EncodeBar {
    type Output = u16;
    fn encode(__context__: &__Context__, _value: &Bar) -> u16 {
        1
    }
}
impl<__Context__> IsProviderFor<EncoderComponent, __Context__, (Bar)> for EncodeBar {}
///Provider `EncodeBar` for [`Encoder`].
pub struct EncodeBar;
pub struct App;
impl DelegateComponent<EncoderComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@EncoderComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<EncoderComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@EncoderComponent),
    >: IsProviderFor<EncoderComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Foo, __Wildcard__>>> for App {
    type Delegate = EncodeFoo;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Foo, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeFoo: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Foo, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Bar, __Wildcard__>>> for App {
    type Delegate = EncodeBar;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Bar, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeBar: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Bar, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<FooBarBaz, __Wildcard__>>>
for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<FooBarBaz, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<EncoderComponent, PathCons<FooBarBaz, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<EncoderComponent, FooBarBaz> for App {}
fn main() {}
