//! A value of a tuple struct whose bound fails, given where it needs a trait that it does not
//! implement.
//!
//! `App` lacks the field `name` that the bound of `Holder` reads. The `Holder` that is built has no
//! `Clone`, which is a mistake of its own that rustc reports on the whole constructor call. The
//! output must have both errors, and not take the second one for the failure of `Holder`'s bound.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_fn]
fn get_name(&self, #[implicit] name: &str) -> String {
    name.to_owned()
}

pub struct Holder<T: GetName>(pub T);

pub fn keep<T: Clone>(_value: T) {}

#[derive(HasField)]
pub struct App {
    pub label: String,
}

fn main() {
    let app = App {
        label: String::new(),
    };
    keep(Holder(app));
}
