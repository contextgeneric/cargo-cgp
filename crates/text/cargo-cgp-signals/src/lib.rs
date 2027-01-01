#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod names;
mod phrasings;
mod trait_bound;

pub use names::{
    behind_pointers, candidate_trait_in_text, conflicting_trait_in_text, conflicting_type_in_text,
    names_component, overflow_requirement_in_text, own_name_of_trait, required_trait,
    required_trait_name, required_trait_path, required_type, subject_and_trait,
    unresolved_type_in_text,
};
pub use phrasings::{
    is_associated_syntax_advice_text, is_method_bounds_text, is_method_probe_advice_text,
    is_no_method_text, is_question_mark_cascade_text, is_unbounded_type_param_item_text,
    mentions_wiring_text,
};
pub use trait_bound::{
    ParsedTraitBound, parse_trait_bound, required_impl_in_text, unmet_bound_in_text,
};
