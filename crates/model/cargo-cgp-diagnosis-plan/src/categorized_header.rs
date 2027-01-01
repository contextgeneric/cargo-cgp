//! The headline a resolved failure's class calls for: its type-mismatch or bound-text decision.

use cargo_cgp_bound_text::{has_object_lifetime, is_bound_of_erased};
use cargo_cgp_bounds::Bound;
use cargo_cgp_cause::CanDescribeCause;
use cargo_cgp_item_names::{CAN_USE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT, NIL_TYPE, VOID_TYPE};
use cargo_cgp_leaf::{Leaf, Resolved, ResolvedClass};
use cargo_cgp_plan::DiagKind;
use cargo_cgp_rewrite::RewriteTraitBound;
use cargo_cgp_signals::{ParsedTraitBound, parse_trait_bound, required_impl_in_text};
use cgp::prelude::*;

use crate::code::{ABSTRACT_TYPE_BOUND, ABSTRACT_TYPE_MISMATCH, FIELD_TYPE_MISMATCH};
use crate::failure_class::{CanWordFailureClass, ConsumerHeader};
use crate::mismatch_leaf::{assoc_mismatch_leaf, mismatch_leaf, variant_mismatch_leaf};

/// What [`CategorizedHeader::categorized_header`] decided: the main message to show, and the leaf
/// it states.
pub struct Header {
    /// The rewritten main message, or `None` to keep rustc's own.
    pub text: Option<String>,
    /// The leaf whose `root cause:` lead the note drops: one that the rewritten message states in
    /// full, or one that rustc's own message goes below ([`bound_above_headline`]).
    pub states_leaf: Option<Leaf>,
    /// The headline the text rewrite gives rustc's own message, when it is a different class
    /// sentence a declined re-report of the same failure would carry.
    pub declined: Option<String>,
}

impl Header {
    /// A header that keeps rustc's own main message, stating no leaf of its own.
    fn keep() -> Self {
        Header {
            text: None,
            states_leaf: None,
            declined: None,
        }
    }

    /// A header that keeps rustc's own main message, which says what `leaf` lacks.
    fn keep_below(leaf: &Leaf) -> Self {
        Header {
            states_leaf: Some(leaf.clone()),
            ..Header::keep()
        }
    }

    /// A rewritten header worded from something other than a single leaf (a consumer trait, a
    /// provider bound), so no lead is redundant.
    fn rewritten(text: String) -> Self {
        Header {
            text: Some(text),
            states_leaf: None,
            declined: None,
        }
    }
}

/// The class headline for a resolved failure, coded `[CGP-Exxx]`, or `None` when the original main
/// message is not an identified CGP error class and must be kept (an ordinary bound such as
/// `f64: Eq` the solver already descended to). A projection mismatch ([`DiagKind::TypeMismatch`])
/// is the `[CGP-E004]` field class when the resolver traced it to a field, through a `HasField`
/// projection or an owned read's `ValueGetter` projection. Any other associated type gives the
/// `[CGP-E005]` abstract-type class. An unmet bound of an abstract type that is the only cause
/// gives the `[CGP-E006]` class. Each is worded as its cause and reported as the leaf it states, so
/// its note drops the now redundant lead. Every other class is worded from the typed resolution,
/// whose anchor decides it: the provider class for a `#[check_providers]` entry or a provider's own
/// method called directly, the consumer class for a CGP consumer trait, and the plain-trait class
/// for any other trait, whatever bound rustc's own headline stopped on.
#[cgp_fn]
#[uses(TypeMismatchHeader, TypeBoundHeader, BoundTextHeader, ConsumerHeader)]
pub fn categorized_header(
    &self,
    kind: DiagKind,
    main_message: Option<&str>,
    notes: &[&str],
    resolved: &Resolved,
) -> Header {
    if kind == DiagKind::TypeMismatch
        && let Some(header) = self.type_mismatch_header(resolved)
    {
        return header;
    }
    if resolved.consumers.is_empty() {
        return Header::keep();
    }
    // A mismatch-coded (`E0271`) failure that the resolver traced to a *non*-mismatch cause (a
    // missing field or wiring reached through an opaque-future or associated-type projection, as a
    // manual `Send`-recovery wrapper's forwarding `async fn` produces), is a consequence of the
    // consumer failing, not a type mismatch. Its rustc message (`type mismatch resolving …`) is
    // opaque, so name the consumer trait that could not be implemented instead.
    if kind == DiagKind::TypeMismatch {
        return Header::rewritten(self.consumer_header(resolved));
    }
    // rustc's message can have any form here, since a trait such as `Debug` words its own, so the
    // cause decides before the text is read.
    if kind == DiagKind::Check
        && let Some(header) = self.type_bound_header(resolved)
    {
        return header;
    }
    if let Some(text) = main_message
        && let Some(parsed) = parse_trait_bound(text)
    {
        return self.bound_text_header(resolved, text, &parsed, notes);
    }
    // A failure recovered at the use site reports the consumer trait the *call* needs.
    if kind == DiagKind::MethodNotFound {
        return Header::rewritten(self.consumer_header(resolved));
    }
    Header::keep()
}

