//! The rustc-free model and wording for the structural mistakes in a wiring or its checks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md` and
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use crate::code::{
    CHECK_AT_UNIT_PARAMETERS, DUPLICATE_CHECK, DUPLICATE_CHECK_TRAIT, ENTRY_PARAMETERS_NOT_IN_KEY,
    GENERIC_DEFAULT_IMPL, LOOP_KEY_WITHOUT_VARIABLE,
};
use crate::diagnosis::SpanPolicy;
use crate::diagnosis::wording::quoted_list;

/// The label on the first of two check tables whose check traits share a name.
const FIRST_CHECK_TABLE_LABEL: &str = "the first table";

/// The label on the second of two check tables whose check traits share a name, the
/// one the compiler reports.
const SECOND_CHECK_TABLE_LABEL: &str = "the second table";

/// A mistake in a check table that the driver recovered from the generated items an error lands on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckMistake {
    /// `[CGP-E015]`: one table checks an entry twice.
    DuplicateCheck(DuplicateCheck),
    /// `[CGP-E016]`: two tables generate check traits of the same name.
    DuplicateCheckTrait(DuplicateCheckTrait),
    /// `[CGP-E060]`: an entry names no parameters for a component that takes some.
    CheckAtUnitParameters(CheckAtUnitParameters),
}

impl CheckMistake {
    /// Which of rustc's spans the reshaped diagnostic keeps.
    pub fn span_policy(&self) -> SpanPolicy {
        match self {
            // rustc's carets on the two sites stay.
            CheckMistake::DuplicateCheck(_) => SpanPolicy::Keep,
            // rustc's labels and note name the generated check trait; the two tables are labelled
            // instead, the reported one as the second.
            CheckMistake::DuplicateCheckTrait(_) => SpanPolicy::TwoDefinitions {
                first: FIRST_CHECK_TABLE_LABEL,
                second: SECOND_CHECK_TABLE_LABEL,
            },
            // rustc's suggestion to add a `where` clause to a check entry is not the fix; the caret
            // stays on the entry alone.
            CheckMistake::CheckAtUnitParameters(_) => SpanPolicy::Primary,
        }
    }
}

/// One `check_components!` table checks `entry` (a component, with its parameters when it
/// takes any, as the table wrote them) twice for `context`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateCheck {
    /// The context the table checks.
    pub context: String,
    /// The entry checked twice, as the table wrote it.
    pub entry: String,
}

/// Two check tables in one module generate check traits of the same name, either both derived
/// by one macro from contexts whose paths end in `context` or both named `check_trait` by a
/// `#[check_trait(...)]` attribute. `first` and `second` are the macros of the tables in
/// written order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateCheckTrait {
    /// The check trait's name, derived or given.
    pub name: CheckTraitName,
    /// The macro of the first table.
    pub first: CheckForm,
    /// The macro of the second table, the one the compiler reports.
    pub second: CheckForm,
}

/// A check entry for `entry` on `context`, written in `form`, names no parameters for a
/// component that takes some, so it checks the component at the unit parameters `()`;
/// `parameters` are those a provider implements and the context passes the check at, each as
/// `#[check_params(…)]` writes one check's parameters (a tuple for several).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckAtUnitParameters {
    /// The context the entry checks.
    pub context: String,
    /// The entry, as written.
    pub entry: String,
    /// The parameters the context passes the check at, each written as one check's parameters.
    pub parameters: Vec<String>,
    /// The macro the entry is written in.
    pub form: CheckForm,
}

/// A mistake in the generic parameters of a wiring entry or a registration that the driver
/// recovered from the generated items an error lands on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryMistake {
    /// `[CGP-E017]`: a `for` loop's key does not use the loop's variable.
    LoopKeyWithoutVariable(LoopKeyWithoutVariable),
    /// `[CGP-E018]`: a `#[default_impl]` registers a generic provider impl.
    GenericDefaultImpl(GenericDefaultImpl),
    /// `[CGP-E019]`: an entry's key does not use the entry's generic parameters.
    EntryParametersNotInKey(EntryParametersNotInKey),
}

/// A `for <variable, …> in Table` loop in the wiring of `context` whose `key` does not use
/// `variable`, the loop's key variable, so the variable is bound to nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopKeyWithoutVariable {
    /// The context whose wiring holds the loop.
    pub context: String,
    /// The loop's key variable.
    pub variable: String,
    /// The key the loop writes.
    pub key: String,
}

