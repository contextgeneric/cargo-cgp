//! The emitter's contexts, of which the driver installs the one for the active output format:
//! [`JsonCgpEmitter`] and [`HumanCgpEmitter`]. Each holds the emitter's core and an
//! [`EmitterMemory`], and takes its providers from [`SharedEmitterComponents`], which lists the
//! stages in the order they run. [`run_after_expansion`] runs the passes over the name-resolution
//! errors, which reach no emitter's context, and [`MessageCx`] serves the post-processing of one
//! diagnostic, whose passes it lists in order. This module imports the emitter, never the reverse.

mod after_expansion;
mod check_entry;
mod crate_facts;
mod fact_cx;
mod human_emitter;
mod install;
mod json_emitter;
mod memory;
mod message_cx;
mod resolver;
mod wiring;

pub use after_expansion::run_after_expansion;
pub use check_entry::*;
pub use crate_facts::*;
pub use fact_cx::*;
pub use human_emitter::*;
pub use install::install;
pub use json_emitter::*;
pub use memory::*;
pub use message_cx::*;
pub use resolver::*;
pub use wiring::*;
