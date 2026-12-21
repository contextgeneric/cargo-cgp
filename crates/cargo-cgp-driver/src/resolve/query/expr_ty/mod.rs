//! Reading an expression's type from its syntax and from declared signatures, never from typeck
//! results, which the emitter cannot force.

mod binding;
mod call;
mod method;
mod typer;

pub use typer::*;
