//! Telling the name that a check macro derives from one that the program gives.

use cargo_cgp_check_tables::{CheckForm, CheckTraitName};
use cargo_cgp_item_names::{
    CHECK_COMPONENTS_TRAIT_PREFIX, DELEGATE_AND_CHECK_COMPONENTS_TRAIT_PREFIX,
};

/// Where `name`, the name of the check traits of two tables that `first` and `second` wrote, comes
/// from.
///
/// Postcondition: the name is derived exactly when one macro wrote both tables, and the name is
/// that macro's prefix with something after it, which is then the context. A program that gives
/// such a name to both tables of one macro is read as if the macro had derived it.
pub fn check_trait_name(name: &str, first: &CheckForm, second: &CheckForm) -> CheckTraitName {
    let prefix = match second {
        CheckForm::CheckComponents => CHECK_COMPONENTS_TRAIT_PREFIX,
        CheckForm::DelegateAndCheckComponents => DELEGATE_AND_CHECK_COMPONENTS_TRAIT_PREFIX,
    };
    match name.strip_prefix(prefix) {
        Some(context) if !context.is_empty() && first == second => CheckTraitName::Derived {
            context: context.to_owned(),
        },
        _ => CheckTraitName::Given {
            check_trait: name.to_owned(),
        },
    }
}
