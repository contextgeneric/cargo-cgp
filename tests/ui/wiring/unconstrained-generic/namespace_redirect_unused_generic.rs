//! `cgp_namespace!` redirects with a generic parameter that the key does not use.
//!
//! The redirect of `GreeterComponent` never uses its `T`, and the tool reports it as a
//! `#[default_impl]`, in a `[CGP-E018]` that names the generated `RedirectLookup` as the provider.
//! The fix is to remove `<T>` from the entry. The path of `PricerComponent` uses its `T`, so that
//! entry gets the `[CGP-E019]`, whose help points at the use without naming `RedirectLookup`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E018 CGP-E019

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Pricer)]
pub trait CanPrice {
    fn price(&self);
}

cgp_namespace! {
    new AppNamespace {
        <T> GreeterComponent => @app.greeter,
        <T> PricerComponent => @app.T,
    }
}

fn main() {}
