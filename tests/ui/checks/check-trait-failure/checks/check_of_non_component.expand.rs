#![feature(prelude_import)]
//! A check entry for a type that is no component's key.
//!
//! `NotAKey` keys no provider trait, so it has no parameters for the entry to leave out.
//! `[CGP-E060]` declines, and rustc's `E0277` stays, which names the generated bound
//! `CanUseComponent<NotAKey>`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
