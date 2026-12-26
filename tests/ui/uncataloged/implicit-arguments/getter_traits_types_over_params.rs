//! A getter trait whose owned returns hold a type parameter inside another type.
//!
//! The `[CGP-E071]` names the four getters. The help of each one offers the bounds that its type
//! needs to be `Copy`. For `tag` that is one on `Value` alone, since a `PhantomData` is always
//! `Copy`, and for the `Vec` of `all` there is none.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasEntries<Key, Value> {
    fn first(&self) -> Option<Key>;

    fn entry(&self) -> (Key, [Value; 2]);

    fn tag(&self) -> (PhantomData<Key>, Value);

    fn all(&self) -> Vec<Value>;
}

fn main() {}
