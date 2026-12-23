//! The provider that gives the helps of each cause that calls for one, and the headline it shares.

use cgp::prelude::*;

use crate::diagnosis::cause::{CauseHelper, CauseHelperComponent};
use crate::diagnosis::leaf::{
    Adapter, AssocTypeMismatch, Bound, BoundHint, CopiedFieldFix, CopiedFieldNotCopy,
    CoreProviderHint, DataTraitUnimplemented, DispatchMismatchOwner, ErrorKindFix, ErrorRoute,
    Field, FieldAlreadySet, FieldIssue, FieldNotOptional, FieldlessVariant, FieldsNotSet,
    KeySegment, MissingDispatchEntry, MissingRedirectWiring, MissingVariant, MissingWiring,
    NotAProvider, PartialLacksDataTrait, PayloadWithoutTrait, ProvidedComponent, RoutingHint,
    SourceWithoutErrorKind, StepsFix, SuggestedCall, UnboundedParameter, UnderivedFields,
    WiringWithoutProviderFor, borrowed_type,
};
use crate::diagnosis::wording::{
    Grouped, Help, add_entry_help, add_field_help, data_trait_lead, derive_data_help,
    derive_has_field_help, fieldless_variant_lead, implement_for_payload_help, missing_entry_lead,
    missing_field_lead, missing_wiring_lead, payload_lead, wire_help,
};

/// Helps with a field that is missing or underived.
#[cgp_impl(new HelpField)]
impl CauseHelper<Field> {
    fn cause_helps(&self, cause: &Field) -> Vec<Help> {
        let Field {
            name, owner, fix, ..
        } = cause;
        match &cause.issue {
            FieldIssue::Missing => {
                let mut helps = Vec::new();
                if let Some(similar) = &fix.similar {
                    helps.push(Help::Whole(format!(
                        "a similar field exists on `{owner}`: `{similar}`"
                    )));
                }
                if let Some(tag) = &fix.index_tag {
                    helps.push(Help::Whole(format!(
                        "a field of the tuple struct `{owner}` is keyed by `{tag}`, not by `Symbol!(\"{name}\")`"
                    )));
                }
                if fix.confirmed {
                    let field = match &fix.ty {
                        Some(ty) => format!("{name}: {ty}"),
                        None => name.clone(),
                    };
                    helps.push(Help::Grouped(add_field_help(owner, &field)));
                }
                helps
            }
            FieldIssue::Present => vec![Help::Grouped(derive_has_field_help(owner))],
            FieldIssue::PresentViaDeref { target } => {
                vec![Help::Grouped(derive_has_field_help(target))]
            }
        }
    }

    fn shared_lead(&self, cause: &Field) -> Option<Grouped> {
        match cause.issue {
            FieldIssue::Missing => Some(missing_field_lead(&cause.owner, &cause.name)),
            FieldIssue::Present | FieldIssue::PresentViaDeref { .. } => None,
        }
    }
}

/// Helps with several fields that one struct does not derive.
#[cgp_impl(new HelpUnderivedFields)]
impl CauseHelper<UnderivedFields> {
    fn cause_helps(&self, cause: &UnderivedFields) -> Vec<Help> {
        vec![Help::Grouped(derive_has_field_help(&cause.owner))]
    }

    fn shared_lead(&self, _cause: &UnderivedFields) -> Option<Grouped> {
        None
    }
}

/// Helps with a field read by value whose type is not `Copy`.
#[cgp_impl(new HelpCopiedFieldNotCopy)]
impl CauseHelper<CopiedFieldNotCopy> {
    fn cause_helps(&self, cause: &CopiedFieldNotCopy) -> Vec<Help> {
        vec![Help::Whole(copied_field_help(
            &cause.field,
            &cause.field_ty,
            &cause.fix,
        ))]
    }

    fn shared_lead(&self, _cause: &CopiedFieldNotCopy) -> Option<Grouped> {
        None
    }
}

