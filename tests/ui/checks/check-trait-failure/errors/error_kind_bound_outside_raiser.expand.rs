#![feature(prelude_import)]
//! An `ErrorImplKind` bound that a program's own provider writes, outside any error raiser.
//!
//! `ClassifyKind` implements `Classifier<E>` for every `E: ErrorImplKind`, and `App` wires it.
//! The check of `ClassifierComponent: ConfigError` fails at that bound. The headline names
//! `ConfigError: std::error::Error`, which the impl of `ErrorImplKind` needs. No error raiser is
//! above the bound, so the chain ends at it as an ordinary `[CGP-E117]` bound, without the
//! error-kind helps.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::base::traits::ErrorImplKind;
use cgp::prelude::*;
pub trait CanClassify<E> {
    fn classify(&self, error: &E) -> bool;
}
impl<__Context__, E> CanClassify<E> for __Context__
where
    __Context__: Classifier<__Context__, E>,
{
    fn classify(&self, error: &E) -> bool {
        <__Context__ as Classifier<__Context__, E>>::classify(self, error)
    }
}
///Provider trait for [`CanClassify`]. A provider imports this trait's component key, [`ClassifierComponent`], beside it.
pub trait Classifier<
    __Context__,
    E,
>: IsProviderFor<ClassifierComponent, __Context__, (E)> {
    fn classify(__context__: &__Context__, error: &E) -> bool;
}
impl<__Provider__, __Context__, E> Classifier<__Context__, E> for __Provider__
where
    __Provider__: DelegateComponent<ClassifierComponent>
        + IsProviderFor<ClassifierComponent, __Context__, (E)>,
    <__Provider__ as DelegateComponent<
        ClassifierComponent,
    >>::Delegate: Classifier<__Context__, E>,
{
    fn classify(__context__: &__Context__, error: &E) -> bool {
        <<__Provider__ as DelegateComponent<
            ClassifierComponent,
        >>::Delegate as Classifier<__Context__, E>>::classify(__context__, error)
    }
}
///Component marker for [`CanClassify`].
pub struct ClassifierComponent;
impl<__Context__, E> Classifier<__Context__, E> for UseContext
where
    __Context__: CanClassify<E>,
{
    fn classify(__context__: &__Context__, error: &E) -> bool {
        <__Context__ as CanClassify<E>>::classify(__context__, error)
    }
}
impl<__Context__, E> IsProviderFor<ClassifierComponent, __Context__, (E)> for UseContext
where
    __Context__: CanClassify<E>,
{}
impl<__Context__, E, __Components__, __Path__> Classifier<__Context__, E>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@E)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@E)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@E)>>::Output,
    >>::Delegate: Classifier<__Context__, E>,
{
    fn classify(__context__: &__Context__, error: &E) -> bool {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@E)>>::Output,
        >>::Delegate as Classifier<__Context__, E>>::classify(__context__, error)
    }
}
impl<
    __Context__,
    E,
    __Components__,
    __Path__,
> IsProviderFor<ClassifierComponent, __Context__, (E)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@E)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@E)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@E)>>::Output,
    >>::Delegate: IsProviderFor<ClassifierComponent, __Context__, (E)>
        + Classifier<__Context__, E>,
{}
impl<__Context__, E: ErrorImplKind> Classifier<__Context__, E> for ClassifyKind {
    fn classify(__context__: &__Context__, _error: &E) -> bool {
        true
    }
}
impl<__Context__, E: ErrorImplKind> IsProviderFor<ClassifierComponent, __Context__, (E)>
for ClassifyKind {}
///Provider `ClassifyKind` for [`Classifier`].
pub struct ClassifyKind;
pub struct ConfigError {
    pub line: u32,
}
#[automatically_derived]
impl ::core::fmt::Debug for ConfigError {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(
            f,
            "ConfigError line",
            &&self.line,
        )
    }
}
pub struct App;
impl DelegateComponent<ClassifierComponent> for App {
    type Delegate = ClassifyKind;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ClassifierComponent, __Context__, __Params__> for App
where
    ClassifyKind: IsProviderFor<ClassifierComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ClassifierComponent, ConfigError> for App {}
fn main() {}
