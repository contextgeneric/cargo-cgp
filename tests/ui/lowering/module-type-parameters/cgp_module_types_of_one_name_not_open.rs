//! A `#[cgp_fn]` passes on two fields of the types `Tagged<u8>` and `Tagged<u32>` in one value, and
//! opens neither. `[CGP-E073]` must name both. `#[use_type]` takes each name once, so the `help`
//! must rename the second import, as `open Tagged<u32> as Tagged2`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E073

use cgp::prelude::*;

#[cgp_type]
pub trait HasUnitType {
    type Unit;
}

#[cgp_module]
#[use_type(HasUnitType.Unit)]
pub mod tags {
    use super::HasUnitType;

    pub struct Tagged<Value> {
        pub unit: Unit,
        pub value: Value,
    }

    pub struct Row {
        pub small: Tagged<u8>,
        pub large: Tagged<u32>,
    }
}

pub struct Pair<First, Second> {
    pub first: First,
    pub second: Second,
}

pub trait CanTakePair: Tags + Sized {
    fn take_pair(&self, pair: Pair<<Self as Tags>::Tagged<u8>, <Self as Tags>::Tagged<u32>>);
}

#[cgp_fn]
#[uses(CanTakePair)]
#[use_type(Tags.{open Row})]
pub fn take_row(&self, row: Row) {
    let pair = Pair {
        first: row.small,
        second: row.large,
    };
    self.take_pair(pair)
}

fn main() {}
