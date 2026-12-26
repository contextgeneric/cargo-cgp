#![feature(prelude_import)]
//! A context joins `namespace DefaultNamespace;` and then wires a
//! bare, unprefixed component key (`ErrorTypeProviderComponent`) that the namespace
//! already *redirects*: `DefaultNamespace` maps that key, under its `@cgp.core.error`
//! prefix, to a `RedirectLookup`. The bare `DelegateComponent<ErrorTypeProviderComponent>`
//! entry overlaps the namespace's blanket forwarding, so coherence rejects the pair with
//! E0119 (plus a downstream note).
//!
//! Because the namespace's value for this key is a `RedirectLookup`, the tool recovers the redirect
//! target by normalizing `<ErrorTypeProviderComponent as DefaultNamespace<App>>::Delegate` through
//! the trait solver, so this reads as a *redirect collision* (`[CGP-E013]`) rather than a bare
//! overlap: it drops the redundant `IsProviderFor` half (and rustc's downstream note with it),
//! rewrites the `DelegateComponent` half to "[CGP-E013] conflicting wiring: `App` wires component
//! `ErrorTypeProviderComponent` directly, but it is redirected to
//! `@cgp.core.error.ErrorTypeProviderComponent`", and adds a `help` naming the provider and the
//! redirected key. If the normalization that `cargo-cgp-wiring-conflicts` asks for regresses, this
//! reverts to the `[CGP-E011]` overlap form.
//!
//! See cgp-knowledge-base/cgp/errors/wiring/namespace-override-conflict.md and
//! cgp-knowledge-base/cargo-cgp/error-code.md (CGP-E013).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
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
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
fn main() {}
