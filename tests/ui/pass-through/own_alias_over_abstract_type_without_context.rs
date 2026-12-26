//! A type alias that the program writes itself, over the abstract type of a context, used without
//! its context. rustc gives the `E0284` that a type of a `#[cgp_module]` gets, but no module
//! declares `QuantityPair`, so the tool must leave the error as it is.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

#[cgp_type]
pub trait HasQuantityType {
    type Quantity;
}

pub struct Pair<Item> {
    pub one: Item,
    pub other: Item,
}

pub type QuantityPair<Context> = Pair<<Context as HasQuantityType>::Quantity>;

pub fn sum() -> u64 {
    let pair = QuantityPair {
        one: 3u64,
        other: 4u64,
    };
    pair.one + pair.other
}

fn main() {}
