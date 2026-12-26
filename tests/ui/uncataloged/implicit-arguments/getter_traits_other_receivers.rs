//! Owned getters that take `&mut self`, a value of another type, and a tag beside `&self`.
//!
//! The tool names each getter and its type in a `[CGP-E071]`. Its help writes every getter with the
//! parameters that the trait gives it. The abstract type reads `Self::Request`, which the trait
//! accepts beside the imported `Request`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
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
