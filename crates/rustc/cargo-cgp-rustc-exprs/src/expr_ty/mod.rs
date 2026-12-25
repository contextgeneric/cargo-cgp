//! Reading an expression's type from its syntax and from declared signatures, never from typeck
//! results, which cannot be forced while a diagnostic is emitted.

mod binding;
mod call;
mod method;
mod typer;

pub use typer::ExprTyper;
