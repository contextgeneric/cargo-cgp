//! Deciding which mistake in the generic parameters of an entry an error is about, and reading from
//! the compiler what the decisions ask.

mod default_impl_decision;
mod entry_facts;
mod entry_parameters_decision;
mod loop_key_decision;
mod readers;
mod unbound_params;
mod written_key;

pub use default_impl_decision::*;
pub use entry_facts::*;
pub use entry_parameters_decision::*;
pub use loop_key_decision::*;
pub use readers::*;
pub use unbound_params::*;
pub use written_key::*;
