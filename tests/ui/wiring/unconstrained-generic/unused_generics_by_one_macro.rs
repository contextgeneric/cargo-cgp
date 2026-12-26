//! Entries and registrations with an unused parameter that one macro of the program writes in
//! several calls.
//!
//! The impls of two calls declare their parameter at one place, and the tool takes the first of
//! them. The `[CGP-E019]` on `Kiosk` and the `[CGP-E018]` on `String` stand for both calls, and the
//! reports on `Mall` and `u8` show once those are fixed.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E018 CGP-E019
//@varies-under-threads: two calls share a place, and the first error to arrive is reported

use std::fmt::Display;

use cgp::prelude::*;

#[cgp_component(ShowImpl)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

pub struct ShowWith<T>(pub T);

macro_rules! wire {
    ($context:ident) => {
        delegate_components! {
            $context {
                <T> ShowImplComponent: ShowWith<T>,
            }
        }
    };
}

pub struct Kiosk;
pub struct Mall;

// MISTAKE: the key does not use `T`.
wire!(Kiosk);
wire!(Mall);

cgp_namespace! {
    new AppNamespace {}
}

macro_rules! register {
    ($provider:ident, $key:ty) => {
        #[cgp_impl(new $provider)]
        #[default_impl($key in AppNamespace)]
        impl<T: Display> ShowImpl<T> {
            fn show(&self, value: &T) -> String {
                value.to_string()
            }
        }
    };
}

// MISTAKE: the provider's impl is generic over `T`.
register!(ShowText, String);
register!(ShowNumber, u8);

fn main() {}
