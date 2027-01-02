#![feature(prelude_import)]
//! A recursive enum under `#[cgp_auto_dispatch]`, whose variant holds `Box<Expr>`.
//!
//! The variant `Neg`'s payload is `Box<Expr>`, which does not implement `CanEval`. The tool leads
//! with ``[CGP-E003] the payload `Box<Expr>` of the variant `Neg` does not implement `CanEval` ``,
//! through the walk's step for `Neg`. `Box` is a fundamental type, so `Box<Expr>` counts as local.
//! An impl for it compiles, and the help therefore implements `CanEval` for `Box<Expr>`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Lit(pub i64);
impl CanEval for Lit {
    fn eval(&self) -> i64 {
        self.0
    }
}
pub trait CanEval {
    fn eval(&self) -> i64;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__CanEval__eval<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> i64;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__CanEval__eval<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: CanEval,
    __Rest__: __CgpDispatchWalk__CanEval__eval<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> i64 {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as CanEval>::eval(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__CanEval__eval<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__CanEval__eval<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> i64 {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__> CanEval for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanEval__eval<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn eval(&self) -> i64 {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanEval__eval<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
pub enum Expr {
    Lit(Lit),
    Neg(Box<Expr>),
}
impl HasFields for Expr {
    type Fields = Enum! { Lit(Lit), Neg(Box<Expr>) };
}
impl HasFieldsRef for Expr {
    type FieldsRef<'__a> = Enum! { Lit(&'__a Lit), Neg(&'__a Box<Expr>) }
    where
        Self: '__a;
}
impl FromFields for Expr {
    fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
        match __rest__ {
            Either::Left(__field__) => {
                let __field_0__ = __field__.value;
                Self::Lit(__field_0__)
            }
            Either::Right(__rest__) => {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Neg(__field_0__)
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
            Self::Lit(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Neg(__field_0__) => {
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
            Self::Lit(__field_0__) => {
                Either::Left(Field {
                    value: __field_0__,
                    phantom: ::core::marker::PhantomData,
                })
            }
            Self::Neg(__field_0__) => {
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
impl FromVariant<Symbol!("Lit")> for Expr {
    type Value = Lit;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Lit")>,
        __value__: <Self as FromVariant<Symbol!("Lit")>>::Value,
    ) -> Self {
        Self::Lit(__value__)
    }
}
impl FromVariant<Symbol!("Neg")> for Expr {
    type Value = Box<Expr>;
    fn from_variant(
        _tag: ::core::marker::PhantomData<Symbol!("Neg")>,
        __value__: <Self as FromVariant<Symbol!("Neg")>>::Value,
    ) -> Self {
        Self::Neg(__value__)
    }
}
///The partial extractor for [`Expr`].
pub enum __PartialExpr<__F0__: MapType, __F1__: MapType> {
    Lit(<__F0__ as MapType>::Map<Lit>),
    Neg(<__F1__ as MapType>::Map<Box<Expr>>),
}
///The borrowed partial extractor for [`Expr`].
pub enum __PartialRefExpr<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Lit(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Lit>>),
    Neg(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Box<Expr>>>),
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
            Self::Lit(__value__) => __PartialExpr::Lit(__value__),
            Self::Neg(__value__) => __PartialExpr::Neg(__value__),
        }
    }
    fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
        match __extractor__ {
            __PartialExpr::Lit(__value__) => Self::Lit(__value__),
            __PartialExpr::Neg(__value__) => Self::Neg(__value__),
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
            Self::Lit(__value__) => __PartialRefExpr::Lit(__value__),
            Self::Neg(__value__) => __PartialRefExpr::Neg(__value__),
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
            Self::Lit(__value__) => __PartialRefExpr::Lit(__value__),
            Self::Neg(__value__) => __PartialRefExpr::Neg(__value__),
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
impl<__F1__: MapType> ExtractField<Symbol!("Lit")> for __PartialExpr<IsPresent, __F1__> {
    type Value = Lit;
    type Remainder = __PartialExpr<IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Lit")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Lit")>>::Value,
        <Self as ExtractField<Symbol!("Lit")>>::Remainder,
    > {
        match self {
            __PartialExpr::Lit(__value__) => ::core::result::Result::Ok(__value__),
            __PartialExpr::Neg(__value__) => {
                ::core::result::Result::Err(__PartialExpr::Neg(__value__))
            }
        }
    }
}
impl<__F0__: MapType> ExtractField<Symbol!("Neg")> for __PartialExpr<__F0__, IsPresent> {
    type Value = Box<Expr>;
    type Remainder = __PartialExpr<__F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Neg")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Neg")>>::Value,
        <Self as ExtractField<Symbol!("Neg")>>::Remainder,
    > {
        match self {
            __PartialExpr::Lit(__value__) => {
                ::core::result::Result::Err(__PartialExpr::Lit(__value__))
            }
            __PartialExpr::Neg(__value__) => ::core::result::Result::Ok(__value__),
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F1__: MapType> ExtractField<Symbol!("Lit")>
for __PartialRefExpr<'__a__, __R__, IsPresent, __F1__> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Lit>;
    type Remainder = __PartialRefExpr<'__a__, __R__, IsVoid, __F1__>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Lit")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Lit")>>::Value,
        <Self as ExtractField<Symbol!("Lit")>>::Remainder,
    > {
        match self {
            __PartialRefExpr::Lit(__value__) => ::core::result::Result::Ok(__value__),
            __PartialRefExpr::Neg(__value__) => {
                ::core::result::Result::Err(__PartialRefExpr::Neg(__value__))
            }
        }
    }
}
impl<'__a__, __R__: MapTypeRef, __F0__: MapType> ExtractField<Symbol!("Neg")>
for __PartialRefExpr<'__a__, __R__, __F0__, IsPresent> {
    type Value = <__R__ as MapTypeRef>::Map<'__a__, Box<Expr>>;
    type Remainder = __PartialRefExpr<'__a__, __R__, __F0__, IsVoid>;
    fn extract_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("Neg")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Neg")>>::Value,
        <Self as ExtractField<Symbol!("Neg")>>::Remainder,
    > {
        match self {
            __PartialRefExpr::Lit(__value__) => {
                ::core::result::Result::Err(__PartialRefExpr::Lit(__value__))
            }
            __PartialRefExpr::Neg(__value__) => ::core::result::Result::Ok(__value__),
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
fn main() {
    let _ = Expr::Neg(Box::new(Expr::Lit(Lit(1)))).eval();
}