/// A `#[default_impl(key in …)]` on the impl of `provider` that is generic over `parameter`,
/// which the registration copies but nothing in it uses. `provider_at_key` is the provider with
/// `key` in place of `parameter`, when the provider struct itself uses the parameter
/// (`ShowWith<String>` for `ShowWith<T>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericDefaultImpl {
    /// The provider the impl is for.
    pub provider: String,
    /// The key the registration names.
    pub key: String,
    /// The impl's generic parameter nothing in the registration uses.
    pub parameter: String,
    /// The provider with the key in place of the parameter, when the provider struct uses it.
    pub provider_at_key: Option<String>,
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
    pub parameters: Vec<String>,
    /// What in the entry uses them.
    pub used: ParameterUse,
}

/// The macro a check entry is written in, which decides how its parameters are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckForm {
    /// `check_components!`, which writes them after the component (`Component: Params`).
    CheckComponents,
    /// `delegate_and_check_components!`, which writes them in a `#[check_params(…)]` attribute.
    DelegateAndCheckComponents,
}

impl CheckForm {
    /// The macro as a program calls it, for a message that names it.
    pub fn macro_name(&self) -> &'static str {
        match self {
            CheckForm::CheckComponents => "check_components!",
            CheckForm::DelegateAndCheckComponents => "delegate_and_check_components!",
        }
    }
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

/// What in an entry uses the generic parameters its key does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterUse {
    /// The provider the entry maps its key to, as written (`GreetWith<T>`).
    Provider(String),
    /// Another part of the entry's value, such as the table a `->` entry forwards to.
    Value,
    /// Nothing: the entry declares the parameters and never uses them.
    Unused,
}

/// The name two check tables gave their check traits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckTraitName {
    /// The name the macro derives from the last segment of the context's path: `__Check{context}`
    /// for `check_components!`, and `__CanUse{context}` for `delegate_and_check_components!`.
    Derived {
        /// The last segment of the context's path.
        context: String,
    },
    /// A name a `#[check_trait(...)]` attribute gave.
    Given {
        /// The name the attribute gave.
        check_trait: String,
    },
}

/// The header that replaces the compiler's message for an entry checked twice.
pub fn plan_duplicate_check(mistake: &DuplicateCheck) -> String {
    let DuplicateCheck { context, entry } = mistake;
    format!("[{DUPLICATE_CHECK}] `check_components!` checks `{entry}` twice for `{context}`")
}

/// The `help` naming the fix for an entry checked twice.
pub fn duplicate_check_help(mistake: &DuplicateCheck) -> String {
    format!("remove one of the two `{}` entries", mistake.entry)
}

/// The header that replaces the compiler's message for two check tables that share a check trait's
/// name.
pub fn plan_duplicate_check_trait(mistake: &DuplicateCheckTrait) -> String {
    let DuplicateCheckTrait {
        name,
        first,
        second,
    } = mistake;
    match name {
        CheckTraitName::Derived { context } => format!(
            "[{DUPLICATE_CHECK_TRAIT}] two `{}` tables in one module check `{context}`",
            second.macro_name()
        ),
        CheckTraitName::Given { check_trait } => format!(
            "[{DUPLICATE_CHECK_TRAIT}] {} in one module name their check trait `{check_trait}`",
            check_tables(first, second)
        ),
    }
}

/// The `help` naming the fix for two check tables that share a check trait's name.
pub fn duplicate_check_trait_help(mistake: &DuplicateCheckTrait) -> String {
    match &mistake.name {
        CheckTraitName::Derived { .. } => {
            "merge the two tables, or name one table's check trait with `#[check_trait(...)]`"
        }
        CheckTraitName::Given { .. } if mistake.first == mistake.second => {
            "merge the two tables, or give one of them another `#[check_trait(...)]` name"
        }
        CheckTraitName::Given { .. } => "give one of the tables another `#[check_trait(...)]` name",
    }
    .to_owned()
}

/// The header that replaces the compiler's message for an entry checked at the unit parameters.
pub fn plan_check_at_unit_parameters(mistake: &CheckAtUnitParameters) -> String {
    let CheckAtUnitParameters { context, entry, .. } = mistake;
    format!(
        "[{CHECK_AT_UNIT_PARAMETERS}] the check of `{entry}` on `{context}` names no parameters, so it checks the component at the unit parameters `()`"
    )
}

