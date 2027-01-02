//! `cgp_namespace!` redirects with a generic parameter that the key does not use.
//!
//! The redirect of `GreeterComponent` never uses its `T`, so the help of its `[CGP-E019]` asks to
//! remove it. The path of `PricerComponent` uses its `T`, so that help points at the use. Neither
//! names the generated `RedirectLookup`, which the program does not write.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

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
