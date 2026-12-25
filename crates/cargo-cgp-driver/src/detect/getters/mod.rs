//! The decision on a getter's owned return, and what it asks of the compiler.

mod copy_facts;
mod getter_copy_decision;

pub use copy_facts::*;
pub use getter_copy_decision::*;
