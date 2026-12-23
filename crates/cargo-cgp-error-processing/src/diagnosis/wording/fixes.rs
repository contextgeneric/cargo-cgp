//! Choosing the fixes a cause's leaf calls for.

use crate::diagnosis::leaf::{
    Adapter, AdapterFix, AssocTypeMismatch, Bound, BoundFix, BoundHint, CopiedFieldFix,
    CopiedFieldNotCopy, CoreProviderFix, CoreProviderHint, DataTraitUnimplemented, DeriveFix,
    DispatchMismatchFix, DispatchMismatchOwner, EntryFix, ErrorKindFix, ErrorRoute, Field,
    FieldAlreadySet, FieldIssue, FieldNotOptional, FieldlessVariant, FieldsNotSet, KeySegment,
    Leaf, MethodFix, MissingDispatchEntry, MissingRedirectWiring, MissingVariant, MissingWiring,
    NearMiss, NotAProvider, PartialLacksDataTrait, PayloadFix, PayloadWithoutTrait,
    ProvidedComponent, ProvidesFix, RoutingHint, SourceWithoutErrorKind, StepsFix, SuggestedCall,
    UnboundedParameter, UnderivedFields, WiringWithoutProviderFor, borrowed_type,
};
use crate::diagnosis::wording::fix_kind::FixKind;

/// The fixes a cause's leaf calls for, each as its kind, the owner it lands on, and the item it
/// names: a near miss first, since a slipped name is the likelier mistake, then the fix the cause
/// itself states. Empty for a cause whose fix the tool does not word.
pub fn fixes_for(leaf: &Leaf) -> Vec<(FixKind, String, Option<String>)> {
    let mut fixes = Vec::new();
    match leaf {
        Leaf::Field(Field {
            name,
            owner,
            issue: FieldIssue::Missing,
            fix,
        }) => {
            if let Some(similar) = &fix.similar {
                fixes.push(whole(format!(
                    "a similar field exists on `{owner}`: `{similar}`"
                )));
            }
            if let Some(tag) = &fix.index_tag {
                fixes.push(whole(format!(
                    "a field of the tuple struct `{owner}` is keyed by `{tag}`, not by `Symbol!(\"{name}\")`"
                )));
            }
            if fix.confirmed {
                let field = match &fix.ty {
                    Some(ty) => format!("{name}: {ty}"),
                    None => name.clone(),
                };
                fixes.push((FixKind::AddFields, owner.clone(), Some(field)));
            }
        }
        Leaf::Field(Field {
            owner,
            issue: FieldIssue::Present,
            ..
        })
        | Leaf::UnderivedFields(UnderivedFields { owner, .. }) => {
            fixes.push((FixKind::Derive, owner.clone(), None));
        }
        Leaf::Field(Field {
            issue: FieldIssue::PresentViaDeref { target },
            ..
        }) => fixes.push((FixKind::Derive, target.clone(), None)),
        Leaf::MissingWiring(MissingWiring {
            component,
            owner,
            similar,
            routing,
        }) => {
            fixes.extend(similar_key_fix(owner, similar));
            fixes.extend(routing.0.as_ref().map(|hint| whole(routing_help(owner, component, hint))));
            fixes.push((FixKind::Wire, owner.clone(), Some(component.clone())));
        }
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path,
            context,
            similar,
            segment,
            nil_payload,
        }) => {
            match (&similar.0, &segment.0) {
                (Some(near), Some(segment)) => fixes.push(whole(key_segment_help(near, segment))),
                _ => fixes.extend(similar_key_fix(context, similar)),
            }
            if let Some(variant) = &nil_payload.variant {
                fixes.push(whole(format!(
                    "the variant `{variant}` has no fields, so it dispatches its payload as `Nil`, \
                     which `use cgp::core::field::types::Nil;` imports"
                )));
            }
            if is_typeable_key(path) {
                fixes.push((FixKind::Wire, context.clone(), Some(path.clone())));
            }
        }
        Leaf::MissingDispatchEntry(MissingDispatchEntry { key, table }) if is_typeable_key(key) => {
            fixes.push((FixKind::AddEntries, table.clone(), Some(key.clone())));
        }
        Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
            component,
            owner,
            delegate: EntryFix(Some(delegate)),
        }) => fixes.push(whole(format!(
            "replace the hand-written `DelegateComponent` impl with `delegate_components! {{ {owner} {{ {component}: {delegate} }} }}`"
        ))),
        Leaf::UnboundedParameter(UnboundedParameter {
            param,
            trait_name,
            item,
        }) => fixes.push(whole(format!(
            "add the bound `{param}: {trait_name}` to `{item}`"
        ))),
        Leaf::NotAProvider(NotAProvider {
            provider,
            provider_trait,
            adapter: AdapterFix(adapters),
            provides: ProvidesFix(provides),
            core: CoreProviderFix(core),
        }) => {
            fixes.extend(other_component_help(provider, provider_trait, provides));
            fixes.extend(adapter_help(provider, adapters));
            fixes.extend(core.as_ref().map(|hint| core_provider_help(provider, hint)));
        }
        Leaf::AssocTypeMismatch(mismatch) => {
            fixes.extend(assoc_mismatch_help(mismatch).map(whole));
            fixes.extend(dispatch_mismatch_help(mismatch).map(whole));
        }
        Leaf::FieldsNotSet(FieldsNotSet { steps, .. }) => {
            fixes.extend(set_field_helps(steps).map(whole));
        }
        Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
            field,
            field_ty,
            fix,
            ..
        }) => fixes.push(whole(copied_field_help(field, field_ty, fix))),
        Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind { source, fix, .. }) => {
            fixes.extend(error_kind_helps(source, fix).into_iter().map(whole));
        }
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload,
            trait_name,
            owner,
            fix: PayloadFix { local: true },
            ..
        }) => {
            fixes.push((
                FixKind::ImplementForPayloads {
                    owner_enum: owner.clone(),
                },
                trait_name.clone(),
                Some(payload.clone()),
            ));
        }
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload,
            variant,
            trait_name,
            ..
        }) => fixes.push(whole(format!(
            "hold `{payload}` in a payload struct, as `{variant}({variant})` with \
             `pub struct {variant}(pub {payload});`, and implement `{trait_name}` for `{variant}`; \
             an impl for `{payload}` conflicts with the macro's blanket impl"
        ))),
        Leaf::FieldlessVariant(FieldlessVariant {
            variant,
            trait_name,
            ..
        }) => fixes.push(whole(format!(
            "give the variant `{variant}` a payload, as `{variant}({variant})` with \
             `pub struct {variant};`, and implement `{trait_name}` for `{variant}`, or dispatch the \
             enum with `#[derive_dispatch]`; an impl for `Nil` conflicts with the macro's blanket \
             impl"
        ))),
        Leaf::Bound(Bound {
            fix: BoundFix(Some(hint)),
            ..
        }) => fixes.push(whole(bound_help(hint))),
        Leaf::FieldAlreadySet(FieldAlreadySet { name, steps, .. }) => {
            fixes.extend(remove_step_help(name, steps).map(whole));
        }
        Leaf::MissingVariant(MissingVariant { owner, similar, .. }) => {
            if let Some(similar) = &similar.0 {
                fixes.push(whole(format!(
                    "a similar variant exists on `{owner}`: `{similar}`"
                )));
            }
        }
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner,
            derive: DeriveFix(Some(derive)),
            ..
        }) => fixes.push((FixKind::DeriveData, owner.clone(), Some(derive.clone()))),
        Leaf::FieldNotOptional(FieldNotOptional {
            convert: MethodFix(Some(call)),
            ..
        }) => fixes.push(whole(format!(
            "call `{}` on the builder first to hold each field as optional{}",
            call.method,
            trait_note(call)
        ))),
        Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
            kind,
            replacement: MethodFix(Some(call)),
            ..
        }) => {
            if let Some(replaces) = &call.replaces {
                fixes.push(whole(format!(
                    "call `{}` in place of `{replaces}` on {}{}",
                    call.method,
                    kind.with_article(),
                    trait_note(call)
                )));
            }
        }
        _ => {}
    }
    fixes
}