/// Helps with a component that the context does not wire.
#[cgp_impl(new HelpMissingWiring)]
impl CauseHelper<MissingWiring> {
    fn cause_helps(&self, cause: &MissingWiring) -> Vec<Help> {
        let MissingWiring {
            component,
            owner,
            fix,
        } = cause;
        let mut helps = Vec::new();
        helps.extend(similar_key_fix(owner, fix.similar.as_deref()));
        let routing = fix.routing.as_ref();
        helps.extend(routing.map(|hint| Help::Whole(routing_help(owner, component, hint))));
        helps.push(Help::Grouped(wire_help(owner, component)));
        helps
    }

    fn shared_lead(&self, cause: &MissingWiring) -> Option<Grouped> {
        Some(missing_wiring_lead(&cause.owner, &cause.component))
    }
}

/// Helps with a redirect path that no entry terminates.
#[cgp_impl(new HelpMissingRedirectWiring)]
impl CauseHelper<MissingRedirectWiring> {
    fn cause_helps(&self, cause: &MissingRedirectWiring) -> Vec<Help> {
        let MissingRedirectWiring { path, context, fix } = cause;
        let mut helps = Vec::new();
        match (&fix.similar, &fix.segment) {
            (Some(near), Some(segment)) => {
                helps.push(Help::Whole(key_segment_help(near, segment)));
            }
            _ => helps.extend(similar_key_fix(context, fix.similar.as_deref())),
        }
        if let Some(variant) = &fix.nil_payload.variant {
            helps.push(Help::Whole(format!(
                "the variant `{variant}` has no fields, so it dispatches its payload as `Nil`, \
                 which `use cgp::core::field::types::Nil;` imports"
            )));
        }
        if is_typeable_key(path) {
            helps.push(Help::Grouped(wire_help(context, path)));
        }
        helps
    }

    fn shared_lead(&self, cause: &MissingRedirectWiring) -> Option<Grouped> {
        Some(missing_wiring_lead(&cause.context, &cause.path))
    }
}

/// Helps with an entry that a provider's table lacks.
#[cgp_impl(new HelpMissingDispatchEntry)]
impl CauseHelper<MissingDispatchEntry> {
    fn cause_helps(&self, cause: &MissingDispatchEntry) -> Vec<Help> {
        let MissingDispatchEntry { key, table } = cause;
        if is_typeable_key(key) {
            vec![Help::Grouped(add_entry_help(table, key))]
        } else {
            Vec::new()
        }
    }

    fn shared_lead(&self, cause: &MissingDispatchEntry) -> Option<Grouped> {
        Some(missing_entry_lead(&cause.table, &cause.key))
    }
}

/// Helps with a type wired where a provider was expected.
#[cgp_impl(new HelpNotAProvider)]
impl CauseHelper<NotAProvider> {
    fn cause_helps(&self, cause: &NotAProvider) -> Vec<Help> {
        let NotAProvider {
            provider,
            provider_trait,
            fix,
        } = cause;
        let mut helps = Vec::new();
        helps.extend(other_component_help(
            provider,
            provider_trait,
            &fix.provides,
        ));
        helps.extend(adapter_help(provider, &fix.adapters));
        let core = fix.core.as_ref();
        helps.extend(core.map(|hint| core_provider_help(provider, hint)));
        helps
    }

    fn shared_lead(&self, _cause: &NotAProvider) -> Option<Grouped> {
        None
    }
}

/// Helps with a hand-written entry without an `IsProviderFor` impl.
#[cgp_impl(new HelpWiringWithoutProviderFor)]
impl CauseHelper<WiringWithoutProviderFor> {
    fn cause_helps(&self, cause: &WiringWithoutProviderFor) -> Vec<Help> {
        let WiringWithoutProviderFor {
            component,
            owner,
            delegate,
        } = cause;
        let entry = delegate.iter().map(|delegate| {
            Help::Whole(format!(
                "replace the hand-written `DelegateComponent` impl with `delegate_components! {{ {owner} {{ {component}: {delegate} }} }}`"
            ))
        });
        entry.collect()
    }

