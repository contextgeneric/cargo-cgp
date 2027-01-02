//! Two bounds of one call that fail for a context, of which one is on a trait of CGP.
//!
//! `App` lacks the field `name` that `GetName` reads, and does not implement `Clone`. The function
//! `keep` and the struct `Holder` require both. rustc reports each bound at the same argument, and
//! names the bound in a note. The output must have the error on `Clone` beside the one on the
//! missing field, whose repeat at the second call can go.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_fn]
fn get_name(&self, #[implicit] name: &str) -> String {
    name.to_owned()
}

pub fn keep<T: GetName + Clone>(_value: T) {}

pub struct Holder<T: GetName + Clone>(pub T);

#[derive(HasField)]
pub struct App {
    pub label: String,
}

pub fn build() -> App {
    App {
        label: String::new(),
    }
}

fn main() {
    keep(build());
    let _holder = Holder(build());
}
