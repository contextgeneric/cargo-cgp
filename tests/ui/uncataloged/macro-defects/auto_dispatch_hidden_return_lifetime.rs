//! A `#[cgp_auto_dispatch]` trait method returning a `Cow<str>` with its lifetime elided.
//!
//! The walk's method takes the receiver's extractor rather than `&self`, so the return type's
//! hidden lifetime has no borrowed input to come from, and rustc reports `E0106`. Its help suggests
//! the lifetime the macro generated, a reserved name the program cannot write. The tool drops that
//! help but names no fix, though writing the lifetime, as `Cow<'_, str>`, compiles. This header
//! must not spell the generated name, or the source would write it.
//!
//! CGP error class: none yet; a failure of what a macro lowers, outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
