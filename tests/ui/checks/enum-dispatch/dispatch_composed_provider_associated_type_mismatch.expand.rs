#![feature(prelude_import)]
//! A payload that is wired to two composed providers, which together give another type.
//!
//! The dispatch of `Money` takes `Output` from `Coin`, whose provider gives `u8`. The payload
//! `Note` is wired to `ComposeHandlers<MeasureNote, PrintLength>`. Its first stage gives a
//! `usize` to the second, as it should, and the second one gives the `String`. So the output
//! has to name the composition, and not the first stage alone.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::extra::handler::{ComposeHandlers, Computer, ComputerComponent};
use cgp::prelude::*;
pub struct Coin;
pub struct Note;
impl<__Context__, Code> Computer<__Context__, Code, Coin> for CountCoin {
    type Output = u8;
    fn compute(__context__: &__Context__, _code: PhantomData<Code>, _coin: Coin) -> u8 {
        1
    }
}
impl<__Context__, Code> IsProviderFor<ComputerComponent, __Context__, (Code, Coin)>
for CountCoin {}
///Provider `CountCoin` for [`Computer`].
pub struct CountCoin;
impl<__Context__, Code> Computer<__Context__, Code, Note> for MeasureNote {
    type Output = usize;
    fn compute(
        __context__: &__Context__,
        _code: PhantomData<Code>,
        _note: Note,
    ) -> usize {
        1
    }
}
impl<__Context__, Code> IsProviderFor<ComputerComponent, __Context__, (Code, Note)>
for MeasureNote {}
///Provider `MeasureNote` for [`Computer`].
pub struct MeasureNote;
impl<__Context__, Code> Computer<__Context__, Code, usize> for PrintLength {
    type Output = String;
    fn compute(
        __context__: &__Context__,
        _code: PhantomData<Code>,
        length: usize,
    ) -> String {
        length.to_string()
    }
}
impl<__Context__, Code> IsProviderFor<ComputerComponent, __Context__, (Code, usize)>
for PrintLength {}
///Provider `PrintLength` for [`Computer`].
pub struct PrintLength;
pub enum Money {
    Coin(Coin),
    Note(Note),
}
impl HasFields for Money {
    type Fields = Enum! { Coin(Coin), Note(Note) };
}
impl HasFieldsRef for Money {
    type FieldsRef<'__a> = Enum! { Coin(&'__a Coin), Note(&'__a Note) }
    where
        Self: '__a;
}
impl FromFields for Money {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Coin(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Note(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Money {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Coin(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Note(__field_0__) => {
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
impl ToFieldsRef for Money {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Coin(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Note(__field_0__) => {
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
impl FromVariant<Symbol!("Coin")> for Money {
    type Value = Coin;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Coin")>,
        __value__: <Self as FromVariant<Symbol!("Coin")>>::Value,
    ) -> Self {
        Self::Coin(__value__)
    }
}
impl FromVariant<Symbol!("Note")> for Money {
    type Value = Note;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Note")>,
        __value__: <Self as FromVariant<Symbol!("Note")>>::Value,
    ) -> Self {
        Self::Note(__value__)
    }
}
///The partial extractor for [`Money`].
pub enum __PartialMoney<__F0__: MapType, __F1__: MapType> {
    Coin(<__F0__ as MapType>::Map<Coin>),
    Note(<__F1__ as MapType>::Map<Note>),
}
///The borrowed partial extractor for [`Money`].
pub enum __PartialRefMoney<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Coin(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Coin>>),
    Note(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Note>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialMoney<__F0__, __F1__> {
    type Target = Money;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefMoney<'__a__, __R__, __F0__, __F1__> {
    type Target = Money;
}
impl HasExtractor for Money {
    type Extractor = __PartialMoney<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Coin(__value__) => __PartialMoney::Coin(__value__),
            Self::Note(__value__) => __PartialMoney::Note(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialMoney::Coin(__value__) => Self::Coin(__value__),
            __PartialMoney::Note(__value__) => Self::Note(__value__),
        }
    }
}
impl HasExtractorRef for Money {
    type ExtractorRef<'__a__> = __PartialRefMoney<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Coin(__value__) => __PartialRefMoney::Coin(__value__),
            Self::Note(__value__) => __PartialRefMoney::Note(__value__),
        }
    }
}
impl HasExtractorMut for Money {
    type ExtractorMut<'__a__> = __PartialRefMoney<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Coin(__value__) => __PartialRefMoney::Coin(__value__),
            Self::Note(__value__) => __PartialRefMoney::Note(__value__),
        }
    }
}
impl FinalizeExtract for __PartialMoney<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefMoney<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Coin")>
for __PartialMoney<IsPresent, __F1__> {
    type Value = Coin;
    type Remainder = __PartialMoney<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Coin")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Coin")>>::Value,
        <Self as ExtractField<Symbol!("Coin")>>::Remainder,
    > {
        match self {
            __PartialMoney::Coin(__value__) => ::core::result::Result::Ok(__value__),
            __PartialMoney::Note(__value__) => {
                ::core::result::Result::Err(__PartialMoney::Note(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Note")>
for __PartialMoney<__F0__, IsPresent> {
    type Value = Note;
    type Remainder = __PartialMoney<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Note")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Note")>>::Value,
        <Self as ExtractField<Symbol!("Note")>>::Remainder,
    > {
        match self {
            __PartialMoney::Coin(__value__) => {
                ::core::result::Result::Err(__PartialMoney::Coin(__value__))
            }
            __PartialMoney::Note(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Coin")>
for __PartialRefMoney<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Coin>;
    type Remainder = __PartialRefMoney<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Coin")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Coin")>>::Value,
        <Self as ExtractField<Symbol!("Coin")>>::Remainder,
    > {
        match self {
            __PartialRefMoney::Coin(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefMoney::Note(__value__) => {
                ::core::result::Result::Err(__PartialRefMoney::Note(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Note")>
for __PartialRefMoney<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Note>;
    type Remainder = __PartialRefMoney<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Note")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Note")>>::Value,
        <Self as ExtractField<Symbol!("Note")>>::Remainder,
    > {
        match self {
            __PartialRefMoney::Coin(__value__) => {
                ::core::result::Result::Err(__PartialRefMoney::Coin(__value__))
            }
            __PartialRefMoney::Note(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialMoney<__F0__, __F1__> {
    type Delegate = Money;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialMoney<__F0__, __F1__>
where
    Money: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefMoney<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Money;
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
for __PartialRefMoney<'__a__, __R__, __F0__, __F1__>
where
    Money: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct App;
impl DelegateComponent<ComputerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ComputerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ComputerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ComputerComponent),
    >: IsProviderFor<ComputerComponent, __Context__, __Params__>,
{}
impl<
    Code,
    __Wildcard__,
> DelegateComponent<
    PathCons<ComputerComponent, PathCons<Code, PathCons<Coin, __Wildcard__>>>,
> for App {
    type Delegate = CountCoin;
}
impl<
    Code,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ComputerComponent, PathCons<Code, PathCons<Coin, __Wildcard__>>>,
    __Context__,
    __Params__,
> for App
where
    CountCoin: IsProviderFor<
        PathCons<ComputerComponent, PathCons<Code, PathCons<Coin, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    Code,
    __Wildcard__,
> DelegateComponent<
    PathCons<ComputerComponent, PathCons<Code, PathCons<Note, __Wildcard__>>>,
> for App {
    type Delegate = ComposeHandlers<MeasureNote, PrintLength>;
}
impl<
    Code,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ComputerComponent, PathCons<Code, PathCons<Note, __Wildcard__>>>,
    __Context__,
    __Params__,
> for App
where
    ComposeHandlers<
        MeasureNote,
        PrintLength,
    >: IsProviderFor<
        PathCons<ComputerComponent, PathCons<Code, PathCons<Note, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    Code,
    __Wildcard__,
> DelegateComponent<
    PathCons<ComputerComponent, PathCons<Code, PathCons<Money, __Wildcard__>>>,
> for App {
    type Delegate = UseDispatch;
}
impl<
    Code,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ComputerComponent, PathCons<Code, PathCons<Money, __Wildcard__>>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<ComputerComponent, PathCons<Code, PathCons<Money, __Wildcard__>>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ComputerComponent, ((), Money)> for App {}
fn main() {}