    fn shared_lead(&self, _cause: &WiringWithoutProviderFor) -> Option<Grouped> {
        None
    }
}

/// Helps with a type parameter that lacks the bound a call needs.
#[cgp_impl(new HelpUnboundedParameter)]
impl CauseHelper<UnboundedParameter> {
    fn cause_helps(&self, cause: &UnboundedParameter) -> Vec<Help> {
        vec![Help::Whole(format!(
            "add the bound `{}: {}` to `{}`",
            cause.param, cause.trait_name, cause.item
        ))]
    }

    fn shared_lead(&self, _cause: &UnboundedParameter) -> Option<Grouped> {
        None
    }
}

/// Helps with an associated type of another type than the required one.
#[cgp_impl(new HelpAssocTypeMismatch)]
impl CauseHelper<AssocTypeMismatch> {
    fn cause_helps(&self, cause: &AssocTypeMismatch) -> Vec<Help> {
        let wiring = assoc_mismatch_help(cause).map(Help::Whole);
        let dispatch = dispatch_mismatch_help(cause).map(Help::Whole);
        wiring.into_iter().chain(dispatch).collect()
    }

    fn shared_lead(&self, _cause: &AssocTypeMismatch) -> Option<Grouped> {
        None
    }
}

/// Helps with an ordinary bound that a `UseDyn` component puts on its field's value.
#[cgp_impl(new HelpBound)]
impl CauseHelper<Bound> {
    fn cause_helps(&self, cause: &Bound) -> Vec<Help> {
        let hint = cause.fix.iter();
        hint.map(|hint| Help::Whole(bound_help(hint))).collect()
    }

    fn shared_lead(&self, _cause: &Bound) -> Option<Grouped> {
        None
    }
}

/// Helps with a builder's field that is set twice.
#[cgp_impl(new HelpFieldAlreadySet)]
impl CauseHelper<FieldAlreadySet> {
    fn cause_helps(&self, cause: &FieldAlreadySet) -> Vec<Help> {
        let help = remove_step_help(&cause.name, &cause.steps);
        help.map(Help::Whole).into_iter().collect()
    }

    fn shared_lead(&self, _cause: &FieldAlreadySet) -> Option<Grouped> {
        None
    }
}

/// Helps with the fields that a builder does not hold yet.
#[cgp_impl(new HelpFieldsNotSet)]
impl CauseHelper<FieldsNotSet> {
    fn cause_helps(&self, cause: &FieldsNotSet) -> Vec<Help> {
        set_field_helps(&cause.steps).map(Help::Whole).collect()
    }

    fn shared_lead(&self, _cause: &FieldsNotSet) -> Option<Grouped> {
        None
    }
}

/// Helps with a variant that the enum does not declare.
#[cgp_impl(new HelpMissingVariant)]
impl CauseHelper<MissingVariant> {
    fn cause_helps(&self, cause: &MissingVariant) -> Vec<Help> {
        let similar = cause.similar.iter().map(|similar| {
            Help::Whole(format!(
                "a similar variant exists on `{}`: `{similar}`",
                cause.owner
            ))
        });
        similar.collect()
    }

    fn shared_lead(&self, _cause: &MissingVariant) -> Option<Grouped> {
        None
    }
}

/// Helps with a type that lacks a trait a data derive supplies.
#[cgp_impl(new HelpDataTraitUnimplemented)]
impl CauseHelper<DataTraitUnimplemented> {
    fn cause_helps(&self, cause: &DataTraitUnimplemented) -> Vec<Help> {
        let derive = cause.derive.iter();
        derive
            .map(|derive| Help::Grouped(derive_data_help(&cause.owner, derive)))
            .collect()
    }