/// The headline of a projection mismatch stated by its own leaf, or `None` when the resolver traced
/// it to another cause.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>, CanWordFailureClass<ResolvedClass>)]
pub fn type_mismatch_header(&self, resolved: &Resolved) -> Option<Header> {
    // A projection mismatch (`E0271`) the resolver traced to a failing associated type is its own
    // class, worded from the mismatch leaf rather than from the consumer trait: the `[CGP-E004]`
    // field form for a `HasField` value, the `[CGP-E005]` abstract-type form for any other. The
    // field form is tried first, since a `HasField` value type is the more specific classification.
    if let Some(leaf) = mismatch_leaf(resolved) {
        return Some(Header {
            text: Some(format!(
                "[{FIELD_TYPE_MISMATCH}] {}",
                self.describe_cause(leaf)
            )),
            states_leaf: Some(leaf.clone()),
            declined: None,
        });
    }
    if let Some(leaf) = assoc_mismatch_leaf(resolved) {
        return Some(Header {
            text: Some(format!(
                "[{ABSTRACT_TYPE_MISMATCH}] {}",
                self.describe_cause(leaf)
            )),
            states_leaf: Some(leaf.clone()),
            declined: None,
        });
    }
    // A variant payload of the wrong type is an extensible-data cause, not a class of its own:
    // the block keeps its anchor's class code and states the mismatch, as the two classes
    // above do.
    if let Some(leaf) = variant_mismatch_leaf(resolved) {
        return Some(Header {
            text: Some(format!(
                "[{}] {}",
                self.class_code(&resolved.class),
                self.describe_cause(leaf)
            )),
            states_leaf: Some(leaf.clone()),
            declined: None,
        });
    }
    None
}

/// The headline of a failure where a type misses a bound of the abstract type that it is bound to.
/// `None` when no cause is such a bound.
///
/// The bound is the headline only as the sole cause. Beside another cause, such as a second bound
/// of the same type, the headline is that of the failing trait, since rustc's message is about one
/// cause alone.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>, ConsumerHeader)]
pub fn type_bound_header(&self, resolved: &Resolved) -> Option<Header> {
    let mut leaves = resolved.causes.iter().map(|cause| &cause.leaf);
    let leaf = leaves.find(|leaf| matches!(leaf, Leaf::AbstractTypeBound(_)))?;
    if resolved.causes.len() > 1 {
        return Some(Header::rewritten(self.consumer_header(resolved)));
    }
    Some(Header {
        text: Some(format!(
            "[{ABSTRACT_TYPE_BOUND}] {}",
            self.describe_cause(leaf)
        )),
        states_leaf: Some(leaf.clone()),
        declined: None,
    })
}

