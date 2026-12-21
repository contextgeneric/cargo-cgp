//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with a foreign enum.
//!
//! `total<T: HasArea>` takes `&T`, and `Option<u64>` does not implement `HasArea`. The trait's
//! blanket impl covers an extensible enum. No derive can give `Option<u64>` the data traits that
//! the impl asks for, since the crate does not define the enum. The concern is that the walk blames
//! those traits on `Option<u64>`. The tool keeps rustc's diagnostic, which names
//! ``the trait bound `Option<u64>: HasArea` is not satisfied``. Its output is the same without the
//! walk's skip of an impl that the type can never use.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

fn total<T: HasArea>(item: &T) -> f64 {
    item.area()
}

fn main() {
    let value: Option<u64> = Some(1);
    let _ = total(&value);
}
