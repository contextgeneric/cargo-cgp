//! What the front end does outside its own process, each kind behind a component, so that a context
//! chooses how it is done. The providers here do it through the operating system.

mod environment;
mod files;
mod index;
mod own_path;
mod process;
mod terminal;

pub use environment::*;
pub use files::*;
pub use index::*;
pub use own_path::*;
pub use process::*;
pub use terminal::*;