/// The `help` naming the fix for an entry checked at the unit parameters.
pub fn check_at_unit_parameters_help(mistake: &CheckAtUnitParameters) -> String {
    let CheckAtUnitParameters {
        entry,
        parameters,
        form,
        ..
    } = mistake;
    let check = match (form, parameters.as_slice()) {
        (CheckForm::DelegateAndCheckComponents, _) => {
            format!("#[check_params({})]", parameters.join(", "))
        }
        (CheckForm::CheckComponents, [single]) => format!("{entry}: {single}"),
        (CheckForm::CheckComponents, _) => {
            format!("{entry}: [{}]", parameters.join(", "))
        }
    };
    format!("check it at the parameters its provider implements: `{check}`")
}

/// The header that replaces the compiler's message for a loop whose key skips its variable.
pub fn plan_loop_key_without_variable(mistake: &LoopKeyWithoutVariable) -> String {
    let LoopKeyWithoutVariable {
        context,
        variable,
        key,
    } = mistake;
    format!(
        "[{LOOP_KEY_WITHOUT_VARIABLE}] the `for` loop in the wiring of `{context}` binds `{variable}`, but its key `{key}` does not use it"
    )
}

/// The `help` naming the fix for a loop whose key skips its variable.
pub fn loop_key_without_variable_help(mistake: &LoopKeyWithoutVariable) -> String {
    format!(
        "write `{}` in the key where the type the loop covers goes",
        mistake.variable
    )
}

/// The header that replaces the compiler's message for a `#[default_impl]` on a generic impl.
pub fn plan_generic_default_impl(mistake: &GenericDefaultImpl) -> String {
    let GenericDefaultImpl {
        provider,
        key,
        parameter,
        ..
    } = mistake;
    format!(
        "[{GENERIC_DEFAULT_IMPL}] `#[default_impl]` cannot register `{provider}` for `{key}`, because the provider's impl is generic over `{parameter}`"
    )
}

/// The `help` naming the fix for a `#[default_impl]` on a generic impl.
pub fn generic_default_impl_help(mistake: &GenericDefaultImpl) -> String {
    let GenericDefaultImpl {
        provider,
        key,
        parameter,
        provider_at_key,
    } = mistake;
    match provider_at_key {
        None => format!(
            "write `{provider}`'s impl for `{key}` alone, in the concise `#[cgp_impl]` form without `{parameter}`"
        ),
        Some(provider_at_key) => format!(
            "write the impl for `{key}` alone, as `#[cgp_impl({provider_at_key})]` with `{key}` in place of `{parameter}`"
        ),
    }
}

/// The header that replaces the compiler's message for an entry whose key skips its parameters.
pub fn plan_entry_parameters_not_in_key(mistake: &EntryParametersNotInKey) -> String {
    let EntryParametersNotInKey {
        table,
        key,
        parameters,
        ..
    } = mistake;
    let table = match table {
        EntryTable::Context(context) => format!("the wiring of `{context}`"),
        EntryTable::Namespace(namespace) => format!("the namespace `{namespace}`"),
    };
    let pronoun = if parameters.len() == 1 { "it" } else { "them" };
    format!(
        "[{ENTRY_PARAMETERS_NOT_IN_KEY}] the entry for `{key}` in {table} binds {}, but its key does not use {pronoun}",
        quoted_list(parameters),
    )
}

/// The `help` naming the fix for an entry whose key skips its parameters.
pub fn entry_parameters_not_in_key_help(mistake: &EntryParametersNotInKey) -> String {
    let EntryParametersNotInKey {
        parameters, used, ..
    } = mistake;
    let names = quoted_list(parameters);
    let remove = format!("remove {names} from the entry's generic parameters");
    let (types, pronoun) = if parameters.len() == 1 {
        ("a concrete type", "it")
    } else {
        ("concrete types", "them")
    };
    match used {
        ParameterUse::Provider(provider) => {
            format!("write {types} in place of {names} in `{provider}`, and {remove}")
        }
        ParameterUse::Value => {
            format!(
                "write {types} in place of {names} where the entry uses {pronoun}, and {remove}"
            )
        }
        ParameterUse::Unused => remove,
    }
}

/// The two check tables of a [`DuplicateCheckTrait`], each named by its macro:
/// "two `check_components!` tables" for one macro, and "a `check_components!` table and a
/// `delegate_and_check_components!` table", in written order, for two.
fn check_tables(first: &CheckForm, second: &CheckForm) -> String {
    if first == second {
        format!("two `{}` tables", first.macro_name())
    } else {
        format!(
            "a `{}` table and a `{}` table",
            first.macro_name(),
            second.macro_name()
        )
    }
}
