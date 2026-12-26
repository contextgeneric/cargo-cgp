#![feature(prelude_import)]
//! A check entry for a type that is no component's key.
//!
//! `NotAKey` keys no provider trait. The tool says that the check names no component, and asks for
//! the key that `#[cgp_component]` defines, in place of the generated bound
//! `CanUseComponent<NotAKey>` that rustc names.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct NotAKey;
pub struct App;
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<NotAKey, ()> for App {}
fn main() {}
