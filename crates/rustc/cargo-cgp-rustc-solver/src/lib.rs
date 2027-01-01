#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod holds;
mod impl_choice;
mod impl_match;
mod impl_subject;
mod open_entries;
mod projected_type;
mod projection_mismatch;
mod types_beside_error;
mod unknowns;
mod where_obligations;
mod written_order;

pub use holds::{
    AskSolver, AskSolverForOverflow, AskSolverUnder, holds, holds_in, holds_under,
    may_hold_for_some_unknown, overflows,
};
pub use impl_choice::{header_unifies, matched_impl, most_special_impl};
pub use impl_match::{
    SkipObligationBinder, fresh_impl_ref, has_instance, impl_accepts, match_impl,
    written_order_clauses,
};
pub use impl_subject::ReadImplSubject;
pub use open_entries::delegate_beside_error;
pub use projected_type::{NormalizeProjection, normalized_under, projected_type};
pub use projection_mismatch::{CheckProjectionsOfImpl, projection_mismatch, unmet_projection};
pub use unknowns::{resolve_fixed_projections, unknowns_to_placeholders};
pub use where_obligations::{MatchImplHeader, impl_where_obligations, read_where_clause};
pub use written_order::written_order;
