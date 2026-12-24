//! Recovering the structural mistakes in a wiring or its checks from the generated items the
//! compiler's error lands on.
//!
//! A check table that lists one entry twice makes the compiler reject the two identical check impls
//! it generates, and a generic parameter a `for` loop, a `#[default_impl]`, or a wiring entry binds
//! without its key leaves the generated impl unable to bind it; either way the compiler names only
//! the generated items. Each
//! detector here confirms one mistake from the items at the error's caret and fills its rustc-free
//! model, which the emitter words as a
//! [`CheckMistake`](cargo_cgp_check_tables::CheckMistake) or an
//! [`EntryMistake`](cargo_cgp_entry_generics::EntryMistake).

mod default_impl;
mod duplicate_check;
mod entry_parameters;
mod loop_key;

pub use default_impl::*;
pub use duplicate_check::*;
pub use entry_parameters::*;
pub use loop_key::*;
