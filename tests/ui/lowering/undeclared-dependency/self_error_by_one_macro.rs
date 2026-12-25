//! Two providers that one `macro_rules!` macro writes, each with the same unimported `Self::Error`.
//!
//! The two uses are one place in the source, for which rustc prints one `E0220`. The tool rewords
//! it as a `[CGP-E035]`, and one `#[use_type]` in the macro fixes both.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Validator)]
pub trait CanValidate {
    fn validate(&self) -> bool;
}

macro_rules! validators {
    ($($provider:ident),*) => {
        $(
            #[cgp_impl(new $provider)]
            impl Validator {
                fn validate(&self) -> bool {
                    let _error: Option<Self::Error> = None;
                    true
                }
            }
        )*
    };
}

validators!(ValidateFirst, ValidateSecond);

fn main() {}
