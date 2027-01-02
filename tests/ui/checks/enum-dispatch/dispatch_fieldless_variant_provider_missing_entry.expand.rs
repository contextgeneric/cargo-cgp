#![feature(prelude_import)]
//! A fieldless variant whose `Nil` provider needs an entry the context lacks.
//!
//! `Msg::Empty` dispatches its `Nil` payload to `EncodeEmpty`, which the context wires. That
//! provider uses `CanTag<u8>`, and `App` opens `TaggerComponent` without an entry for `u8`.
//! `check_components!` on `EncoderComponent: Msg` fails through the step for `Empty` and
//! `EncodeEmpty`, at the missing `@TaggerComponent.u8`. The hops below the step write the payload
//! as `Nil`. The help names only the missing entry, since its path does not end in `Nil`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::core::field::types::Nil;
use cgp::prelude::*;
pub trait CanEncode<T> {
    fn encode(&self, value: &T) -> String;
}
impl<__Context__, T> CanEncode<T> for __Context__
where
    __Context__: Encoder<__Context__, T>,
{
    fn encode(&self, value: &T) -> String {
        <__Context__ as Encoder<__Context__, T>>::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<__Context__, T>: IsProviderFor<EncoderComponent, __Context__, (T)> {
    fn encode(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> Encoder<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
        <<__Provider__ as DelegateComponent<
            EncoderComponent,
        >>::Delegate as Encoder<__Context__, T>>::encode(__context__, value)
    }
}
///Component marker for [`CanEncode`].
pub struct EncoderComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__Encoder__encode<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
> {
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> String;
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__Encoder__encode<'__a__, __Context__, __Inner__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: Encoder<__Context__, __Value__>,
    __Rest__: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> String {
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
> __CgpDispatchWalk__Encoder__encode<'__a__, __Context__, __Inner__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(_: &__Context__, __arg_1__: __Extractor__) -> String {
        FinalizeExtract::finalize_extract(__arg_1__)
    }
}
impl<__Context__, T> Encoder<__Context__, T> for UseContext
where
    __Context__: CanEncode<T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
        <__Context__ as CanEncode<T>>::encode(__context__, value)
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
    fn encode(__context__: &__Context__, value: &T) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Encoder<__Context__, T>>::encode(__context__, value)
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
impl<__Context__, T, __Inner__> Encoder<__Context__, T> for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn encode(__arg_0__: &__Context__, __arg_1__: &T) -> String {
        <<T as HasFields>::Fields as __CgpDispatchWalk__Encoder__encode<
            '_,
            __Context__,
            __Inner__,
            _,
        >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
    }
}
impl<__Context__, T, __Inner__> IsProviderFor<EncoderComponent, __Context__, (T)>
for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{}
pub trait CanTag<T> {
    fn tag(&self) -> T;
}
impl<__Context__, T> CanTag<T> for __Context__
where
    __Context__: Tagger<__Context__, T>,
{
    fn tag(&self) -> T {
        <__Context__ as Tagger<__Context__, T>>::tag(self)
    }
}
///Provider trait for [`CanTag`]. A provider imports this trait's component key, [`TaggerComponent`], beside it.
pub trait Tagger<__Context__, T>: IsProviderFor<TaggerComponent, __Context__, (T)> {
    fn tag(__context__: &__Context__) -> T;
}
impl<__Provider__, __Context__, T> Tagger<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<TaggerComponent>
        + IsProviderFor<TaggerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        TaggerComponent,
    >>::Delegate: Tagger<__Context__, T>,
{
    fn tag(__context__: &__Context__) -> T {
        <<__Provider__ as DelegateComponent<
            TaggerComponent,
        >>::Delegate as Tagger<__Context__, T>>::tag(__context__)
    }
}
///Component marker for [`CanTag`].
pub struct TaggerComponent;
impl<__Context__, T> Tagger<__Context__, T> for UseContext
where
    __Context__: CanTag<T>,
{
    fn tag(__context__: &__Context__) -> T {
        <__Context__ as CanTag<T>>::tag(__context__)
    }
}
impl<__Context__, T> IsProviderFor<TaggerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanTag<T>,
{}
impl<__Context__, T, __Components__, __Path__> Tagger<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Tagger<__Context__, T>,
{
    fn tag(__context__: &__Context__) -> T {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Tagger<__Context__, T>>::tag(__context__)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<TaggerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<TaggerComponent, __Context__, (T)>
        + Tagger<__Context__, T>,
{}
pub enum Msg {
    Text(Text),
    Empty,
}
impl HasFields for Msg {
    type Fields = Enum! { Text(Text), Empty };
}
impl HasFieldsRef for Msg {
    type FieldsRef<'__a> = Enum! { Text(&'__a Text), Empty }
    where
        Self: '__a;
}
impl FromFields for Msg {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Text(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let Nil = __field__.value;
                        Self::Empty
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Msg {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Text(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Empty => {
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
impl ToFieldsRef for Msg {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Text(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Empty => {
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
impl FromVariant<Symbol!("Text")> for Msg {
    type Value = Text;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Text")>,
        __value__: <Self as FromVariant<Symbol!("Text")>>::Value,
    ) -> Self {
        Self::Text(__value__)
    }
}
impl FromVariant<Symbol!("Empty")> for Msg {
    type Value = Nil;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Empty")>,
        _: <Self as FromVariant<Symbol!("Empty")>>::Value,
    ) -> Self {
        Self::Empty {}
    }
}
///The partial extractor for [`Msg`].
pub enum __PartialMsg<__F0__: MapType, __F1__: MapType> {
    Text(<__F0__ as MapType>::Map<Text>),
    Empty(<__F1__ as MapType>::Map<Nil>),
}
///The borrowed partial extractor for [`Msg`].
pub enum __PartialRefMsg<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Text(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Text>>),
    Empty(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialMsg<__F0__, __F1__> {
    type Target = Msg;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefMsg<'__a__, __R__, __F0__, __F1__> {
    type Target = Msg;
}
impl HasExtractor for Msg {
    type Extractor = __PartialMsg<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Text(__value__) => __PartialMsg::Text(__value__),
            Self::Empty { .. } => __PartialMsg::Empty(Nil),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialMsg::Text(__value__) => Self::Text(__value__),
            __PartialMsg::Empty(_) => Self::Empty {},
        }
    }
}
impl HasExtractorRef for Msg {
    type ExtractorRef<'__a__> = __PartialRefMsg<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Text(__value__) => __PartialRefMsg::Text(__value__),
            Self::Empty { .. } => __PartialRefMsg::Empty(&Nil),
        }
    }
}
impl HasExtractorMut for Msg {
    type ExtractorMut<'__a__> = __PartialRefMsg<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Text(__value__) => __PartialRefMsg::Text(__value__),
            Self::Empty { .. } => __PartialRefMsg::Empty(Box::leak(Box::new(Nil))),
        }
    }
}
impl FinalizeExtract for __PartialMsg<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefMsg<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Text")> for __PartialMsg<IsPresent, __F1__> {
    type Value = Text;
    type Remainder = __PartialMsg<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Text")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Text")>>::Value,
        <Self as ExtractField<Symbol!("Text")>>::Remainder,
    > {
        match self {
            __PartialMsg::Text(__value__) => ::core::result::Result::Ok(__value__),
            __PartialMsg::Empty(__value__) => {
                ::core::result::Result::Err(__PartialMsg::Empty(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Empty")>
for __PartialMsg<__F0__, IsPresent> {
    type Value = Nil;
    type Remainder = __PartialMsg<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Empty")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Empty")>>::Value,
        <Self as ExtractField<Symbol!("Empty")>>::Remainder,
    > {
        match self {
            __PartialMsg::Text(__value__) => {
                ::core::result::Result::Err(__PartialMsg::Text(__value__))
            }
            __PartialMsg::Empty(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Text")>
for __PartialRefMsg<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Text>;
    type Remainder = __PartialRefMsg<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Text")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Text")>>::Value,
        <Self as ExtractField<Symbol!("Text")>>::Remainder,
    > {
        match self {
            __PartialRefMsg::Text(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefMsg::Empty(__value__) => {
                ::core::result::Result::Err(__PartialRefMsg::Empty(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Empty")>
for __PartialRefMsg<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
    type Remainder = __PartialRefMsg<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Empty")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Empty")>>::Value,
        <Self as ExtractField<Symbol!("Empty")>>::Remainder,
    > {
        match self {
            __PartialRefMsg::Text(__value__) => {
                ::core::result::Result::Err(__PartialRefMsg::Text(__value__))
            }
            __PartialRefMsg::Empty(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialMsg<__F0__, __F1__> {
    type Delegate = Msg;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialMsg<__F0__, __F1__>
where
    Msg: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefMsg<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Msg;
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
for __PartialRefMsg<'__a__, __R__, __F0__, __F1__>
where
    Msg: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Text(pub String);
impl<__Context__> Encoder<__Context__, Text> for EncodeText {
    fn encode(__context__: &__Context__, value: &Text) -> String {
        value.0.clone()
    }
}
impl<__Context__> IsProviderFor<EncoderComponent, __Context__, (Text)> for EncodeText {}
///Provider `EncodeText` for [`Encoder`].
pub struct EncodeText;
impl<__Context__> Encoder<__Context__, Nil> for EncodeEmpty
where
    __Context__: CanTag<u8>,
{
    fn encode(__context__: &__Context__, _value: &Nil) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("empty {0}", __context__.tag()))
        })
    }
}
impl<__Context__> IsProviderFor<EncoderComponent, __Context__, (Nil)> for EncodeEmpty
where
    __Context__: CanTag<u8>,
{}
///Provider `EncodeEmpty` for [`Encoder`].
pub struct EncodeEmpty;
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
impl DelegateComponent<TaggerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@TaggerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<TaggerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@TaggerComponent),
    >: IsProviderFor<TaggerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Text, __Wildcard__>>> for App {
    type Delegate = EncodeText;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Text, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeText: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Text, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Nil, __Wildcard__>>> for App {
    type Delegate = EncodeEmpty;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Nil, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeEmpty: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Nil, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<Msg, __Wildcard__>>> for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Msg, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<EncoderComponent, PathCons<Msg, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<EncoderComponent, Msg> for App {}
fn main() {}
