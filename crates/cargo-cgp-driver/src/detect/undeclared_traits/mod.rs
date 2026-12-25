//! The decisions on an undeclared trait and on an inner provider that is not imported, with the
//! facts that they ask of the compiler.

mod call_facts;
mod missing_use_provider_decision;
mod undeclared_trait_decision;

pub use call_facts::*;
pub use missing_use_provider_decision::*;
pub use undeclared_trait_decision::*;
