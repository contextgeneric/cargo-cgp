//! The program's own types whose names hold `IsProviderFor` and `DelegateComponent`, each with a
//! trait implemented twice.
//!
//! rustc names the types in its `E0119`s, so each message mentions a trait of CGP's wiring. No impl
//! of that trait is at the caret, so both errors must stay exactly as rustc prints them.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

pub trait Report {}

pub struct IsProviderForReport;

impl Report for IsProviderForReport {}

// MISTAKE: the trait is implemented twice for the type.
impl Report for IsProviderForReport {}

pub struct DelegateComponentReport;

impl Report for DelegateComponentReport {}

// MISTAKE: the trait is implemented twice for the type.
impl Report for DelegateComponentReport {}

fn main() {}
