//! What the decision on a rejected derive asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cgp::prelude::*;

/// An enum of the program, over the context's types.
#[cgp_module(HasLocalEnumType)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub mod local_enum_types {
    use super::{HasDefIdType, HasSpanType};

    /// An enum that the crate being compiled declares.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LocalEnum {
        /// The enum.
        pub enum_did: DefId,
        /// The place of each variant's name, in the order of the declaration. When a macro takes
        /// the name as an argument, it is the place of the whole variant in the macro.
        pub variant_names: Vec<Span>,
    }
}

/// Listing the enums of the program.
#[cgp_component(LocalEnumLister)]
#[use_type(HasLocalEnumType.LocalEnum)]
pub trait CanListLocalEnums {
    /// Every enum that the crate being compiled declares, one inside a function included, in the
    /// order of the source. A macro of the program can write the variants of several enums at one
    /// place.
    fn local_enums(&self) -> Vec<LocalEnum>;
}
