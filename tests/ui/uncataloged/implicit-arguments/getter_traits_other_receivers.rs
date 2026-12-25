//! Owned getters that take `&mut self`, a value of another type, and a tag beside `&self`.
//!
//! The tool names each getter and its type in a `[CGP-E071]`. Its help writes every signature with
//! `&self` alone, so it does not fit the three getters here.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_type]
pub trait HasRequestType {
    type Request;
}

#[cgp_auto_getter]
pub trait HasBuffer {
    fn buffer(&mut self) -> Vec<u8>;
}

#[cgp_auto_getter]
#[use_type(HasRequestType.Request)]
pub trait HasUserName {
    fn user_name(request: &Request) -> String;
}

pub struct Tag;

#[cgp_auto_getter]
pub trait HasTagged {
    fn tagged(&self, _tag: PhantomData<Tag>) -> String;
}

fn main() {}
