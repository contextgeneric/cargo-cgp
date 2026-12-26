//! A `#[check_providers]` table that names two providers which some types make equal.
//!
//! rustc's `E0119` stays, which names the generated `__CheckApp`. Its two carets end on the two
//! providers. The `[CGP-E015]` covers a provider that is named twice and entries that conflict, and
//! has no wording for this one.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetWith<Tag>)]
impl<Tag> Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App<T>(pub T);

// MISTAKE: the two providers are one for `App<u8>`.
check_components! {
    #[check_providers(GreetWith<T>, GreetWith<u8>)]
    <T> App<T> {
        GreeterComponent,
    }
}

fn main() {}
