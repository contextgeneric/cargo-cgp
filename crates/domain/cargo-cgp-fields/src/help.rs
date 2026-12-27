//! Helping with the causes in a struct's field.

use cargo_cgp_borrow_shape::borrowed_type;
use cargo_cgp_cause::{CauseHelper, CauseHelperComponent, Grouped, Help};
use cgp::prelude::*;

use crate::groups::{add_field_help, add_fields_group, derive_has_field_help, missing_field_lead};
use crate::{
    CopiedFieldFix, CopiedFieldNotCopy, Field, FieldIssue, FieldTyText, ReadSource, UnderivedFields,
};

/// Helps with a field that is missing or underived. Adding the field is left out where its type
/// cannot be written as it stands.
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
                    helps.push(match &fix.ty {
                        Some(FieldTyText::Writable(ty)) => {
                            Help::Grouped(add_field_help(owner, &format!("{name}: {ty}")))
                        }
                        Some(FieldTyText::OmitsLifetime(_)) => {
                            Help::Unwritable(add_fields_group(owner))
                        }
                        None => Help::Grouped(add_field_help(owner, name)),
                    });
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

/// The `help` for a field read by value whose type is not `Copy`. It borrows the field in its
/// type's borrowed form, or clones it with `CloneField` when the solver confirms `Clone`.
/// `CloneField` is not in the prelude, so the help names its `use`.
///
/// An argument that reads from another one keeps its `in`, since the attribute would otherwise
/// read the field from the context. The cause has the type of that argument and not its name, so
/// the help leaves the name open. Where the source is not known, the help writes no attribute.
fn copied_field_help(field: &str, field_ty: &str, fix: &CopiedFieldFix) -> String {
    let borrow = format!(
        "borrow the field, as `{field}: {}`",
        borrowed_type(fix.borrow, field_ty)
    );
    if !fix.clone {
        return borrow;
    }
    let clone = match fix.source {
        Some(ReadSource::Context) => {
            format!("clone it, as `#[implicit(CloneField)] {field}: {field_ty}`")
        }
        Some(ReadSource::Argument) => format!(
            "clone it and keep the `in`, as `#[implicit(CloneField in ...)] {field}: {field_ty}`"
        ),
        None => "clone it through `CloneField` in its `#[implicit]` attribute,".to_owned(),
    };
    format!("{borrow}, or {clone} with `use cgp::core::field::impls::CloneField;`")
}
