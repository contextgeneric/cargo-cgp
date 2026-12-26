//! A macro of the program that names its one argument twice in `#[check_providers]`.
//!
//! The tool tells a repeated provider from a repeated entry by the place of the provider. Both
//! mentions have the place of the argument here, so the `[CGP-E015]` says that the entry is listed
//! twice, and its help asks to remove one of two entries that the table does not have. The fix is
//! to name the provider once.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

macro_rules! check_both {
    ($provider:ty) => {
        // MISTAKE: the attribute names one provider twice.
        check_components! {
            #[check_providers($provider, $provider)]
            App {
                GreeterComponent,
            }
        }
    };
}

check_both!(GreetHello);

fn main() {}
