//! What the decision on a rejected derive asks of the compiler.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

/// An enum of the program, over the context's types.
#[cgp_module(HasLocalEnumType)]
#[use_type(HasSpanType.Span)]
pub mod local_enum_types {
    use super::HasSpanType;

    /// An enum that the crate being compiled declares.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LocalEnum {
        /// The enum as the compiler's own messages write its type, by its shortest path and
        /// without generic arguments, such as `Shape`, or `shapes::Shape` where another type has
        /// the name. Two enums in blocks of one function have one path.
        pub path: String,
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
    ///
    /// Precondition: the compiler is at an error that names a type, so it has worked out the
    /// shortest paths.
    fn local_enums(&self) -> Vec<LocalEnum>;
}
