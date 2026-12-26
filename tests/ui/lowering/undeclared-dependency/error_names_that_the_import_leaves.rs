//! Names that look like the unimported abstract type of a `[CGP-E035]`, which its import leaves.
//!
//! `#[use_type(HasErrorType.Error)]` rewrites the bare `Error` alone. It leaves a name with
//! arguments, one behind a path, another name, and a constructor. The body of a function inside the
//! provider cannot use the provider's context. Another provider and a free function need an import
//! or a type of their own. So each of them has to keep its error beside the `[CGP-E035]`. It is
//! rustc's, which suggests `std::error::Error`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Checker)]
pub trait CanCheck {
    fn check(&self) -> bool;
}

#[cgp_impl(new CheckNearNames)]
impl Checker {
    fn check(&self) -> bool {
        let _used: Option<Self::Error> = None;
        let _with_argument: Option<Error<u8>> = None;
        let _behind_path: Option<self::Error> = None;
        let _other_name: Option<Failure> = None;
        let _constructor = Error { code: 1 };
        fn helper() -> Option<Error> {
            None
        }
        true
    }
}

#[cgp_impl(new CheckBareName)]
impl Checker {
    fn check(&self) -> bool {
        let _error: Option<Error> = None;
        true
    }
}

pub fn outside() -> Option<Error> {
    None
}

fn main() {}
