//! An enum with a lifetime parameter dispatched through `&self` for any lifetime.
//!
//! `UseDispatch`'s impl for a borrowed receiver bounds its walk `for<'__a__>` over the enum's
//! `ExtractorRef<'__a__>`, which requires the enum to outlive every `'__a__`. So `Borrowed<'a>`
//! dispatches through `&self` only as `Borrowed<'static>`, and the check for every `'a` fails with
//! two bare `E0477`s, for `Borrowed<'a>` and `Word<'a>`, that name no bound.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(LengthGetter)]
#[derive_dispatch]
pub trait HasLength {
    fn length(#[dispatch] &self) -> usize;
}

#[derive(CgpData)]
pub enum Borrowed<'a> {
    Word(Word<'a>),
    Count(Count),
}

pub struct Word<'a>(pub &'a str);

pub struct Count(pub usize);

impl HasLength for Word<'_> {
    fn length(&self) -> usize {
        self.0.len()
    }
}

impl HasLength for Count {
    fn length(&self) -> usize {
        self.0
    }
}

delegate_components! {
    <'a> Borrowed<'a> {
        LengthGetterComponent: UseDispatch,
    }
}

check_components! {
    <'a> Borrowed<'a> {
        LengthGetterComponent,
    }
}

fn main() {}
