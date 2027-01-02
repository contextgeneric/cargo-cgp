//! Helping with the causes in what a component is wired to.

use cargo_cgp_cause::{CauseHelper, CauseHelperComponent, Help};
use cgp::prelude::*;

use crate::{
    Adapter, CoreProviderHint, EntryStatement, NotAProvider, ProvidedComponent,
    WiringWithoutProviderFor,
};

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
        helps.extend(match &fix.statement {
            Some(statement) => Some(statement_help(statement)),
            None => adapter_help(provider, &fix.adapters),
        });
        let core = fix.core.as_ref();
        helps.extend(core.map(|hint| core_provider_help(provider, hint)));
        helps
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
}

/// The `help` for a wired type that a `type` statement can bind: the statement, with the import of
/// its short name when the wiring lacks it. A statement stands before every entry of its table.
fn statement_help(EntryStatement { statement, ty }: &EntryStatement) -> Help {
    let write = format!(
        "write `type {} = {ty};` in place of the entry, before all others",
        statement.key
    );
    Help::Whole(match &statement.import {
        Some(path) => format!("import `{path}`, and {write}"),
        None => write,
    })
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
