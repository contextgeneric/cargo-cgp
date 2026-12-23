//! What the emitter's context is made of: the wiring that names every provider of its components,
//! with the stages in the order they run. This module imports the emitter, never the reverse.

mod check_entry;
mod crate_facts;
mod resolver;
mod wiring;

pub use check_entry::*;
pub use crate_facts::*;
pub use resolver::*;
