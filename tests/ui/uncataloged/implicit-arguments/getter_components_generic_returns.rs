//! `#[cgp_getter]` components whose owned returns depend on a parameter, on the trait's own type,
//! or on an abstract type, and two with other receivers.
//!
//! The macro copies each return in the impls of its providers, which rustc reports at the
//! attribute. The three generic returns keep rustc's error, which names no getter. The other two
//! get a `[CGP-E071]`, whose help writes `&self` in place of `&mut self` and of the request.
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

pub struct Tag;

#[cgp_getter]
pub trait HasItem<Item> {
    fn item(&self) -> Item;
}

#[cgp_getter]
pub trait HasTitle {
    type Title: Clone;

    fn title(&self) -> Self::Title;
}

#[cgp_getter]
#[use_type(HasRequestType.Request)]
pub trait HasRequest {
    fn request(&mut self) -> Request;
}

#[cgp_getter]
pub trait HasBuffer {
    fn buffer(&mut self) -> Vec<u8>;
}

#[cgp_getter]
#[use_type(HasRequestType.Request)]
pub trait HasUserName {
    fn user_name(request: &Request, _tag: PhantomData<Tag>) -> String;
}

fn main() {}
