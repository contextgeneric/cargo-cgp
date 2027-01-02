#![feature(prelude_import)]
//! `?` on a foreign error in functions that return another abstract type, another context's error,
//! and a nested `Result`.
//!
//! `.raise_error()` raises the error of the function's own context, which none of the three
//! returns. So the tool keeps rustc's `E0277`, which names the type that each one returns.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasFaultType {
    type Fault;
}
impl<__Context__> HasFaultType for __Context__
where
    __Context__: FaultTypeProvider<__Context__>,
{
    type Fault = <__Context__ as FaultTypeProvider<__Context__>>::Fault;
}
///Provider trait for [`HasFaultType`]. A provider imports this trait's component key, [`FaultTypeProviderComponent`], beside it.
pub trait FaultTypeProvider<
    __Context__,
>: IsProviderFor<FaultTypeProviderComponent, __Context__, ()> {
    type Fault;
}
impl<__Provider__, __Context__> FaultTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FaultTypeProviderComponent>
        + IsProviderFor<FaultTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FaultTypeProviderComponent,
    >>::Delegate: FaultTypeProvider<__Context__>,
{
    type Fault = <<__Provider__ as DelegateComponent<
        FaultTypeProviderComponent,
    >>::Delegate as FaultTypeProvider<__Context__>>::Fault;
}
mod __has_fault_type {
    ///Component marker for [`HasFaultType`](super::HasFaultType).
    pub struct FaultTypeProviderComponent;
    ///The short name of the key of [`HasFaultType`](super::HasFaultType), for a `type` statement.
    pub mod fault_type_provider {
        ///The short name of [`FaultTypeProviderComponent`](super::FaultTypeProviderComponent), for a `type` statement.
        pub type Fault = super::FaultTypeProviderComponent;
    }
}
pub use __has_fault_type::FaultTypeProviderComponent;
pub use __has_fault_type::fault_type_provider;
impl IsTypeComponent for fault_type_provider::Fault {}
impl<__Context__> FaultTypeProvider<__Context__> for UseContext
where
    __Context__: HasFaultType,
{
    type Fault = <__Context__ as HasFaultType>::Fault;
}
impl<__Context__> IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasFaultType,
{}
impl<__Context__, __Components__, __Path__> FaultTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: FaultTypeProvider<__Context__>,
{
    type Fault = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as FaultTypeProvider<__Context__>>::Fault;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
        + FaultTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> FaultTypeProvider<__Context__> for UseType<__Type__> {
    type Fault = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> FaultTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, FaultTypeProviderComponent, Type = __Type__>,
{
    type Fault = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, FaultTypeProviderComponent, Type = __Type__>,
{}
///The trait for the `parse_with_fault` operation.
pub trait ParseWithFault: HasFaultType {
    ///The `parse_with_fault` operation.
    fn parse_with_fault(&self, raw: &str) -> Result<u16, <Self as HasFaultType>::Fault>;
}
impl<__Context__> ParseWithFault for __Context__
where
    Self: HasFaultType,
{
    fn parse_with_fault(&self, raw: &str) -> Result<u16, <Self as HasFaultType>::Fault> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `parse_for_other` operation.
pub trait ParseForOther<Other: HasErrorType> {
    ///The `parse_for_other` operation.
    fn parse_for_other(&self, _other: &Other, raw: &str) -> Result<u16, Other::Error>;
}
impl<__Context__, Other: HasErrorType> ParseForOther<Other> for __Context__ {
    fn parse_for_other(&self, _other: &Other, raw: &str) -> Result<u16, Other::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `parse_nested` operation.
pub trait ParseNested: HasErrorType {
    ///The `parse_nested` operation.
    fn parse_nested(
        &self,
        raw: &str,
    ) -> Result<Result<u16, <Self as HasErrorType>::Error>, String>;
}
impl<__Context__> ParseNested for __Context__
where
    Self: HasErrorType,
{
    fn parse_nested(
        &self,
        raw: &str,
    ) -> Result<Result<u16, <Self as HasErrorType>::Error>, String> {
        Ok(Ok(raw.parse::<u16>()?))
    }
}
fn main() {}