/// The headline of a failure whose main message `text` is the trait bound `parsed`, with the
/// texts of rustc's `notes` below it.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>, RewriteTraitBound, ConsumerHeader)]
pub fn bound_text_header(
    &self,
    resolved: &Resolved,
    text: &str,
    parsed: &ParsedTraitBound<'_>,
    notes: &[&str],
) -> Header {
    if parsed.trait_name == CAN_USE_COMPONENT_TRAIT {
        return Header::rewritten(self.consumer_header(resolved));
    }
    // The class follows the anchor, never the provider rustc's bound happened to stop on:
    // that may be dispatch plumbing, a `RedirectLookup`, or a provider deep in the chain,
    // none of which the programmer asserted on. Only a `#[check_providers]` entry or a call
    // to a provider's own method, whose anchor records its provider, is the provider class.
    // The provider form the text rewrite gives rustc's own headline is kept as a second
    // key, since a declined re-report of the same failure is worded with it.
    if parsed.trait_name == IS_PROVIDER_FOR_TRAIT {
        return Header {
            declined: self.rewrite_trait_bound(text),
            ..Header::rewritten(self.consumer_header(resolved))
        };
    }
    // rustc opened the diagnostic on a bound that restates a genuine recovered leaf: an
    // ordinary bound such as `f64: Eq` the solver descended to *is* the root cause, so
    // keep rustc's header, which already names that cause. (The matching note then drops
    // its `root cause:` lead so it does not repeat the header.) Where rustc writes what the
    // program does not (`Nil` for CGP's empty list, or the `'static` of a trait object), the
    // header takes the leaf's wording in rustc's sentence instead.
    if let Some(leaf) = bound_leaf(resolved, parsed.bound) {
        return match leaf {
            Leaf::Bound(Bound { summary, .. })
                if as_rustc_prints(summary) != *summary || has_object_lifetime(parsed.bound) =>
            {
                Header {
                    text: Some(self.describe_cause(leaf)),
                    states_leaf: Some(leaf.clone()),
                    declined: None,
                }
            }
            _ => Header::keep(),
        };
    }
    // rustc went on through an impl at which the walk ends: its headline is what the recovered
    // leaf lacks, such as `Cents: From<Dollars>` for `Dollars: Into<Cents>`.
    if let Some(leaf) = bound_above_headline(resolved, notes) {
        return Header::keep_below(leaf);
    }
    // The main message is a trait bound, but not a recognized CGP wiring bound, not a recovered
    // leaf, and not below one: rustc descended to a mid-chain *symptom* (a getter bound on a
    // request, say, whose real cause is a missing wiring one level down). Naming the
    // consumer trait the context fails to implement is truer than leaking that symptom
    // bound as the headline.
    Header::rewritten(self.consumer_header(resolved))
}

/// The recovered [`Leaf::Bound`] root cause that `bound` states, if any: `bound` is the whole
/// `Self: Trait<…>` restatement rustc's main message opened with. When there is one, rustc's header
/// already names the genuine root cause; when there is none, the header is a mid-chain symptom the
/// solver stopped on. The two printings differ in these ways, which the comparison leaves out:
///
/// - The leaf writes a CGP empty list as `Product![]` or `Sum![]` where rustc prints `Nil` or
///   `Void`.
/// - The leaf has none of the lifetimes, which the walk erased.
/// - A trait with a message of its own can name itself there by a path, as `serde`'s do.
pub fn bound_leaf<'a>(resolved: &'a Resolved, bound: &str) -> Option<&'a Leaf> {
    let states = |leaf: &Leaf| {
        matches!(leaf, Leaf::Bound(Bound { summary, .. })
            if is_bound_of_erased(bound, &as_rustc_prints(summary)))
    };
    let mut leaves = resolved.causes.iter().map(|cause| &cause.leaf);
    leaves.find(|leaf| states(leaf))
}

/// The recovered [`Leaf::Bound`] that rustc's headline lies below, if any: the only cause, when one
/// of rustc's `notes` says that it is ``required for `X` to implement `Y` ``. Each such note leads
/// from the headline one requirement up, so the headline is then what the leaf itself needs.
///
/// With several causes, the headline is about one of them alone, so none is returned.
pub fn bound_above_headline<'a>(resolved: &'a Resolved, notes: &[&str]) -> Option<&'a Leaf> {
    let [cause] = &resolved.causes[..] else {
        return None;
    };
    let Leaf::Bound(Bound { summary, .. }) = &cause.leaf else {
        return None;
    };
    let erased = as_rustc_prints(summary);
    let mut impls = notes.iter().filter_map(|note| required_impl_in_text(note));
    impls
        .any(|(ty, trait_path)| is_bound_of_erased(&format!("{ty}: {trait_path}"), &erased))
        .then_some(&cause.leaf)
}

/// A bound as rustc prints it: the leaf's `Product![]` and `Sum![]` back to `Nil` and `Void`.
pub fn as_rustc_prints(summary: &str) -> String {
    summary
        .replace("Product![]", NIL_TYPE)
        .replace("Sum![]", VOID_TYPE)
}
