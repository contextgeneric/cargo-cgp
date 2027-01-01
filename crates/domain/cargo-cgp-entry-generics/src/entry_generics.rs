//! The rustc-free model and wording for the mistakes in an entry's generic parameters.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::ParamKind;
use crate::code::{ENTRY_PARAMETERS_NOT_IN_KEY, GENERIC_DEFAULT_IMPL, LOOP_KEY_WITHOUT_VARIABLE};

/// A mistake in the generic parameters of a wiring entry or a registration, as the decisions read
/// it off the generated items an error lands on.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum EntryMistake {
    /// `[CGP-E017]`: a `for` loop's key does not use the loop's variable.
    LoopKeyWithoutVariable(LoopKeyWithoutVariable),
    /// `[CGP-E018]`: a `#[default_impl]` registers a generic provider impl.
    GenericDefaultImpl(GenericDefaultImpl),
    /// `[CGP-E019]`: an entry's key does not use the entry's generic parameters.
    EntryParametersNotInKey(EntryParametersNotInKey),
}

/// A `for <variable, …> in Table` loop in `table` whose `key` does not use `variable`, the loop's
/// key variable, so the variable is bound to nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopKeyWithoutVariable {
    /// The wiring or namespace that holds the loop.
    pub table: EntryTable,
    /// The loop's key variable.
    pub variable: String,
    /// The key the loop writes.
    pub key: String,
}

/// A `#[default_impl(key in …)]` on the impl of `provider` that is generic over `parameter`,
/// which the registration copies but nothing in it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericDefaultImpl {
    /// The provider the impl is for.
    pub provider: String,
    /// The key the registration names.
    pub key: String,
    /// The impl's generic parameter nothing in the registration uses.
    pub parameter: String,
    /// How the provider struct itself uses the parameter.
    pub provider_use: ProviderUse,
}

/// How a provider struct uses a parameter of its impl, which decides what the program can register
/// in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderUse {
    /// The struct does not name the parameter.
    Unnamed,
    /// The struct names a type, which the key can stand for. This is the struct with the key in the
    /// parameter's place, such as `ShowWith<String>` for `ShowWith<T>`.
    AtKey(String),
    /// The struct names a constant, as in `ShowPadded<N>`.
    Value,
    /// The struct names a lifetime, as in `ShowRef<'a>`.
    Lifetime,
}

/// An entry for `key` in `table` binds generic `parameters` (in written order) that its key
/// does not use, so the impls it lowers to cannot bind them; `used` says what in the entry
/// uses them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryParametersNotInKey {
    /// The wiring or namespace the entry belongs to.
    pub table: EntryTable,
    /// The entry's key.
    pub key: String,
    /// The parameters the key does not use, in written order.
    pub parameters: Vec<EntryParameter>,
    /// What in the entry uses them.
    pub used: ParameterUse,
}

/// A generic parameter of an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryParameter {
    /// Its name, such as `T` or `'a`.
    pub name: String,
    /// What it stands for, which decides what can be written in its place.
    pub kind: ParamKind,
}

/// The wiring table an entry belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryTable {
    /// The wiring of a context, written with `delegate_components!` or
    /// `delegate_and_check_components!`.
    Context(String),
    /// A namespace defined with `cgp_namespace!`.
    Namespace(String),
}

impl EntryTable {
    /// The table as a message names the place of an entry, such as "the wiring of `App`".
    fn phrase(&self) -> String {
        match self {
            Self::Context(context) => format!("the wiring of `{context}`"),
            Self::Namespace(namespace) => format!("the namespace `{namespace}`"),
        }
    }
}

/// What in an entry uses the generic parameters its key does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterUse {
    /// The provider the entry maps its key to, as written (`GreetWith<T>`), or the type that a
    /// `type` statement binds (`Vec<T>`).
    Provider(String),
    /// Another part of the entry's value, such as the table a `->` entry forwards to.
    Value,
    /// Nothing: the entry declares the parameters and never uses them.
    Unused,
}

/// The names of `parameters`, in the same order.
fn names_of(parameters: &[EntryParameter]) -> Vec<String> {
    let names = parameters.iter().map(|parameter| parameter.name.clone());
    names.collect()
}

/// What to write in place of `parameters`, such as "a concrete type in place of `T`", with the
/// parameters of one kind together, and the kinds in the order of their first parameter.
fn written_in_place(parameters: &[EntryParameter]) -> String {
    let mut kinds: Vec<ParamKind> = Vec::new();
    for parameter in parameters {
        if !kinds.contains(&parameter.kind) {
            kinds.push(parameter.kind);
        }
    }
    let phrases: Vec<String> = kinds
        .into_iter()
        .map(|kind| {
            let of_kind = parameters.iter().filter(|parameter| parameter.kind == kind);
            let of_kind: Vec<EntryParameter> = of_kind.cloned().collect();
            let what = match (kind, of_kind.len()) {
                (ParamKind::Type, 1) => "a concrete type",
                (ParamKind::Type, _) => "concrete types",
                (ParamKind::Const, 1) => "a value",
                (ParamKind::Const, _) => "values",
                (ParamKind::Lifetime, 1) => "a lifetime such as `'static`",
                (ParamKind::Lifetime, _) => "lifetimes such as `'static`",
            };
            format!("{what} in place of {}", quoted_list(&names_of(&of_kind)))
        })
        .collect();
    match phrases.as_slice() {
        [rest @ .., last] if rest.len() > 1 => format!("{}, and {last}", rest.join(", ")),
        phrases => phrases.join(" and "),
    }
}