    fn shared_lead(&self, cause: &DataTraitUnimplemented) -> Option<Grouped> {
        Some(data_trait_lead(&cause.owner, &cause.trait_name))
    }
}

/// Helps with a builder's field that is not held as optional.
#[cgp_impl(new HelpFieldNotOptional)]
impl CauseHelper<FieldNotOptional> {
    fn cause_helps(&self, cause: &FieldNotOptional) -> Vec<Help> {
        let convert = cause.convert.iter().map(|call| {
            Help::Whole(format!(
                "call `{}` on the builder first to hold each field as optional{}",
                call.method,
                trait_note(call)
            ))
        });
        convert.collect()
    }

    fn shared_lead(&self, _cause: &FieldNotOptional) -> Option<Grouped> {
        None
    }
}

/// Helps with a partial value given where its struct or enum belongs.
#[cgp_impl(new HelpPartialLacksDataTrait)]
impl CauseHelper<PartialLacksDataTrait> {
    fn cause_helps(&self, cause: &PartialLacksDataTrait) -> Vec<Help> {
        let Some(call) = &cause.replacement else {
            return Vec::new();
        };
        let replaced = call.replaces.iter().map(|replaces| {
            Help::Whole(format!(
                "call `{}` in place of `{replaces}` on {}{}",
                call.method,
                cause.kind.with_article(),
                trait_note(call)
            ))
        });
        replaced.collect()
    }

    fn shared_lead(&self, _cause: &PartialLacksDataTrait) -> Option<Grouped> {
        None
    }
}

/// Helps with a payload without the dispatched trait.
#[cgp_impl(new HelpPayloadWithoutTrait)]
impl CauseHelper<PayloadWithoutTrait> {
    fn cause_helps(&self, cause: &PayloadWithoutTrait) -> Vec<Help> {
        let PayloadWithoutTrait {
            payload,
            variant,
            trait_name,
            owner,
            fix,
        } = cause;
        if fix.local {
            let owner = owner.as_deref();
            let implement = implement_for_payload_help(trait_name, owner, payload);
            return vec![Help::Grouped(implement)];
        }
        vec![Help::Whole(format!(
            "hold `{payload}` in a payload struct, as `{variant}({variant})` with \
             `pub struct {variant}(pub {payload});`, and implement `{trait_name}` for `{variant}`; \
             an impl for `{payload}` conflicts with the macro's blanket impl"
        ))]
    }

    fn shared_lead(&self, cause: &PayloadWithoutTrait) -> Option<Grouped> {
        Some(payload_lead(&cause.trait_name, &cause.payload))
    }
}

/// Helps with a fieldless variant under a dispatch walk.
#[cgp_impl(new HelpFieldlessVariant)]
impl CauseHelper<FieldlessVariant> {
    fn cause_helps(&self, cause: &FieldlessVariant) -> Vec<Help> {
        let FieldlessVariant {
            variant,
            trait_name,
            ..
        } = cause;
        vec![Help::Whole(format!(
            "give the variant `{variant}` a payload, as `{variant}({variant})` with \
             `pub struct {variant};`, and implement `{trait_name}` for `{variant}`, or dispatch the \
             enum with `#[derive_dispatch]`; an impl for `Nil` conflicts with the macro's blanket \
             impl"
        ))]
    }

    fn shared_lead(&self, cause: &FieldlessVariant) -> Option<Grouped> {
        Some(fieldless_variant_lead(&cause.trait_name, &cause.variant))
    }
}

/// Helps with a source error without an error kind.
#[cgp_impl(new HelpSourceWithoutErrorKind)]
impl CauseHelper<SourceWithoutErrorKind> {
    fn cause_helps(&self, cause: &SourceWithoutErrorKind) -> Vec<Help> {
        let helps = error_kind_helps(&cause.source, &cause.fix);
        helps.into_iter().map(Help::Whole).collect()
    }

    fn shared_lead(&self, _cause: &SourceWithoutErrorKind) -> Option<Grouped> {
        None
    }
}

