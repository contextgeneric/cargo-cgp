#![feature(prelude_import)]
//! `?` on a foreign error in functions that return another abstract type, another context's error,
//! and a nested `Result`.
//!
//! The tool keeps rustc's `E0277` for the first and the last. It takes the `Error` of any type
//! parameter for the context's, so the `[CGP-E080]` on `parse_for_other` proposes a magic method
//! that raises the wrong error.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
///Component marker for [`HasFaultType`].
pub struct FaultTypeProviderComponent;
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
impl<Fault, __Context__> FaultTypeProvider<__Context__> for UseType<Fault> {
    type Fault = Fault;
}
impl<Fault, __Context__> IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
for UseType<Fault> {}
impl<__Provider__, Fault, __Context__> FaultTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, FaultTypeProviderComponent, Type = Fault>,
{
    type Fault = Fault;
}
impl<
    __Provider__,
    Fault,
    __Context__,
> IsProviderFor<FaultTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, FaultTypeProviderComponent, Type = Fault>,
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
