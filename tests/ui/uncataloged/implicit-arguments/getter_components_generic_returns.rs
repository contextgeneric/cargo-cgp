//! `#[cgp_getter]` components whose owned returns depend on a parameter, on the trait's own type,
//! or on an abstract type, and two with other receivers.
//!
//! The macro copies each return in the impls of its providers, which rustc reports at the
//! attribute. Each `[CGP-E071]` names the getter with the parameters of the program's trait. For a
//! return that a bound can make `Copy`, the help also says where to declare the bound.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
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
