#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_errors;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod after_expansion;
mod check_entry;
mod crate_facts;
mod fact_cx;
mod human_emitter;
mod install;
mod json_emitter;
mod memory;
mod message_cx;
mod wiring;

pub use after_expansion::run_after_expansion;
pub use human_emitter::HumanCgpEmitter;
pub use install::install;
pub use json_emitter::JsonCgpEmitter;
pub use message_cx::{BuildMessageCx, MessageCx};
pub use wiring::SharedEmitterComponents;
