//! A `#[cgp_auto_dispatch]` call on an enum that borrows its payload's data.
//!
//! `Tag<'a>` holds a borrowed `&str`. The macro's blanket impl bounds the receiver for every
//! lifetime, which implies `Tag<'static>`. `show` builds a `Tag` from its borrowed argument and
//! calls `label`, which fails with rustc's `E0521`, "borrowed data escapes outside of function".
//! The error's note names the macro's `'static` requirement. The tool keeps the error without
//! naming the fix: a receiver borrowed for a lifetime the trait declares.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;
#[cgp_auto_dispatch]
pub trait HasLabel {
    fn label(&self) -> String;
}
pub struct Name<'a>(pub &'a str);
pub struct Code(pub u32);
impl HasLabel for Name<'_> {
    fn label(&self) -> String {
        self.0.to_owned()
    }
}
impl HasLabel for Code {
    fn label(&self) -> String {
        self.0.to_string()
    }
}
#[derive(CgpData)]
pub enum Tag<'a> {
    Name(Name<'a>),
    Code(Code),
}
fn show(text: &str) -> String {
    Tag::Name(Name(text)).label()
}
fn main() {
    let owned = String::from("x");
    let _ = show(&owned);
}
