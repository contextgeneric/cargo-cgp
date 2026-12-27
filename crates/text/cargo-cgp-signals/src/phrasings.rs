//! The phrasings that route the emitter's decisions.
//!
//! Each is a *signal*, not a classification: a positive match only makes a diagnostic a candidate,
//! and the typed resolver, or the span checks around a cascade, still verifies the real condition
//! before anything is rewritten or dropped.

use cargo_cgp_item_names::{CAN_USE_COMPONENT_TRAIT, HAS_FIELD_TRAIT, IS_PROVIDER_FOR_TRAIT};

/// Whether a message mentions a CGP wiring trait: the cheap pre-filter that makes a diagnostic a
/// typed-resolution candidate even when its rustc code alone would not. `HasField` catches a
/// use-site failure (a consumer-method `E0599`), whose text names the missing leaf but not
/// `CanUseComponent`/`IsProviderFor`.
pub fn mentions_wiring_text(text: &str) -> bool {
    [
        CAN_USE_COMPONENT_TRAIT,
        IS_PROVIDER_FOR_TRAIT,
        HAS_FIELD_TRAIT,
    ]
    .iter()
    .any(|name| text.contains(name))
}

/// Whether a main message is the method-bounds `E0599` shape, "the method `…` exists … but its
/// trait bounds were not satisfied". It and the method probe's "no method named" are the `E0599`
/// forms the typed resolver may run on. A *resolution*-class `E0599` (`no variant named …`) is
/// emitted mid-`clauses_of`, where running the solver re-enters the diagnostic context and aborts
/// the compiler, so the resolver must never run on one (see
/// `cgp-knowledge-base/cargo-cgp/implementation/panic-hazards.md`).
pub fn is_method_bounds_text(text: &str) -> bool {
    text.contains("trait bounds were not satisfied")
}

/// Whether a main message is the plain form of the method probe's "no method named `…` found for …
/// in the current scope". rustc writes this form over its usual, translatable message, and also
/// over that of the method-bounds shape, when it lists more than one trait that declares an item of
/// the name. A component gives two, its consumer trait and its provider trait, where the provider
/// trait is not in scope. A *resolution*-class `E0599` ("no variant named …", "no associated item
/// named …") is not one of them.
pub fn is_no_method_text(text: &str) -> bool {
    text.starts_with("no method named `") && text.ends_with(" in the current scope")
}

/// Whether a message is rustc's "item on an unbounded type parameter" `E0599` help: "items from
/// traits can only be used if the type parameter is bounded by the trait". This is the failure a
/// higher-order provider hits when it calls an inner provider it never imported with
/// `#[use_provider]`: the inner parameter carries no provider-trait bound, so the
/// associated-function call cannot resolve. The `E0599`'s main message is a Fluent (non-`Str`)
/// message, so this signal keys on the help, which *is* a plain string. It is distinctive to this
/// shape, reported during typeck of the calling body, where the queries the decision forces are
/// already cached, and absent from the resolution-class `E0599` emitted mid-`clauses_of` (where
/// running those queries would re-enter the diagnostic context and abort the compiler).
pub fn is_unbounded_type_param_item_text(text: &str) -> bool {
    text.contains("the type parameter is bounded by the trait")
}

/// Whether a message is part of rustc's method-probe advice on a CGP consumer-method failure: the
/// "this is an associated function, not a method" caret label, the "found the following
/// associated functions …" note (with its "the candidate is defined in …" follow-up), and the
/// "use associated function syntax instead" suggestion. All are artifacts of CGP's `self`-less
/// provider methods: the probe sees the provider trait's associated fn and concludes the *call
/// syntax* is wrong, when the real fault is an unmet wiring bound the same diagnostic already
/// names. The emitter drops messages matching this on a method-bounds `E0599` that mentions a CGP
/// wiring trait, so the misleading advice never outranks the real cause, and keeps rustc's other
/// suggestions.
pub fn is_method_probe_advice_text(text: &str) -> bool {
    text.contains("this is an associated function, not a method")
        || text.starts_with("found the following associated functions")
        || text.starts_with("the candidate is defined in")
        || text.starts_with("the candidates are defined in")
        || is_associated_syntax_advice_text(text)
}

/// Whether a message is rustc's suggestion to call a function of the method's name through the
/// type of the value, `String::greet()`, in place of `text.greet()`. It is right for a function
/// without a receiver, and wrong for a provider trait's where the call leaves out the context.
pub fn is_associated_syntax_advice_text(text: &str) -> bool {
    text.starts_with("use associated function syntax instead")
}

/// Whether a main message is a `?`-operator error: the `Try`/`FromResidual` shape rustc emits
/// when `expr?` is applied to a value whose type it could not resolve because an earlier trait
/// bound on that same expression failed. Both `Try` shapes share rustc's stable "the `?` operator
/// can only be …" wording. On its own this is not enough to suppress: a genuine `?` misuse reads
/// the same, so the emitter pairs it with a span check: the cascade is dropped only when it sits
/// on an expression where a CGP wiring failure was already reported.
pub fn is_question_mark_cascade_text(text: &str) -> bool {
    text.contains("`?` operator")
}
