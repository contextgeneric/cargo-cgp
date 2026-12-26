//! Providers that write a type of their component's requirement by its whole path, without
//! declaring the requirement.
//!
//! The types stand in a method's arguments, its result, and its body, and one comes from a trait
//! behind the required one. The `[CGP-E036]` names what to declare for `LoadLast` and
//! `PickNothing`, and the `[CGP-E035]` for `LoadBoth`, which writes `Self::Error` too. rustc also
//! reports each such type as not well-formed, and each method as stricter than its trait. These
//! errors have the same cause and stay beside the reports, on the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035 CGP-E036

use cgp::prelude::*;

pub trait HasItem<Kind> {
    type Item;
}

pub trait CanFail: HasErrorType {}

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self, last: Option<Error>) -> Vec<Error>;
}

#[cgp_component(Picker)]
#[extend(HasItem<u8>, CanFail)]
pub trait CanPick {
    fn pick(&self) -> Result<<Self as HasItem<u8>>::Item, <Self as HasErrorType>::Error>;
}

#[cgp_impl(new LoadLast)]
impl Loader {
    fn load(
        &self,
        last: Option<<Self as HasErrorType>::Error>,
    ) -> Vec<<Self as HasErrorType>::Error> {
        let all: Vec<<Self as HasErrorType>::Error> = last.into_iter().collect();
        all
    }
}

#[cgp_impl(new PickNothing)]
impl Picker {
    fn pick(&self) -> Result<<Self as HasItem<u8>>::Item, <Self as HasErrorType>::Error> {
        todo!()
    }
}

#[cgp_impl(new LoadBoth)]
impl Loader {
    fn load(
        &self,
        last: Option<<Self as HasErrorType>::Error>,
    ) -> Vec<<Self as HasErrorType>::Error> {
        let first: Option<Self::Error> = last;
        first.into_iter().collect()
    }
}

fn main() {}
