#![feature(prelude_import)]
//! `Self::Error` without its import in a `#[cgp_fn]` signature, a getter, a component's default
//! method, and a `#[cgp_module]`.
//!
//! Each definition gets one `[CGP-E035]`. rustc reports the getter's use and the default method's
//! twice, for `Self` and for `__Context__`, at one caret, and the tool drops the copy. The two
//! functions of the module share one impl, which one import fixes, so the tool drops the second
//! use.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `last_error` operation.
pub trait LastError {
    ///The `last_error` operation.
    fn last_error(&self) -> Option<Self::Error>;
}
impl<__Context__> LastError for __Context__ {
    fn last_error(&self) -> Option<Self::Error> {
        None
    }
}
pub trait HasLastError {
    fn last_error(&self) -> &Option<Self::Error>;
}
impl<__Context__> HasLastError for __Context__
where
    __Context__: HasField<Symbol!("last_error"), Value = Option<__Context__::Error>>,
{
    fn last_error(&self) -> &Option<__Context__::Error> {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("last_error")>)
    }
}
mod checks {
    ///The trait for the `checks` module.
    pub trait Checks {
        ///The `first` operation.
        fn first(&self) -> bool;
        ///The `second` operation.
        fn second(&self) -> bool;
    }
    impl<__Context__> Checks for __Context__ {
        fn first(&self) -> bool {
            let _error: Option<Self::Error> = None;
            true
        }
        fn second(&self) -> bool {
            let _error: Option<Self::Error> = None;
            true
        }
    }
}
pub use checks::*;
pub trait CanValidate {
    fn validate(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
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
    fn validate(__context__: &__Context__) -> bool {
        let _error: Option<__Context__::Error> = None;
        true
    }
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
fn main() {}
