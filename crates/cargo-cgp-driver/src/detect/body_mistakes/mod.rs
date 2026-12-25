//! The decisions on a mistake in a body that handles errors or logs, and what they ask of the
//! compiler.

mod body_site;
mod error_call_decision;
mod error_facts;
mod log_facts;
mod log_field_decision;
mod question_mark_decision;
mod written_alias;

pub use body_site::*;
pub use error_call_decision::*;
pub use error_facts::*;
pub use log_facts::*;
pub use log_field_decision::*;
pub use question_mark_decision::*;
pub use written_alias::*;
