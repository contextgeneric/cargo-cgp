#![feature(prelude_import)]
//! An orphan registration beside legal ones, whose keys the orphan rule takes as local.
//!
//! The rule counts the object of a local trait as local, and looks through references, `Box`, and
//! `Pin`, in the key and in the arguments of the namespace. The tool counts each such impl as a
//! second candidate for the error, and keeps rustc's `E0210`.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::pin::Pin;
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
pub trait LocalTrait {}
impl DefaultImpls1<ErrorRaiserComponent, ()> for dyn LocalTrait {
    type Delegate = RaisePlain;
}
impl DefaultImpls1<ErrorRaiserComponent, ()> for Pin<Box<Local>> {
    type Delegate = RaisePlain;
}
impl DefaultImpls1<ErrorRaiserComponent, ()> for &'static Box<dyn LocalTrait> {
    type Delegate = RaisePlain;
}
impl<Table> DefaultImpls1<Box<Local>, Table> for u8 {
    type Delegate = RaisePlain;
}
fn main() {}