/// Plans a `for` loop whose key skips its variable (`[CGP-E017]`).
#[cgp_impl(new PlanLoopKeyWithoutVariable)]
#[default_impl(LoopKeyWithoutVariable in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<LoopKeyWithoutVariable> {
    fn plan_class(&self, mistake: &LoopKeyWithoutVariable) -> ClassPlan {
        let LoopKeyWithoutVariable {
            table,
            variable,
            key,
        } = mistake;
        ClassPlan {
            header: format!(
                "[{LOOP_KEY_WITHOUT_VARIABLE}] the `for` loop in {} binds `{variable}`, but its key `{key}` does not use it",
                table.phrase(),
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &LoopKeyWithoutVariable) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a `for` loop whose key skips its variable: where to write the variable.
#[cgp_impl(new HelpLoopKeyWithoutVariable)]
#[default_impl(LoopKeyWithoutVariable in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<LoopKeyWithoutVariable> {
    fn class_helps(&self, mistake: &LoopKeyWithoutVariable) -> Vec<String> {
        vec![format!(
            "write `{}` in the key where the type the loop covers goes",
            mistake.variable
        )]
    }
}

/// Plans a `#[default_impl]` on a generic provider impl (`[CGP-E018]`).
#[cgp_impl(new PlanGenericDefaultImpl)]
#[default_impl(GenericDefaultImpl in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<GenericDefaultImpl> {
    fn plan_class(&self, mistake: &GenericDefaultImpl) -> ClassPlan {
        let GenericDefaultImpl {
            provider,
            key,
            parameter,
            ..
        } = mistake;
        ClassPlan {
            header: format!(
                "[{GENERIC_DEFAULT_IMPL}] `#[default_impl]` cannot register `{provider}` for `{key}`, because the provider's impl is generic over `{parameter}`"
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &GenericDefaultImpl) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a `#[default_impl]` on a generic impl: the impl for the key alone, by how the
/// provider uses the parameter.
#[cgp_impl(new HelpGenericDefaultImpl)]
#[default_impl(GenericDefaultImpl in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<GenericDefaultImpl> {
    fn class_helps(&self, mistake: &GenericDefaultImpl) -> Vec<String> {
        let GenericDefaultImpl {
            provider,
            key,
            parameter,
            provider_use,
        } = mistake;
        let one = |what: &str| {
            format!(
                "write one {what} in place of `{parameter}` in `#[cgp_impl({provider})]`, and remove `{parameter}` from the impl's generic parameters"
            )
        };
        let help = match provider_use {
            ProviderUse::Unnamed => format!(
                "write `{provider}`'s impl for `{key}` alone, in the concise `#[cgp_impl]` form without `{parameter}`"
            ),
            ProviderUse::AtKey(provider_at_key) => format!(
                "write the impl for `{key}` alone, as `#[cgp_impl({provider_at_key})]` with `{key}` in place of `{parameter}`"
            ),
            ProviderUse::Value => one("value"),
            ProviderUse::Lifetime => one("lifetime such as `'static`"),
        };
        vec![help]
    }
}

/// Plans an entry whose key skips its generic parameters (`[CGP-E019]`).
#[cgp_impl(new PlanEntryParametersNotInKey)]
#[default_impl(EntryParametersNotInKey in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<EntryParametersNotInKey> {
    fn plan_class(&self, mistake: &EntryParametersNotInKey) -> ClassPlan {
        let EntryParametersNotInKey {
            table,
            key,
            parameters,
            ..
        } = mistake;
        let pronoun = if parameters.len() == 1 { "it" } else { "them" };
        ClassPlan {
            header: format!(
                "[{ENTRY_PARAMETERS_NOT_IN_KEY}] the entry for `{key}` in {} binds {}, but its key does not use {pronoun}",
                table.phrase(),
                quoted_list(&names_of(parameters)),
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &EntryParametersNotInKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with an entry whose key skips its generic parameters: what to write in their place, and to
/// remove them.
#[cgp_impl(new HelpEntryParametersNotInKey)]
#[default_impl(EntryParametersNotInKey in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<EntryParametersNotInKey> {
    fn class_helps(&self, mistake: &EntryParametersNotInKey) -> Vec<String> {
        let EntryParametersNotInKey {
            parameters, used, ..
        } = mistake;
        let names = quoted_list(&names_of(parameters));
        let remove = format!("remove {names} from the entry's generic parameters");
        let pronoun = if parameters.len() == 1 { "it" } else { "them" };
        let written = written_in_place(parameters);
        let help = match used {
            ParameterUse::Provider(provider) => {
                format!("write {written} in `{provider}`, and {remove}")
            }
            ParameterUse::Value => {
                format!("write {written} where the entry uses {pronoun}, and {remove}")
            }
            ParameterUse::Unused => remove,
        };
        vec![help]
    }
}
