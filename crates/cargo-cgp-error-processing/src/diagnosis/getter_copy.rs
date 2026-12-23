//! The rustc-free model and wording for a getter trait that returns a non-`Copy` field by value
//! (`[CGP-E071]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/getters.md`.

use cgp::prelude::*;

use crate::code::GETTER_RETURNS_NON_COPY;
use crate::diagnosis::class_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent};
use crate::diagnosis::leaf::{BorrowShape, borrowed_type};
use crate::diagnosis::span_policy::SpanPolicy;
use crate::diagnosis::wording::quoted_list;

/// The getters of one `#[cgp_auto_getter]` or `#[cgp_getter]` trait whose owned returns are not
/// `Copy`. The macro copies an owned return through `copy_value`, which requires `Copy`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetterReturnsNonCopy {
    /// Each such getter, in the trait's order.
    pub getters: Vec<OwnedGetter>,
}

/// A getter whose owned return is not `Copy`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedGetter {
    /// The getter method, e.g. `name`.
    pub method: String,
    /// Its return type, e.g. `String`.
    pub return_ty: String,
    /// The borrowed form of the return type, for the `help`.
    pub borrow: BorrowShape,
}

/// Word a [`GetterReturnsNonCopy`] into the `[CGP-E071]` header that replaces the raw `E0277`. The
/// raw message names only the type that lacks `Copy`, at the macro's attribute.
///
/// Precondition: `getters` is not empty.
pub fn plan_getter_returns_non_copy(mistake: &GetterReturnsNonCopy) -> String {
    match mistake.getters.as_slice() {
        [one] => format!(
            "[{GETTER_RETURNS_NON_COPY}] the getter `{}` returns `{}` by value, and `{}` is not \
             `Copy`",
            one.method, one.return_ty, one.return_ty,
        ),
        many => {
            let names: Vec<String> = many.iter().map(|getter| getter.method.clone()).collect();
            format!(
                "[{GETTER_RETURNS_NON_COPY}] the getters {} return fields by value whose types are \
                 not `Copy`",
                quoted_list(&names),
            )
        }
    }
}

/// The `help`s, one for each getter: return a reference, in the form the return type takes.
pub fn getter_returns_non_copy_helps(mistake: &GetterReturnsNonCopy) -> Vec<String> {
    mistake
        .getters
        .iter()
        .map(|getter| {
            format!(
                "return a reference, as `fn {}(&self) -> {}`",
                getter.method,
                borrowed_type(getter.borrow, &getter.return_ty),
            )
        })
        .collect()
}

/// Plans a getter trait whose owned returns are not `Copy` (`[CGP-E071]`), with a help for each
/// getter.
#[cgp_impl(new PlanGetterReturnsNonCopy)]
impl ClassPlanner<GetterReturnsNonCopy> {
    fn plan_class(&self, class: &GetterReturnsNonCopy) -> ClassPlan {
        ClassPlan {
            header: plan_getter_returns_non_copy(class),
            notes: Vec::new(),
            helps: getter_returns_non_copy_helps(class),
        }
    }

    fn span_policy(&self, _class: &GetterReturnsNonCopy) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
