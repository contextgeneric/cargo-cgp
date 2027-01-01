//! The names that do not resolve, and what the plan does with the error on each.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{HasReshapeType, Suggestion, UnprovableRequirement};
use cgp::prelude::*;

use crate::UnresolvedWiringName;

/// A name that does not resolve, and what to do with the error on it, over the context's types.
#[cgp_module(HasNamesPlanType)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion})]
pub mod names_plan_types {
    use super::{
        Claim, HasReshapeType, HasSpanType, Suggestion, UnprovableRequirement, UnresolvedWiringName,
    };

    /// One name-resolution `E0425` "cannot find type `name`".
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UnresolvedNameCandidate {
        /// The diagnostic's primary span, the name as written.
        pub span: Span,
        /// The name rustc cannot find.
        pub name: String,
        /// The module that rustc says lacks it, for a qualified path.
        pub module: Option<String>,
    }

    /// How to reword a diagnostic about a name that does not resolve.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum NameAction {
        /// Reword it into the coded form of this mistake.
        Reword(UnresolvedWiringName),
        /// Reword it into the coded form of this mistake, with its help given as a fix: the import
        /// of a component not in scope, or the similar name of one that is.
        Fix(UnresolvedWiringName, Suggestion),
        /// Reword only its header into the coded form of this mistake, keeping the compiler's own
        /// notes and suggestions, which are right for the mistake except for a type parameter to
        /// add.
        RewordHeader(UnresolvedWiringName),
    }

    /// The action that rewords a diagnostic into `mistake`, with `fix` in place of its help, or
    /// with its help when there is no fix.
    pub fn new_name_action(mistake: UnresolvedWiringName, fix: Option<Suggestion>) -> NameAction {
        match fix {
            Some(fix) => NameAction::Fix(mistake, fix),
            None => NameAction::Reword(mistake),
        }
    }

    /// What to do with the name-resolution diagnostics of the wiring entries, and the overflows to
    /// expect from them.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UnresolvedNamesPlan {
        /// The action for each diagnostic, in the order given. A `Claim::Drop` is a repeat of a
        /// diagnostic at the same span, or the consequence of another's mistake.
        pub actions: Vec<Option<Claim<NameAction>>>,
        /// The requirements (`Person: CanGreet`) that a wiring entry leaves unprovable when its key
        /// or its value does not resolve. A later `E0275` overflow on one is that entry's
        /// consequence, unless the walk of the wiring explains it.
        pub overflow_requirements: Vec<UnprovableRequirement>,
    }
}
