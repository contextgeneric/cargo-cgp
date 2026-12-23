//! Text signals: the stable rustc phrasings the emitter routes decisions on.
//!
//! The emitter must decide, from a diagnostic's rendered messages alone, whether to attempt a
//! transform at all; these predicates hold the rustc wordings those decisions key on, so each is
//! documented and unit-tested. Each serves one stage or pass, and the wordings that the edits of a
//! diagnostic or more than one stage read are in `cargo-cgp-signals`. The readers that take a name
//! out of a message live here too. They are *signals*, not classifications: a positive match only
//! makes a diagnostic a candidate, and the typed resolver (or the span checks around a cascade)
//! still verifies the real condition before anything is rewritten or dropped.

use cargo_cgp_item_names::{LOG_VALUE_TRAIT, RAISE_TRAITS};

/// Whether a message is an unmet `Copy` bound's `E0277`, as "the trait bound `String: Copy` is not
/// satisfied". A getter macro's `copy_value` call fails with this message, so the getter stage
/// walks the crate's bodies only for such a diagnostic.
pub fn is_copy_bound_text(text: &str) -> bool {
    text.starts_with("the trait bound `") && text.ends_with(": Copy` is not satisfied")
}

/// Whether a message is the `E0277` of a `?` whose error has no `From` conversion into the
/// function's error type, as "`?` couldn't convert the error to `<__Context__ as
/// HasErrorType>::Error`". Its body-mistake stage then looks for the `?` at the caret.
pub fn is_question_mark_conversion_text(text: &str) -> bool {
    text.starts_with("`?` couldn't convert the error to ")
}

/// Whether a message is the `E0277` of a raise trait bound whose source type is still unknown, as
/// "the trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied", which an untyped
/// `.raise_error()` without a declared source gives. Its body-mistake stage then looks for the
/// call at the caret.
pub fn is_untyped_raise_bound_text(text: &str) -> bool {
    text.starts_with("the trait bound `")
        && text.ends_with("` is not satisfied")
        && RAISE_TRAITS
            .iter()
            .any(|name| text.contains(&format!("{name}<_>`")))
}

/// Whether a message is the `E0277` of an unmet `LogValue` bound, as "the trait bound `User:
/// LogValue` is not satisfied", which a log field of another type gives, or "… is not satisfied in
/// `User`" for a field held by value. Its body-mistake stage then looks for the log call at the
/// caret.
pub fn is_log_value_bound_text(text: &str) -> bool {
    text.starts_with("the trait bound `")
        && (text.ends_with(&format!("{LOG_VALUE_TRAIT}` is not satisfied"))
            || text.contains(&format!("{LOG_VALUE_TRAIT}` is not satisfied in `")))
}

/// Whether a message is rustc's "you might be missing a type parameter" suggestion, which an
/// unresolved name gets when it could be a generic parameter of the item around it. A wiring
/// entry's key or value is the argument of a generated impl, which has no generics to add the name
/// to, so on a type written in an entry's `@`-path the suggestion is wrong.
pub fn is_missing_type_parameter_help_text(text: &str) -> bool {
    text.starts_with("you might be missing a type parameter")
}

/// Whether a main message is the orphan-rule `E0210` naming a CGP machinery type parameter: "type
/// parameter `__Components__` must be used as an argument to some local type". The
/// double-underscore parameter (`__Components__` from a `#[default_impl]`/`#[prefix]` registration,
/// `__Table__` from a `cgp_namespace!` re-open) is a reserved identifier the CGP macros emit, so
/// its presence in this coherence error is the cheap pre-filter that makes the diagnostic a
/// namespace-orphan candidate. It is a *signal*, not a classification: the typed classifier still
/// confirms a foreign namespace trait is implemented for a foreign key before anything is
/// rewritten.
pub fn mentions_orphan_param_text(text: &str) -> bool {
    text.contains("must be used as an argument to some local type") && text.contains("`__")
}

/// Whether a main message is `#[derive(CgpData)]`'s rejection of a variant with named fields or
/// several unnamed fields: "the variant `Rect` holds named fields, but a variant holds one unnamed
/// field or none; …". It routes the derive's error to the record of rejected variants; the driver
/// still confirms the variant's shape and the enum's missing `HasFields` before a follow-on error
/// is dropped.
pub fn is_rejected_variant_text(text: &str) -> bool {
    text.contains("but a variant holds one unnamed field or none")
}

/// Whether a `help` is rustc's advice to raise the recursion limit, which an `E0275` overflow
/// carries. A wiring lookup that never resolves is not fixed by a higher limit, so the emitter
/// drops it from a rewritten wiring overflow.
pub fn is_recursion_limit_help_text(text: &str) -> bool {
    text.contains("consider increasing the recursion limit")
}

/// The type and the module an `E0425` ``cannot find type `Name` in module `path` `` message names,
/// the form rustc gives a qualified path whose module lacks the type, or `None` for any other
/// message.
pub fn unresolved_type_in_module(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("cannot find type `")?
        .strip_suffix('`')?
        .split_once("` in module `")
}

/// The associated type and the trait an `E0576`
/// ``cannot find associated type `Name` in trait `Trait` `` message names, or `None` for any other
/// message.
pub fn unresolved_assoc_type(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("cannot find associated type `")?
        .strip_suffix('`')?
        .split_once("` in trait `")
}