/// The `help` for a wired type an adapter makes a provider: the adapters to wire in its place, with
/// the `use` each needs when the prelude does not export it. `None` when no adapter is confirmed.
fn adapter_help(provider: &str, adapters: &[Adapter]) -> Option<(FixKind, String, Option<String>)> {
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
    Some(whole(format!(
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
fn core_provider_help(
    provider: &str,
    hint: &CoreProviderHint,
) -> (FixKind, String, Option<String>) {
    match hint {
        CoreProviderHint::UseFields => whole(format!(
            "wire `UseFields` in place of `{provider}`, which reads each method's field by the method's name"
        )),
        CoreProviderHint::OpenDispatch { component, params } => whole(format!(
            "dispatch with `open {component};` and one `@{component}.{}: <provider>` entry per type, in place of `{provider}`",
            params.join(".")
        )),
        CoreProviderHint::DeriveDispatch { consumer } => whole(format!(
            "add `#[derive_dispatch]` to `{consumer}`, and mark the value each method dispatches on with `#[dispatch]`"
        )),
        CoreProviderHint::DeriveDyn { consumer } => {
            whole(format!("add `#[derive_dyn]` to `{consumer}`"))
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
) -> Option<(FixKind, String, Option<String>)> {
    if provides.is_empty() {
        return None;
    }
    let keys: Vec<String> = provides
        .iter()
        .map(|provided| format!("`{}`", provided.component))
        .collect();
    Some(whole(format!(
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

/// A `help` worded whole, never merged with another.
fn whole(help: String) -> (FixKind, String, Option<String>) {
    (FixKind::Whole, help, None)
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
fn similar_key_fix(context: &str, similar: &NearMiss) -> Option<(FixKind, String, Option<String>)> {
    let similar = similar.0.as_ref()?;
    Some(whole(format!(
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
        dispatch: DispatchMismatchFix(Some(kind)),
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
