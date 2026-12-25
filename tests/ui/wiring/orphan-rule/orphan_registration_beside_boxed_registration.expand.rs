#![feature(prelude_import)]
//! An orphan registration beside a legal one for a `Box` of a local type keeps rustc's `E0210`.
//!
//! The registration keys `String` into a foreign component's per-type table, and its caret, the
//! `#[cgp_impl]` attribute, is not on the generated impl. So the tool reports it as `[CGP-E022]`
//! only when it is the one candidate of the crate. The orphan rule looks through `Box`, so the impl
//! for `Box<Local>` is legal. The tool does not look through it, counts that impl as a second
//! candidate, and declines the error.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::DefaultImpls1;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::prelude::*;
impl<__Context__> ErrorRaiser<__Context__, String> for RaisePlain
where
    __Context__: HasErrorType,
{
    fn raise_error(error: String) -> <__Context__ as HasErrorType>::Error {
        {
            ::core::panicking::panic_fmt(format_args!("{0}", error));
        }
    }
}
impl<__Context__> IsProviderFor<ErrorRaiserComponent, __Context__, (String)>
for RaisePlain
where
    __Context__: HasErrorType,
{}
///Provider `RaisePlain` for [`ErrorRaiser`].
pub struct RaisePlain;
impl<__Components__> DefaultImpls1<ErrorRaiserComponent, __Components__> for String {
    type Delegate = RaisePlain;
}
pub struct Local;
impl DefaultImpls1<ErrorRaiserComponent, ()> for Box<Local> {
    type Delegate = RaisePlain;
}
fn main() {}
