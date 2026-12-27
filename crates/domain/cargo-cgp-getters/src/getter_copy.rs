//! The rustc-free model and wording for the getters that return a non-`Copy` field by value
//! (`[CGP-E071]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/getters.md`.

use cargo_cgp_borrow_shape::{BorrowShape, borrowed_type};
use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::GETTER_RETURNS_NON_COPY;

/// The getters whose owned returns are not `Copy`, of the `#[cgp_auto_getter]` or `#[cgp_getter]`
/// trait at an error, or of every such trait that one macro of the program writes there. The macro
/// copies an owned return through `copy_value`, which requires `Copy`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetterReturnsNonCopy {
    /// Each such getter, in the order of the traits and of their methods.
    pub getters: Vec<OwnedGetter>,
}

/// A getter whose owned return is not `Copy`, or may not be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedGetter {
    /// The getter method, e.g. `name`.
    pub method: String,
    /// Its parameters, as the trait declares them. The first is the value that holds the field.
    pub params: Vec<GetterParam>,
    /// Its return type, e.g. `String`.
    pub return_ty: String,
    /// The borrowed form of the return type, for the `help`.
    pub borrow: BorrowShape,
    /// The bounds that make the return type `Copy` once the trait declares them all. It is empty
    /// for a type that is not `Copy` in any case.
    pub missing_bounds: Vec<CopyBound>,
}

/// A bound on `Copy` that a getter trait can declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyBound {
    /// On a type parameter such as `Item`, or an abstract type such as `Self::Name`.
    Of(String),
    /// On the type of this name that the trait itself declares, such as `Title`.
    OwnType(String),
}

/// A parameter of a getter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetterParam {
    /// Its name, which is `self` for the receiver.
    pub name: String,
    /// Its type, e.g. `&Self` for the receiver `&self`.
    pub ty: String,
    /// Whether that type is a `&mut` reference.
    pub is_mut_ref: bool,
}

/// A getter's parameter as a signature writes it: `&mut self` for a receiver of the type
/// `&mut Self`, and `request: &Request` for another parameter. A receiver whose type has no such
/// short form keeps it, as `self: Box<Self>`.
pub fn param_text(param: &GetterParam) -> String {
    let short = param.ty.strip_suffix("Self").filter(|prefix| {
        let is_reference = prefix.starts_with('&') && prefix.ends_with(['&', ' ']);
        param.name == "self" && (prefix.is_empty() || is_reference)
    });
    match short {
        Some(prefix) => format!("{prefix}self"),
        None => format!("{}: {}", param.name, param.ty),
    }
}

/// The type that `getter` can return to lend its field.
///
/// Postcondition: the borrowed form of its return type. The macro lends the value of an `Option` as
/// the getter takes the value that holds the field, so behind a `&mut` it is `Option<&mut str>`.
pub fn lent_return(getter: &OwnedGetter) -> String {
    let is_mut_ref = getter.params.first().is_some_and(|param| param.is_mut_ref);
    match getter.borrow {
        BorrowShape::OptionStr if is_mut_ref => "Option<&mut str>".to_owned(),
        shape => borrowed_type(shape, &getter.return_ty),
    }
}

/// The change of the trait that declares each of `bounds`, or `None` without one.
pub fn declare_bounds_text(bounds: &[CopyBound]) -> Option<String> {
    let of: Vec<String> = bounds
        .iter()
        .filter_map(|bound| match bound {
            CopyBound::Of(ty) => Some(format!("{ty}: Copy")),
            CopyBound::OwnType(_) => None,
        })
        .collect();
    let noun = if of.len() == 1 { "bound" } else { "bounds" };
    let on_types =
        (!of.is_empty()).then(|| format!("declare the {noun} {} on the trait", quoted_list(&of)));
    let on_own = bounds.iter().filter_map(|bound| match bound {
        CopyBound::Of(_) => None,
        CopyBound::OwnType(name) => {
            Some(format!("add the bound `Copy` to the trait's `type {name}`"))
        }
    });
    let changes: Vec<String> = on_types.into_iter().chain(on_own).collect();
    (!changes.is_empty()).then(|| changes.join(" and "))
}

/// Plans the getters whose owned returns are not `Copy` (`[CGP-E071]`).
///
/// rustc's message names only the type that lacks `Copy`, at the macro's attribute. A type that a
/// bound can make `Copy` "may not be" so, as may the types of several getters with one such type.
///
/// Precondition: `getters` of the class is not empty.
#[cgp_impl(new PlanGetterReturnsNonCopy)]
#[default_impl(GetterReturnsNonCopy in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<GetterReturnsNonCopy> {
    fn plan_class(&self, mistake: &GetterReturnsNonCopy) -> ClassPlan {
        let header = match mistake.getters.as_slice() {
            [one] => {
                let verb = if one.missing_bounds.is_empty() {
                    "is not"
                } else {
                    "may not be"
                };
                format!(
                    "[{GETTER_RETURNS_NON_COPY}] the getter `{}` returns `{}` by value, and `{}` \
                     {verb} `Copy`",
                    one.method, one.return_ty, one.return_ty,
                )
            }
            many => {
                let names: Vec<String> = many.iter().map(|getter| getter.method.clone()).collect();
                let verb = if many.iter().all(|getter| getter.missing_bounds.is_empty()) {
                    "are not"
                } else {
                    "may not be"
                };
                format!(
                    "[{GETTER_RETURNS_NON_COPY}] the getters {} return fields by value whose types \
                     {verb} `Copy`",
                    quoted_list(&names),
                )
            }
        };
        ClassPlan {
            header,
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &GetterReturnsNonCopy) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with each getter whose owned return is not `Copy`: return a reference, in the form the
/// return type takes, or declare the bounds that let the macro copy the field.
#[cgp_impl(new HelpGetterReturnsNonCopy)]
#[default_impl(GetterReturnsNonCopy in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<GetterReturnsNonCopy> {
    fn class_helps(&self, mistake: &GetterReturnsNonCopy) -> Vec<String> {
        mistake
            .getters
            .iter()
            .map(|getter| {
                let params: Vec<String> = getter.params.iter().map(param_text).collect();
                let lend = format!(
                    "return a reference, as `fn {}({}) -> {}`",
                    getter.method,
                    params.join(", "),
                    lent_return(getter),
                );
                match declare_bounds_text(&getter.missing_bounds) {
                    Some(declare) => format!("{lend}, or {declare}"),
                    None => lend,
                }
            })
            .collect()
    }
}
