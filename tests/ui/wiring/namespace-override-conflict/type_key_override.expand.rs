#![feature(prelude_import)]
//! A namespace's entry for an ordinary type, `String`, that a context and a child namespace bind
//! again.
//!
//! `Base` binds `String`. `App` joins `Base` and `Child` inherits it, and each binds `String` too.
//! The key is a type and not a component, so each `[CGP-E011]` words it as one.
//!
//! CGP error class: namespace override conflict (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-override-conflict.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct First;
pub struct Second;
///Wiring table for the `Base` namespace.
pub struct __BaseComponents;
///The `Base` namespace's wiring table.
pub trait Base<__Table__> {
    ///The provider table the `Base` namespace delegates to.
    type Delegate;
}
impl<__Table__> Base<__Table__> for String {
    type Delegate = First;
}
impl<__Table__, __Wildcard__> Base<__Table__>
for PathCons<Symbol!("app"), PathCons<String, __Wildcard__>> {
    type Delegate = First;
}
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: Base<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: Base<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl DelegateComponent<String> for App {
    type Delegate = Second;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<String, __Context__, __Params__>
for App
where
    Second: IsProviderFor<String, __Context__, __Params__>,
{}
///Wiring table for the `Child` namespace.
pub struct __ChildComponents;
///The `Child` namespace's wiring table.
pub trait Child<__Table__> {
    ///The provider table the `Child` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> Child<__Table__> for __Key__
where
    __Key__: Base<__ChildComponents>,
    __Key__: Base<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Table__> Child<__Table__> for String {
    type Delegate = Second;
}
fn main() {}
