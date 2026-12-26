//! Getter traits whose owned returns hold a type parameter inside another type.
//!
//! A bound `Copy` on the parameters lets the macro copy `first`, `entry`, and `tag`, and no bound
//! lets it copy a `Vec`. rustc's errors stay, at the attribute, and name no getter.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasEntries<Key, Value> {
    fn first(&self) -> Option<Key>;

    fn entry(&self) -> (Key, [Value; 2]);

    fn tag(&self) -> (PhantomData<Key>, Value);

    fn all(&self) -> Vec<Value>;
}

fn main() {}
