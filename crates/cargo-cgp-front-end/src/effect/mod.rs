//! What the front end asks of the operating system, each kind behind a component, so that a context
//! chooses who answers. The providers here ask the operating system itself.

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
