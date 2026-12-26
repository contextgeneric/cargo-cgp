//! A call to a `#[cgp_fn]` whose bare owned `#[implicit]` argument copies a `String` field of
//! another argument.
//!
//! `name` is read from `request`, so the bound is on the type parameter `Request` of the generated
//! trait, and not on the context `App`. The call fails for `LoginRequest`, whose `name` is a
//! `String`. The help keeps the `in` of the attribute, since `App` has no such field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E131

use cgp::prelude::*;

#[cgp_fn]
pub fn user_name<Request>(
    &self,
    request: &Request,
    #[implicit(in request)] name: String,
) -> String {
    name
}

#[derive(HasField)]
pub struct LoginRequest {
    pub name: String,
}

pub struct App;

fn main() {
    let request = LoginRequest {
        name: "alice".to_owned(),
    };
    println!("{}", App.user_name(&request));
}