/// The `help` for a wired type an adapter makes a provider: the adapters to wire in its place, with
/// the `use` each needs when the prelude does not export it. `None` when no adapter is confirmed.
fn adapter_help(provider: &str, adapters: &[Adapter]) -> Option<Help> {
    if adapters.is_empty() {
        return None;
    }
    let named: Vec<String> = adapters
        .iter()
        .map(|adapter| format!("`{}`", adapter.ty))
        .collect();
    let imports: Vec<String> = adapters
        .iter()
        .filter_map(|adapter| adapter.import.as_ref())
        .map(|path| format!("`use {path};`"))
        .collect();
    let scope = if imports.is_empty() {
        String::new()
    } else {
        format!(", with {} in scope", imports.join(" and "))
    };
    Some(Help::Whole(format!(
        "wire {} in place of `{provider}`{scope}",
        named.join(" or ")
    )))
}

/// The `help` for each unset field that a builder step sets: the step to run first, or before the
/// operation that needs the field, as ``set `config` first, with `build_config` ``.
fn set_field_helps(steps: &StepsFix) -> impl Iterator<Item = String> + '_ {
    let when = match &steps.before {
        Some(operation) => format!("before `{operation}`"),
        None => "first".to_owned(),
    };
    steps
        .fields
        .iter()
        .filter(|field| !field.steps.is_empty())
        .map(move |field| {
            format!(
                "set `{}` {when}, with {}",
                field.field,
                alternatives(&field.steps)
            )
        })
}

/// The `help` for a field set twice, naming the steps that set it, when at least two do. A
/// hand-written trait beside one step gets none, since the help would name only that step.
fn remove_step_help(name: &str, steps: &StepsFix) -> Option<String> {
    let field = steps.fields.iter().find(|field| field.field == name)?;
    (field.steps.len() >= 2).then(|| {
        format!(
            "remove one of the steps that set `{name}`: {}",
            alternatives(&field.steps)
        )
    })
}

/// Quoted names joined as alternatives: `` `a` ``, `` `a` or `b` ``, or `` `a`, `b`, or `c` ``.
fn alternatives(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("`{item}`")).collect();
    match quoted.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} or {b}"),
        [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),
    }
}

/// The `help` for a misused CGP core provider: what serves the slot in its place.
fn core_provider_help(provider: &str, hint: &CoreProviderHint) -> Help {
    match hint {
        CoreProviderHint::UseFields => Help::Whole(format!(
            "wire `UseFields` in place of `{provider}`, which reads each method's field by the method's name"
        )),
        CoreProviderHint::OpenDispatch { component, params } => Help::Whole(format!(
            "dispatch with `open {component};` and one `@{component}.{}: <provider>` entry per type, in place of `{provider}`",
            params.join(".")
        )),
        CoreProviderHint::DeriveDispatch { consumer } => Help::Whole(format!(
            "add `#[derive_dispatch]` to `{consumer}`, and mark the value each method dispatches on with `#[dispatch]`"
        )),
        CoreProviderHint::DeriveDyn { consumer } => {
            Help::Whole(format!("add `#[derive_dyn]` to `{consumer}`"))
        }
    }
}

/// The `help` for a bound that a `UseDyn` component puts on its field's value: the trait object the
/// field must hold, or, on a partial context, that dyn providers are not supported there.
fn bound_help(hint: &BoundHint) -> String {
    match hint {
        BoundHint::DynField {
            field,
            dyn_trait,
            consumer,
        } => format!(
            "the field `{field}` must hold `dyn {dyn_trait}`, the trait `#[derive_dyn]` generates for `{consumer}`"
        ),
        BoundHint::DynOnPartial { context } => format!(
            "dyn providers are not supported on a partial context, such as {}",
            context.describe()
        ),
    }
}

