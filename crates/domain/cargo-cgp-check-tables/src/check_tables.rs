//! The rustc-free model and wording for the mistakes in a check table.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
use cgp::prelude::*;

use crate::code::{
    CHECK_AT_UNIT_PARAMETERS, CHECK_OF_NON_COMPONENT, DUPLICATE_CHECK, DUPLICATE_CHECK_TRAIT,
};

/// The label on the first of two check tables whose check traits share a name.
const FIRST_CHECK_TABLE_LABEL: &str = "the first table";

/// The label on the second of two check tables whose check traits share a name, the
/// one the compiler reports.
const SECOND_CHECK_TABLE_LABEL: &str = "the second table";

/// A mistake in a check table, as the decisions read it off the generated items an error lands on.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum CheckMistake {
    /// `[CGP-E015]`: the check of an entry conflicts with another one.
    DuplicateCheck(DuplicateCheck),
    /// `[CGP-E016]`: two tables generate check traits of the same name.
    DuplicateCheckTrait(DuplicateCheckTrait),
    /// `[CGP-E060]`: an entry names no parameters for a component that takes some.
    CheckAtUnitParameters(CheckAtUnitParameters),
    /// `[CGP-E062]`: an entry names a type that is no component's key.
    CheckOfNonComponent(CheckOfNonComponent),
}

/// The check of `entry` (a component, with its parameters when the entry names any) for `context`
/// conflicts with another impl of its check trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateCheck {
    /// The context the table checks.
    pub context: String,
    /// What is checked, with each type as the compiler prints it: the entry in the form of a table,
    /// or the provider for a [`CheckConflict::RepeatedProvider`].
    pub entry: String,
    /// The macro of the table.
    pub form: CheckForm,
    /// What the check conflicts with.
    pub conflict: CheckConflict,
}

/// What the check of an entry conflicts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckConflict {
    /// Its own repeat.
    Repeated {
        /// How many times the table asks for the check, two at least.
        times: usize,
    },
    /// The check of another entry, which covers some of the same types, as that of
    /// `ShowerComponent: T` covers `ShowerComponent: u8`.
    Overlapping,
    /// An impl of the table's check trait that the program writes itself.
    ImplByHand,
    /// The check of the same provider, which `#[check_providers]` names more than once.
    RepeatedProvider,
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

/// A check entry on `context` names the type `key`, which is no component's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOfNonComponent {
    /// The context the entry checks.
    pub context: String,
    /// The type in the place of the key, by its own name.
    pub key: String,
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

/// The header that replaces the compiler's message for the check of an entry that conflicts with
/// another one.
pub fn plan_duplicate_check(mistake: &DuplicateCheck) -> String {
    let DuplicateCheck {
        context,
        entry,
        form,
        conflict,
    } = mistake;
    let count = match conflict {
        CheckConflict::Overlapping => {
            return format!(
                "[{DUPLICATE_CHECK}] the check of `{entry}` for `{context}` overlaps another one"
            );
        }
        CheckConflict::ImplByHand => {
            return format!(
                "[{DUPLICATE_CHECK}] the check of `{entry}` for `{context}` conflicts with an impl that the program writes"
            );
        }
        CheckConflict::RepeatedProvider => {
            return format!(
                "[{DUPLICATE_CHECK}] `{}` checks the provider `{entry}` more than once for `{context}`",
                form.macro_name()
            );
        }
        CheckConflict::Repeated { times: 0..=2 } => "twice".to_owned(),
        CheckConflict::Repeated { times } => format!("{times} times"),
    };
    let table = form.macro_name();
    format!("[{DUPLICATE_CHECK}] `{table}` checks `{entry}` {count} for `{context}`")
}

