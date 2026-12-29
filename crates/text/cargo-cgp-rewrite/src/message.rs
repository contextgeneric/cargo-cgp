//! Rewriting CGP wiring messages to name the traits behind a component marker.
//!
//! [`RewriteMessage::rewrite_message`] is the entry point; it dispatches to the note-form rewrite
//! ([`RewriteRequiredFor`]) and the header rewrite ([`RewriteTraitBound`]), which look the names up
//! in the map that the context holds in its field `names`. See
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/text-rewrite.md`.

use cargo_cgp_item_names::{CAN_USE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_macro_names::is_reserved_name;
use cargo_cgp_signals::parse_trait_bound;
use cargo_cgp_syntax::{last_segment, split_generics, split_top_level};
use cgp::prelude::*;

use crate::code::PROVIDER_TRAIT_UNIMPLEMENTED;
use crate::names::ComponentNameMap;

/// Rewrite one diagnostic message into its trait-named form, or return `None` to leave it
/// unchanged. This is the entry point the emitter drives over every message; it tries each
/// recognized CGP wiring form: the obligation-chain notes ([`RewriteRequiredFor`]) and the
/// primary `the trait bound … is not satisfied` header ([`RewriteTraitBound`]). The
/// `overflow evaluating the requirement …` header has an entry point of its own in
/// `cargo-cgp-wiring-overflow`, since its wording depends on why the lookup never resolves.
#[cgp_fn]
#[uses(RewriteRequiredFor, RewriteTraitBound)]
pub fn rewrite_message(&self, message: &str) -> Option<String> {
    self.rewrite_required_for(message)
        .or_else(|| self.rewrite_trait_bound(message))
}

/// Rewrite one `required for … to implement …` obligation-chain note into its trait-named
/// form, or return `None` to leave the message untouched.
///
/// Returns `None` for any message that is not one of the two recognized note forms, and for a
/// recognized form whose component marker the context's name map lacks, so a message is only ever
/// rewritten when the replacement names are known. A type is called a context only when it is
/// one: a generated parameter such as `__Context__` stands for every context a provider is generic
/// over, so the provider form leaves its context out and the consumer form names it plainly.
#[cgp_fn]
pub fn rewrite_required_for(
    &self,
    #[implicit] names: &ComponentNameMap,
    message: &str,
) -> Option<String> {
    let rest = message.strip_prefix("required for `")?;
    let (subject, rest) = rest.split_once("` to implement `")?;
    let trait_ref = rest.strip_suffix('`')?;

    let (path, args_str) = split_generics(trait_ref)?;
    let args = split_top_level(args_str);

    match last_segment(path) {
        IS_PROVIDER_FOR_TRAIT => {
            // `IsProviderFor<Component, Context, Params?>`: the provider (`subject`)
            // implements the provider trait behind `Component` for `Context`.
            let component = args.first()?.trim();
            let context = args.get(1)?.trim();
            let entry = names.get(component)?;
            if is_reserved_name(context) {
                return Some(format!(
                    "required for the provider `{subject}` to implement the provider trait `{}`",
                    entry.provider
                ));
            }
            Some(format!(
                "required for the provider `{subject}` to implement the provider trait `{}` for the context `{context}`",
                entry.provider
            ))
        }
        CAN_USE_COMPONENT_TRAIT => {
            // `CanUseComponent<Component, Params?>`: the context (`subject`) implements
            // the consumer trait behind `Component`.
            let component = args.first()?.trim();
            let entry = names.get(component)?;
            let subject = if is_reserved_name(subject) {
                format!("`{subject}`")
            } else {
                format!("the context `{subject}`")
            };
            Some(format!(
                "required for {subject} to implement the consumer trait `{}`",
                entry.consumer
            ))
        }
        _ => None,
    }
}

/// Rewrite the primary "the trait bound `…` is not satisfied" header a provider check failure
/// opens with, a `Self: IsProviderFor<Marker, Context, Params?>` bound, stamping it with
/// [`PROVIDER_TRAIT_UNIMPLEMENTED`]: the provider fails to implement the provider trait behind the
/// marker for the context. Return `None` to leave any other header unchanged; a check's
/// `CanUseComponent` header is the typed resolver's to word.
///
/// A generic component carries its extra parameters after the context, grouped in a tuple when
/// there is more than one; those parameters are reattached to the named trait so the rewritten
/// message stays accurate: `IsProviderFor<C, Ctx, f64>` names `ProviderTrait<f64>`, and
/// `IsProviderFor<C, Ctx, (u32, u64)>` names `ProviderTrait<u32, u64>`. As with
/// [`RewriteRequiredFor`], a header whose marker the name map lacks is left unchanged.
#[cgp_fn]
pub fn rewrite_trait_bound(
    &self,
    #[implicit] names: &ComponentNameMap,
    message: &str,
) -> Option<String> {
    let parsed = parse_trait_bound(message)?;
    let subject = parsed.subject;
    let tail = parsed.tail;
    let args = split_top_level(parsed.args);

    match parsed.trait_name {
        IS_PROVIDER_FOR_TRAIT if args.len() >= 2 => {
            // `IsProviderFor<Marker, Context, Params?>`: the context is named in prose, and
            // the provider trait's generics are the component's extra parameters.
            let component = args[0].trim();
            let entry = names.get(component)?;
            let context = args[1].trim();
            let generics = render_trait_generics(&[], &args[2..], entry.params);
            Some(format!(
                "[{PROVIDER_TRAIT_UNIMPLEMENTED}] the provider trait `{}{generics}` with context `{context}` is not implemented for provider `{subject}`{tail}",
                entry.provider
            ))
        }
        _ => None,
    }
}

/// Render a trait's generic-argument list from a `leading` run (the provider's context, or
/// nothing for a consumer) followed by a component's extra parameters, and return it as
/// `<a, b, c>`, or the empty string when there are no arguments at all.
///
/// The extra parameters arrive as CGP groups them in `IsProviderFor`/`CanUseComponent`: a
/// single parameter appears bare, and two or more are wrapped in a tuple, which is unwrapped
/// here so the reattached list matches how the trait was written. `arity` is the component's
/// parameter count: a component with exactly one parameter keeps it whole, even when that
/// parameter is itself a tuple.
pub fn render_trait_generics(leading: &[&str], params: &[&str], arity: usize) -> String {
    let mut generics: Vec<&str> = leading.to_vec();
    match params {
        [] => {}
        [single] if arity == 1 => generics.push(single.trim()),
        [grouped] => match grouped
            .trim()
            .strip_prefix('(')
            .and_then(|inner| inner.strip_suffix(')'))
        {
            Some(inner) => generics.extend(
                split_top_level(inner)
                    .into_iter()
                    .map(str::trim)
                    .filter(|param| !param.is_empty()),
            ),
            None => generics.push(grouped.trim()),
        },
        many => generics.extend(many.iter().map(|param| param.trim())),
    }

    if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    }
}