/// The `help` for a wired type that is a provider of other components, when it is not a provider of
/// the slot's own: it belongs under one of those components' keys, or a provider of this trait
/// belongs here.
fn other_component_help(
    provider: &str,
    provider_trait: &str,
    provides: &[ProvidedComponent],
) -> Option<Help> {
    if provides.is_empty() {
        return None;
    }
    let keys: Vec<String> = provides
        .iter()
        .map(|provided| format!("`{}`", provided.component))
        .collect();
    Some(Help::Whole(format!(
        "`{provider}` provides {}: wire it under {}, or wire a provider of `{provider_trait}` here",
        provides
            .iter()
            .map(|provided| format!("`{}`", provided.provider_trait))
            .collect::<Vec<_>>()
            .join(" and "),
        keys.join(" or ")
    )))
}

/// The import a `help`'s method needs, `, with `use cgp::…::Trait;` in scope`, since a data
/// trait is not in the prelude and the compiler's own import suggestion can name a path that does
/// not compile. Empty when no import path is known.
fn trait_note(call: &SuggestedCall) -> String {
    match &call.trait_path {
        Some(path) => format!(", with `use {path};` in scope"),
        None => String::new(),
    }
}

/// The `help` for a component that `context` does not wire, when no lookup reaches the entries it
/// wires for the component: the namespace join, the inheritance, or the `open` statement that would
/// route the lookup to them.
fn routing_help(context: &str, component: &str, hint: &RoutingHint) -> String {
    match hint {
        RoutingHint::JoinNamespace => {
            format!("add `namespace DefaultNamespace;` to the wiring of `{context}`")
        }
        RoutingHint::InheritNamespace { namespace } => format!(
            "make `{namespace}` inherit `DefaultNamespace`, as \
             `cgp_namespace! {{ new {namespace}: DefaultNamespace {{ … }} }}`"
        ),
        RoutingHint::Open => {
            format!("add `open {component};` to the wiring of `{context}`, before its entries")
        }
    }
}

/// The `help` for a near miss `near` that lacks a segment for one of its component's parameters:
/// the parameter, and the generic key to write in its place.
///
/// Precondition: `near`'s first segment names the component, as it does for every near miss that
/// [`key_segment_fix`](crate::diagnosis::key_segment_fix) gives a key, since the near miss keeps
/// the missing path's first segment.
fn key_segment_help(near: &str, segment: &KeySegment) -> String {
    let component = near
        .trim_start_matches('@')
        .split('.')
        .next()
        .unwrap_or_default();
    format!(
        "the key `{near}` lacks a segment for the parameter `{}` of `{component}`; write it as `{}`",
        segment.param, segment.key
    )
}

/// The near-miss `help` for a key missing from `context`'s wiring, when it wires a similar one.
fn similar_key_fix(context: &str, similar: Option<&str>) -> Option<Help> {
    let similar = similar?;
    Some(Help::Whole(format!(
        "a similar key exists in the wiring of `{context}`: `{similar}`"
    )))
}

/// Whether a wiring key reads as an entry the reader can paste. The key is the compiler's rendering
/// of its type, resugared only when the message is post-processed, and the compiler erases every
/// lifetime in it: a reference reads `&u64` and a lifetime argument `'_`, where the entry has to
/// name the lifetime (`<'a> @ItemEncoderComponent.&'a u64`). A `'_'` is a character of a `Symbol!`
/// spelled out, not a lifetime, so it does not count.
fn is_typeable_key(key: &str) -> bool {
    let erased_lifetime = key
        .match_indices("'_")
        .any(|(at, _)| !key[at + 2..].starts_with('\''));
    !key.contains('&') && !erased_lifetime
}

