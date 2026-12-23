//! The emitter's context, [`CgpEmitter`], which the driver installs: its fields, and the wiring
//! that names every provider of its components, with the stages in the order they run. This module
//! imports the emitter, never the reverse.

mod cgp_emitter;
mod check_entry;
mod crate_facts;
mod install;
mod resolver;
mod wiring;

pub use cgp_emitter::*;
pub use check_entry::*;
pub use crate_facts::*;
pub use install::install;
pub use resolver::*;
