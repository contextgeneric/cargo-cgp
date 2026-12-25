//! What the front end does outside its own process, each kind behind a component, so that a context
//! chooses how it is done. The providers here do it through the operating system.

mod process;

pub use process::*;