/// The `help` naming the fix for the check of an entry that conflicts with another one.
pub fn duplicate_check_help(mistake: &DuplicateCheck) -> String {
    let DuplicateCheck {
        entry,
        form,
        conflict,
        ..
    } = mistake;
    match (conflict, form) {
        // An entry that this macro reads twice is wired twice, so the repeat is in one attribute.
        (CheckConflict::Repeated { .. }, CheckForm::DelegateAndCheckComponents) => {
            "name each parameter once in `#[check_params(...)]`".to_owned()
        }
        (CheckConflict::Repeated { times: 0..=2 }, CheckForm::CheckComponents) => {
            format!("remove one of the two `{entry}` entries")
        }
        (CheckConflict::Repeated { times }, CheckForm::CheckComponents) => {
            format!("remove all but one of the {times} `{entry}` entries")
        }
        (CheckConflict::Overlapping, _) => {
            format!("remove `{entry}`, or the check that it overlaps")
        }
        (CheckConflict::RepeatedProvider, _) => {
            "name each provider once in `#[check_providers(...)]`".to_owned()
        }
        (CheckConflict::ImplByHand, form) => format!(
            "remove that impl, since `{}` writes each impl of its check trait",
            form.macro_name()
        ),
    }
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

/// The header that replaces the compiler's message for an entry that names no component.
pub fn plan_check_of_non_component(mistake: &CheckOfNonComponent) -> String {
    let CheckOfNonComponent { context, key } = mistake;
    format!("[{CHECK_OF_NON_COMPONENT}] the check of `{key}` on `{context}` names no component")
}

/// The `help` naming the fix for an entry that names no component.
pub fn check_of_non_component_help() -> String {
    "name the key that `#[cgp_component]` defines, such as `GreeterComponent`".to_owned()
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

/// Plans the check of an entry that conflicts with another one (`[CGP-E015]`).
#[cgp_impl(new PlanDuplicateCheck)]
impl ClassPlanner<DuplicateCheck> {
    fn plan_class(&self, class: &DuplicateCheck) -> ClassPlan {
        ClassPlan {
            header: plan_duplicate_check(class),
            notes: Vec::new(),
            helps: vec![duplicate_check_help(class)],
        }
    }

    fn span_policy(&self, _class: &DuplicateCheck) -> SpanPolicy {
        // rustc's carets on the two sites stay.
        SpanPolicy::Keep
    }
}

/// Plans two check tables whose check traits share a name (`[CGP-E016]`).
#[cgp_impl(new PlanDuplicateCheckTrait)]
impl ClassPlanner<DuplicateCheckTrait> {
    fn plan_class(&self, class: &DuplicateCheckTrait) -> ClassPlan {
        ClassPlan {
            header: plan_duplicate_check_trait(class),
            notes: Vec::new(),
            helps: vec![duplicate_check_trait_help(class)],
        }
    }

    fn span_policy(&self, _class: &DuplicateCheckTrait) -> SpanPolicy {
        // rustc's labels and note name the generated check trait; the two tables are labelled
        // instead, the reported one as the second.
        SpanPolicy::TwoDefinitions {
            first: FIRST_CHECK_TABLE_LABEL,
            second: SECOND_CHECK_TABLE_LABEL,
        }
    }
}

/// Plans a check entry that names no parameters for a component that takes some (`[CGP-E060]`).
#[cgp_impl(new PlanCheckAtUnitParameters)]
impl ClassPlanner<CheckAtUnitParameters> {
    fn plan_class(&self, class: &CheckAtUnitParameters) -> ClassPlan {
        ClassPlan {
            header: plan_check_at_unit_parameters(class),
            notes: Vec::new(),
            helps: vec![check_at_unit_parameters_help(class)],
        }
    }

    fn span_policy(&self, _class: &CheckAtUnitParameters) -> SpanPolicy {
        // rustc's suggestion to add a `where` clause to a check entry is not the fix; the caret
        // stays on the entry alone.
        SpanPolicy::Primary
    }
}

/// Plans a check entry that names a type which is no component's key (`[CGP-E062]`).
#[cgp_impl(new PlanCheckOfNonComponent)]
impl ClassPlanner<CheckOfNonComponent> {
    fn plan_class(&self, class: &CheckOfNonComponent) -> ClassPlan {
        ClassPlan {
            header: plan_check_of_non_component(class),
            notes: Vec::new(),
            helps: vec![check_of_non_component_help()],
        }
    }

    fn span_policy(&self, _class: &CheckOfNonComponent) -> SpanPolicy {
        // rustc's labels name the generated check trait, so the caret on the entry stays alone.
        SpanPolicy::Primary
    }
}
