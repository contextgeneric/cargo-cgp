#![feature(prelude_import)]
//! The types of a module in another crate, used in the two wrong ways: a `#[cgp_fn]` passes on a
//! `Badge` of the open struct `Lanyard` without opening it, and plain code names the struct `Badge`
//! without its context. The messages must read as for a module of the program: `[CGP-E073]` with
//! `open Badge`, and `[CGP-E074]` with `Badge::<App>`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::badges::{
    Badge, CodeTypeProviderComponent, HasBadgeTypes, HasCodeType, Lanyard, ReadBadge,
};
///The trait for the `lanyard_code` operation.
pub trait LanyardCode: HasBadgeTypes + HasCodeType {
    ///The `lanyard_code` operation.
    fn lanyard_code(
        &self,
        lanyard: <Self as HasBadgeTypes>::Lanyard,
    ) -> <Self as HasCodeType>::Code;
}
impl<__Context__> LanyardCode for __Context__
where
    Self: ReadBadge,
    Self: HasBadgeTypes<Lanyard = Lanyard<Self>>,
    Self: HasCodeType,
{
    fn lanyard_code(
        &self,
        lanyard: <Self as HasBadgeTypes>::Lanyard,
    ) -> <Self as HasCodeType>::Code {
        self.read_badge(lanyard.badge)
    }
}
pub struct App;
impl DelegateComponent<CodeTypeProviderComponent> for App {
    type Delegate = UseType<u64>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CodeTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<u64>: IsProviderFor<CodeTypeProviderComponent, __Context__, __Params__>,
{}
pub fn renew(badge: &Badge<App>) -> Badge<App> {
    let renewed = Badge { code: badge.code + 1 };
    renewed
}
fn main() {}
