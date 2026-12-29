//! Two `?` on one line, on errors of two types that the function's error does not convert from.
//!
//! rustc words both errors with the same headline and names the type only in the label, as
//! `ParseIntError` and as `std::fmt::Error`. They need two impls, so both must show, in a crate
//! that uses CGP too.
//!
//! CGP error class: none; plain Rust the tool passes through.

//@rewrites-falsely: the second error is merged into the first, whose label names another type

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct AppError;

fn port() -> Result<u16, std::num::ParseIntError> {
    "1".parse()
}

fn text() -> Result<String, std::fmt::Error> {
    Ok(String::new())
}

fn load() -> Result<(u16, String), AppError> {
    Ok((port()?, text()?))
}

fn main() {
    let _ = load();
}
