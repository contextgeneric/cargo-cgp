//! Two calls of one `macro_rules!` macro, which each write a provider with the same unimported
//! `Self::Error`.
//!
//! rustc prints an `E0220` for each call. Both are at one place in the macro, so the tool takes
//! them for one mistake and reports the one that arrives first, which differs between runs on
//! several threads. One `#[use_type]` in the macro fixes both.
//! `self_error_by_one_macro` has the two providers in one call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035
//@varies-under-threads: the two errors tie in the output's order, so the first to arrive counts

use cgp::prelude::*;

#[cgp_component(Validator)]
pub trait CanValidate {
    fn validate(&self) -> bool;
}

macro_rules! validator {
    ($provider:ident) => {
        #[cgp_impl(new $provider)]
        impl Validator {
            fn validate(&self) -> bool {
                let _error: Option<Self::Error> = None;
                true
            }
        }
    };
}

validator!(ValidateFirst);
validator!(ValidateSecond);

fn main() {}
