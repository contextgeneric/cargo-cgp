#![feature(prelude_import)]
//! `Self::Error` without an import, where two abstract-type traits declare an `Error`.
//!
//! The crate defines its own `#[cgp_type] trait HasErrorType` beside CGP's, so the abstract type
//! the provider means cannot be told from the name alone. The tool leaves rustc's `E0220` as it is
//! rather than guess which trait to import.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod local {
    use cgp::prelude::*;
    pub trait HasErrorType {
        type Error;
    }
    impl<__Context__> HasErrorType for __Context__
    where
        __Context__: ErrorTypeProvider<__Context__>,
    {
        type Error = <__Context__ as ErrorTypeProvider<__Context__>>::Error;
    }
    ///Provider trait for [`HasErrorType`]. A provider imports this trait's component key, [`ErrorTypeProviderComponent`], beside it.
    pub trait ErrorTypeProvider<
        __Context__,
    >: IsProviderFor<ErrorTypeProviderComponent, __Context__, ()> {
        type Error;
    }
    impl<__Provider__, __Context__> ErrorTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ErrorTypeProviderComponent>
            + IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ErrorTypeProviderComponent,
        >>::Delegate: ErrorTypeProvider<__Context__>,
    {
        type Error = <<__Provider__ as DelegateComponent<
            ErrorTypeProviderComponent,
        >>::Delegate as ErrorTypeProvider<__Context__>>::Error;
    }
    mod __has_error_type {
        ///Component marker for [`HasErrorType`](super::HasErrorType).
        pub struct ErrorTypeProviderComponent;
        ///The short name of the key of [`HasErrorType`](super::HasErrorType), for a `type` statement.
        pub mod error_type_provider {
            ///The short name of [`ErrorTypeProviderComponent`](super::ErrorTypeProviderComponent), for a `type` statement.
            pub type Error = super::ErrorTypeProviderComponent;
        }
    }
    pub use __has_error_type::ErrorTypeProviderComponent;
    pub use __has_error_type::error_type_provider;
    impl IsTypeComponent for error_type_provider::Error {}
    impl<__Context__> ErrorTypeProvider<__Context__> for UseContext
    where
        __Context__: HasErrorType,
    {
        type Error = <__Context__ as HasErrorType>::Error;
    }
    impl<__Context__> IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasErrorType,
    {}
    impl<__Context__, __Components__, __Path__> ErrorTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ErrorTypeProvider<__Context__>,
    {
        type Error = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ErrorTypeProvider<__Context__>>::Error;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
            + ErrorTypeProvider<__Context__>,
    {}
    impl<__Type__, __Context__> ErrorTypeProvider<__Context__> for UseType<__Type__> {
        type Error = __Type__;
    }
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<ErrorTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> ErrorTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ErrorTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Error = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ErrorTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub trait CanValidate {
    fn validate(&self) -> bool;
}
impl<__Context__> CanValidate for __Context__
where
    __Context__: Validator<__Context__>,
{
    fn validate(&self) -> bool {
        <__Context__ as Validator<__Context__>>::validate(self)
    }
}
///Provider trait for [`CanValidate`]. A provider imports this trait's component key, [`ValidatorComponent`], beside it.
pub trait Validator<__Context__>: IsProviderFor<ValidatorComponent, __Context__, ()> {
    fn validate(__context__: &__Context__) -> bool;
}
impl<__Provider__, __Context__> Validator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ValidatorComponent>
        + IsProviderFor<ValidatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ValidatorComponent,
    >>::Delegate: Validator<__Context__>,
{
    fn validate(__context__: &__Context__) -> bool {
        <<__Provider__ as DelegateComponent<
            ValidatorComponent,
        >>::Delegate as Validator<__Context__>>::validate(__context__)
    }
}
///Component marker for [`CanValidate`].
pub struct ValidatorComponent;
impl<__Context__> Validator<__Context__> for UseContext
where
    __Context__: CanValidate,
{
    fn validate(__context__: &__Context__) -> bool {
        <__Context__ as CanValidate>::validate(__context__)
    }
}
impl<__Context__> IsProviderFor<ValidatorComponent, __Context__, ()> for UseContext
where
    __Context__: CanValidate,
{}
impl<__Context__, __Components__, __Path__> Validator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Validator<__Context__>,
{
    fn validate(__context__: &__Context__) -> bool {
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ValidatorComponent, __Context__, ()>
        + Validator<__Context__>,
{}
impl<__Context__> Validator<__Context__> for ValidateNothing {
    fn validate(__context__: &__Context__) -> bool {
        let _error: Option<__Context__::Error> = None;
        true
    }
}
impl<__Context__> IsProviderFor<ValidatorComponent, __Context__, ()>
for ValidateNothing {}
///Provider `ValidateNothing` for [`Validator`].
pub struct ValidateNothing;
fn main() {}