/// The `help` for an abstract-type mismatch, naming the two ways to reconcile the two sides: bind
/// the component to the type the provider requires, or relax the provider to work with the one the
/// context supplies. Only a CGP abstract-type component earns a `help`: its concrete type is a
/// wiring choice, so there is a specific entry to change (`UseType<T>`, the provider
/// [`#[cgp_type]`](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/reference/macros/cgp_type.md)
/// generates for exactly this). An ordinary trait's associated type is fixed by whatever impl
/// supplies it, with no wiring entry to name, so it gets none.
fn assoc_mismatch_help(mismatch: &AssocTypeMismatch) -> Option<String> {
    let AssocTypeMismatch {
        owner,
        expected,
        expected_normalized,
        actual,
        component: Some(component),
        ..
    } = mismatch
    else {
        return None;
    };
    // Unlike the header and the leaf, which *describe* the requirement and so lead with the
    // projection that names where it comes from, this `help` prescribes an edit the reader is meant
    // to type, so it takes the reduced form when there is one. `UseType<Tx<Postgres>>` is a wiring
    // entry; `UseType<Tx<<App as HasDbType>::Db>>` restates the requirement and leaves the reader
    // to reduce it.
    let required = expected_normalized.as_deref().unwrap_or(expected);
    Some(format!(
        "wire `{component}` to `UseType<{required}>` in the wiring for `{owner}`, or change the provider to work with `{actual}`"
    ))
}

/// The `help` for an associated type that a dispatched variant gives differently: dispatch takes
/// the type from the first variant, so the variant's provider or the payload's impl must give it.
fn dispatch_mismatch_help(mismatch: &AssocTypeMismatch) -> Option<String> {
    let AssocTypeMismatch {
        assoc,
        trait_name,
        owner,
        expected,
        expected_normalized,
        dispatch: Some(kind),
        ..
    } = mismatch
    else {
        return None;
    };
    let required = expected_normalized.as_deref().unwrap_or(expected);
    let giver = match kind {
        DispatchMismatchOwner::Provider => format!("`{owner}`"),
        DispatchMismatchOwner::PayloadImpl => format!("`{owner}`'s impl of `{trait_name}`"),
    };
    Some(format!(
        "dispatch takes `{assoc}` from the first variant, so make {giver} give `{required}`"
    ))
}

/// The `help`s for a source error without an error kind: implementing `core::error::Error` for a
/// type the program owns, then a route to a raiser that formats the source, in the form the
/// context's wiring takes. The route help names no provider, and it is left out when the type
/// implements neither formatting trait, when the wiring takes another form, or when the source's
/// entry could not be pasted.
fn error_kind_helps(source: &str, fix: &ErrorKindFix) -> Vec<String> {
    let mut helps = Vec::new();
    if fix.local {
        helps.push(format!("implement `core::error::Error` for `{source}`"));
    }
    let or = if fix.local { "or " } else { "" };
    if let (Some(format), Some(route)) = (fix.format, &fix.route)
        && is_typeable_key(source)
    {
        let format = format.name();
        helps.push(match route {
            ErrorRoute::BareKey {
                component,
                provider,
            } => format!(
                "{or}replace `{component}: {provider}` with `open {component};` and one entry for \
                 each source type the context raises, with `{source}`'s routed to a raiser that \
                 formats it through `{format}`"
            ),
            ErrorRoute::Redirect { path } => format!(
                "{or}route `{source}` to a raiser that formats it through `{format}`, with its \
                 entry `{path}.{source}`"
            ),
        });
    }
    helps
}

/// The `help` for a field read by value whose type is not `Copy`. It borrows the field in its
/// type's borrowed form, or clones it with `CloneField` when the solver confirms `Clone`.
/// `CloneField` is not in the prelude, so the help names its `use`.
fn copied_field_help(field: &str, field_ty: &str, fix: &CopiedFieldFix) -> String {
    let borrow = format!(
        "borrow the field, as `{field}: {}`",
        borrowed_type(fix.borrow, field_ty)
    );
    if fix.clone {
        format!(
            "{borrow}, or clone it, as `#[implicit(CloneField)] {field}: {field_ty}` with \
             `use cgp::core::field::impls::CloneField;`"
        )
    } else {
        borrow
    }
}
