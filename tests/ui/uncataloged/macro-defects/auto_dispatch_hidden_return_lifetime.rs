//! A `#[cgp_auto_dispatch]` trait method returning a `Cow<str>` with its lifetime elided.
//!
//! The walk's method takes the receiver's extractor rather than `&self`, so the return type's
//! hidden lifetime has no borrowed input to come from, and rustc reports `E0106`. Its help suggests
//! the lifetime the macro generated, a reserved name the program cannot write. The tool writes that
//! lifetime as `'_` instead. Its help then gives `Cow<'_, str>`, which compiles. This header must
//! not spell the generated name, or the source would write it.
//!
//! CGP error class: none yet; a failure of what a macro lowers, outside the catalog.

//@quality: acceptable
//@codes: none

use std::borrow::Cow;

use cgp::prelude::*;

#[derive(CgpVariant)]
pub enum Named {
    Labeled(Labeled),
    Anonymous(Anonymous),
}

pub struct Labeled {
    pub name: String,
}

pub struct Anonymous;

#[cgp_auto_dispatch]
pub trait HasName {
    fn name(&self) -> Cow<str>;
}

impl HasName for Labeled {
    fn name(&self) -> Cow<str> {
        Cow::Borrowed(&self.name)
    }
}

impl HasName for Anonymous {
    fn name(&self) -> Cow<str> {
        Cow::Owned("anonymous".to_owned())
    }
}

fn main() {
    let _ = Named::Anonymous(Anonymous).name();
}
