#![feature(prelude_import)]
//! Checks of a type that is no component's key, in tables that one macro of the program writes.
//!
//! The entries of `App` and `Shop` have one place, which is the key in the macro. The tool reports
//! a type there only when each check at the place is of one context, so rustc's two errors stay.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct NotAKey;
macro_rules! check_key {
    ($($context:ident),*) => {
        $(pub struct $context; check_components! { $context { NotAKey, } })*
    };
}
pub struct App;
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<NotAKey, ()> for App {}
pub struct Shop;
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<NotAKey, ()> for Shop {}
fn main() {}
