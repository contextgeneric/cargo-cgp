#![feature(prelude_import)]
//! A self-containing enum under argument dispatch, whose boxed payload's provider is generic over
//! the context.
//!
//! `EvalNegate` serves `Box<Expr>` for any context that can evaluate `Expr`, through `#[uses]`, so
//! `UseDispatch`'s bound for `Expr` asks for itself again and rustc overflows (`E0275`). The tool
//! names the loop, ``[CGP-E020] the wiring for the consumer trait `CanEvaluate<Expr>` on context `App` never resolves``,
//! and its help names `EvalNegate`. A provider written for the concrete context `App` dispatches
//! without the overflow.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDispatch;
use cgp::prelude::*;
pub trait CanEvaluate<T> {
    fn evaluate(&self, value: &T) -> i64;
}
impl<__Context__, T> CanEvaluate<T> for __Context__
where
    __Context__: Evaluator<__Context__, T>,
{
    fn evaluate(&self, value: &T) -> i64 {
        <__Context__ as Evaluator<__Context__, T>>::evaluate(self, value)
    }
}
///Provider trait for [`CanEvaluate`]. A provider imports this trait's component key, [`EvaluatorComponent`], beside it.
pub trait Evaluator<
    __Context__,
    T,
>: IsProviderFor<EvaluatorComponent, __Context__, (T)> {
    fn evaluate(__context__: &__Context__, value: &T) -> i64;
}
impl<__Provider__, __Context__, T> Evaluator<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<EvaluatorComponent>
        + IsProviderFor<EvaluatorComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        EvaluatorComponent,
    >>::Delegate: Evaluator<__Context__, T>,
{
    fn evaluate(__context__: &__Context__, value: &T) -> i64 {
        <<__Provider__ as DelegateComponent<
            EvaluatorComponent,
        >>::Delegate as Evaluator<__Context__, T>>::evaluate(__context__, value)
    }
}
///Component marker for [`CanEvaluate`].
pub struct EvaluatorComponent;
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__Evaluator__evaluate<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
> {
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> i64;
}
impl<
    '__a__,
    __Context__,
    __Inner__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__Evaluator__evaluate<'__a__, __Context__, __Inner__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Inner__: Evaluator<__Context__, __Value__>,
    __Rest__: __CgpDispatchWalk__Evaluator__evaluate<
        '__a__,
        __Context__,
        __Inner__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> i64 {
        match ExtractField::extract_field(
            __arg_1__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Inner__ as Evaluator<
                    __Context__,
                    __Value__,
                >>::evaluate(__arg_0__, __value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__Evaluator__evaluate<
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
> __CgpDispatchWalk__Evaluator__evaluate<'__a__, __Context__, __Inner__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(_: &__Context__, __arg_1__: __Extractor__) -> i64 {
        FinalizeExtract::finalize_extract(__arg_1__)
    }
}
impl<__Context__, T> Evaluator<__Context__, T> for UseContext
where
    __Context__: CanEvaluate<T>,
{
    fn evaluate(__context__: &__Context__, value: &T) -> i64 {
        <__Context__ as CanEvaluate<T>>::evaluate(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<EvaluatorComponent, __Context__, (T)> for UseContext
where
    __Context__: CanEvaluate<T>,
{}
impl<__Context__, T, __Components__, __Path__> Evaluator<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Evaluator<__Context__, T>,
{
    fn evaluate(__context__: &__Context__, value: &T) -> i64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Evaluator<__Context__, T>>::evaluate(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<EvaluatorComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<EvaluatorComponent, __Context__, (T)>
        + Evaluator<__Context__, T>,
{}
impl<__Context__, T, __Inner__> Evaluator<__Context__, T> for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Evaluator__evaluate<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn evaluate(__arg_0__: &__Context__, __arg_1__: &T) -> i64 {
        <<T as HasFields>::Fields as __CgpDispatchWalk__Evaluator__evaluate<
            '_,
            __Context__,
            __Inner__,
            _,
        >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
    }
}
impl<__Context__, T, __Inner__> IsProviderFor<EvaluatorComponent, __Context__, (T)>
for UseDispatch<__Inner__>
where
    T: HasFields + HasExtractorRef,
    for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Evaluator__evaluate<
        '__a__,
        __Context__,
        __Inner__,
        <T as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{}
pub enum Expr {
    Literal(Literal),
    Negate(Box<Expr>),
}
impl HasFields for Expr {
    type Fields = Enum! { Literal(Literal), Negate(Box<Expr>) };
}
impl HasFieldsRef for Expr {
    type FieldsRef<'__a> = Enum! { Literal(&'__a Literal), Negate(&'__a Box<Expr>) }
    where
        Self: '__a;
}
impl FromFields for Expr {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Literal(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Negate(__field_0__)
                    }
                    Either::Right(__rest__) => match __rest__ {}
                }
            }
        }
    }
}
impl ToFields for Expr {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {
            Self::Literal(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Negate(__field_0__) => {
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
impl ToFieldsRef for Expr {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match self {
            Self::Literal(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Negate(__field_0__) => {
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
impl FromVariant<Symbol!("Literal")> for Expr {
    type Value = Literal;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Literal")>,
        __value__: <Self as FromVariant<Symbol!("Literal")>>::Value,
    ) -> Self {
        Self::Literal(__value__)
    }
}
impl FromVariant<Symbol!("Negate")> for Expr {
    type Value = Box<Expr>;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Negate")>,
        __value__: <Self as FromVariant<Symbol!("Negate")>>::Value,
    ) -> Self {
        Self::Negate(__value__)
    }
}
///The partial extractor for [`Expr`].
pub enum __PartialExpr<__F0__: MapType, __F1__: MapType> {
    Literal(<__F0__ as MapType>::Map<Literal>),
    Negate(<__F1__ as MapType>::Map<Box<Expr>>),
}
///The borrowed partial extractor for [`Expr`].
pub enum __PartialRefExpr<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Literal(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Literal>>),
    Negate(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Box<Expr>>>),
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialExpr<__F0__, __F1__> {
    type Target = Expr;
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
for __PartialRefExpr<'__a__, __R__, __F0__, __F1__> {
    type Target = Expr;
}
impl HasExtractor for Expr {
    type Extractor = __PartialExpr<IsPresent, IsPresent>;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {
            Self::Literal(__value__) => __PartialExpr::Literal(__value__),
            Self::Negate(__value__) => __PartialExpr::Negate(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialExpr::Literal(__value__) => Self::Literal(__value__),
            __PartialExpr::Negate(__value__) => Self::Negate(__value__),
        }
    }
}
impl HasExtractorRef for Expr {
    type ExtractorRef<'__a__> = __PartialRefExpr<'__a__, IsRef, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match self {
            Self::Literal(__value__) => __PartialRefExpr::Literal(__value__),
            Self::Negate(__value__) => __PartialRefExpr::Negate(__value__),
        }
    }
}
impl HasExtractorMut for Expr {
    type ExtractorMut<'__a__> = __PartialRefExpr<'__a__, IsMut, IsPresent, IsPresent>
    where
        Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match self {
            Self::Literal(__value__) => __PartialRefExpr::Literal(__value__),
            Self::Negate(__value__) => __PartialRefExpr::Negate(__value__),
        }
    }
}
impl FinalizeExtract for __PartialExpr<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<'__a__, __R__: MapTypeRef> FinalizeExtract
for __PartialRefExpr<'__a__, __R__, IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__F1__: MapType> ExtractField<Symbol!("Literal")>
for __PartialExpr<IsPresent, __F1__> {
    type Value = Literal;
    type Remainder = __PartialExpr<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Literal")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Literal")>>::Value,
        <Self as ExtractField<Symbol!("Literal")>>::Remainder,
    > {
        match self {
            __PartialExpr::Literal(__value__) => ::core::result::Result::Ok(__value__),
            __PartialExpr::Negate(__value__) => {
                ::core::result::Result::Err(__PartialExpr::Negate(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Negate")>
for __PartialExpr<__F0__, IsPresent> {
    type Value = Box<Expr>;
    type Remainder = __PartialExpr<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Negate")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Negate")>>::Value,
        <Self as ExtractField<Symbol!("Negate")>>::Remainder,
    > {
        match self {
            __PartialExpr::Literal(__value__) => {
                ::core::result::Result::Err(__PartialExpr::Literal(__value__))
            }
            __PartialExpr::Negate(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Literal")>
for __PartialRefExpr<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Literal>;
    type Remainder = __PartialRefExpr<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Literal")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Literal")>>::Value,
        <Self as ExtractField<Symbol!("Literal")>>::Remainder,
    > {
        match self {
            __PartialRefExpr::Literal(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefExpr::Negate(__value__) => {
                ::core::result::Result::Err(__PartialRefExpr::Negate(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Negate")>
for __PartialRefExpr<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Box<Expr>>;
    type Remainder = __PartialRefExpr<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Negate")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Negate")>>::Value,
        <Self as ExtractField<Symbol!("Negate")>>::Remainder,
    > {
        match self {
            __PartialRefExpr::Literal(__value__) => {
                ::core::result::Result::Err(__PartialRefExpr::Literal(__value__))
            }
            __PartialRefExpr::Negate(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialExpr<__F0__, __F1__> {
    type Delegate = Expr;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialExpr<__F0__, __F1__>
where
    Expr: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<
    '__a__,
    __R__: MapTypeRef,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialRefExpr<'__a__, __R__, __F0__, __F1__> {
    type Delegate = Expr;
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
for __PartialRefExpr<'__a__, __R__, __F0__, __F1__>
where
    Expr: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Literal(pub i64);
impl<__Context__> Evaluator<__Context__, Literal> for EvalLiteral {
    fn evaluate(__context__: &__Context__, value: &Literal) -> i64 {
        value.0
    }
}
impl<__Context__> IsProviderFor<EvaluatorComponent, __Context__, (Literal)>
for EvalLiteral {}
///Provider `EvalLiteral` for [`Evaluator`].
pub struct EvalLiteral;
impl<__Context__> Evaluator<__Context__, Box<Expr>> for EvalNegate
where
    __Context__: CanEvaluate<Expr>,
{
    fn evaluate(__context__: &__Context__, value: &Box<Expr>) -> i64 {
        -__context__.evaluate(&**value)
    }
}
impl<__Context__> IsProviderFor<EvaluatorComponent, __Context__, (Box<Expr>)>
for EvalNegate
where
    __Context__: CanEvaluate<Expr>,
{}
///Provider `EvalNegate` for [`Evaluator`].
pub struct EvalNegate;
pub struct App;
impl DelegateComponent<EvaluatorComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@EvaluatorComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<EvaluatorComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@EvaluatorComponent),
    >: IsProviderFor<EvaluatorComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EvaluatorComponent, PathCons<Literal, __Wildcard__>>>
for App {
    type Delegate = EvalLiteral;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EvaluatorComponent, PathCons<Literal, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EvalLiteral: IsProviderFor<
        PathCons<EvaluatorComponent, PathCons<Literal, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EvaluatorComponent, PathCons<Box<Expr>, __Wildcard__>>>
for App {
    type Delegate = EvalNegate;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EvaluatorComponent, PathCons<Box<Expr>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EvalNegate: IsProviderFor<
        PathCons<EvaluatorComponent, PathCons<Box<Expr>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EvaluatorComponent, PathCons<Expr, __Wildcard__>>> for App {
    type Delegate = UseDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EvaluatorComponent, PathCons<Expr, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDispatch: IsProviderFor<
        PathCons<EvaluatorComponent, PathCons<Expr, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<EvaluatorComponent, Expr> for App {}
fn main() {}
