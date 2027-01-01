#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_errors;
extern crate rustc_span;

mod attribute_splice;
mod children;
mod readers;
mod reshape;
mod spans;
mod text;

pub use attribute_splice::drop_attribute_splices;
pub use children::{
    bound_candidate_lists, drop_associated_syntax_advice, push_suggestion, retain_substitutions,
    retain_suggestions, strip_method_probe_advice, subdiag,
};
pub use readers::{
    adds_no_child_text, adds_no_help_text, child_texts, diag_kind, diag_mentions, diagnostic_texts,
    is_no_matching_item, is_question_mark_cascade, main_message_text, mentions_wiring,
    message_signature, primary_labels,
};
pub use reshape::apply_reshape;
pub use spans::{diagnostic_spans, merged_span};
pub use text::{PostprocessDiag, PostprocessMultispan, rewrite_messages};
