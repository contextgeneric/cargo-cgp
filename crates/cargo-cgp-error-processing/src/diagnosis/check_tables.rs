//! The rustc-free model and wording for the mistakes in a check table.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cgp::prelude::*;

use crate::code::{CHECK_AT_UNIT_PARAMETERS, DUPLICATE_CHECK, DUPLICATE_CHECK_TRAIT};
use crate::diagnosis::class_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent};
use crate::diagnosis::span_policy::SpanPolicy;

/// The label on the first of two check tables whose check traits share a name.
const FIRST_CHECK_TABLE_LABEL: &str = "the first table";

/// The label on the second of two check tables whose check traits share a name, the
/// one the compiler reports.
const SECOND_CHECK_TABLE_LABEL: &str = "the second table";

/// A mistake in a check table that the driver recovered from the generated items an error lands on.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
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

/// Plans an entry that one table checks twice (`[CGP-E015]`).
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
