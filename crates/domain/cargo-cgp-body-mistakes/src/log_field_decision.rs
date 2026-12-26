//! Deciding which log field has a type that cannot be logged (`[CGP-E083]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_facts::{
    CanNameItem, CanNameTypeParam, CanRecognizeMacroImpl, CanRenderTy, HasDefIdType, HasSpanType,
    HasTyType,
};
use cgp::prelude::*;

use crate::{
    BodySite, CanCheckFormatting, CanCheckLogValue, CanListLogCalls, CanReadWrittenAlias,
    HasBodySiteType, HasLogCallTypes, HasWrittenAliasType, LogCall, LogFieldForm,
    LogFieldNotLogValue, WrittenAlias,
};

/// The field of the log call at `caret` whose type is not a `LogValue`, or `None` when the error is
/// about something else.
///
/// Postcondition: `Some` only when exactly one of the fields at `caret` has a type that can be
/// read and is no `LogValue`, in the impl of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`.
/// The compiler reports one error for several such fields. A field whose type cannot be read is
/// passed over, so its own error is taken for the other field's.
#[cgp_fn]
#[uses(
    CanListLogCalls,
    CanCheckLogValue,
    CanRecognizeMacroImpl,
    LogFieldTypeForm
)]
#[use_type(
    HasSpanType.Span,
    HasTyType.Ty,
    HasBodySiteType.{open BodySite},
    HasLogCallTypes.{open LogCall},
)]
pub fn classify_log_field_not_log_value(&self, caret: Span) -> Option<LogFieldNotLogValue> {
    let calls: Vec<LogCall> = self.log_calls_at(caret);
    let fields = calls.iter().flat_map(|call| {
        let site: BodySite = call.site;
        call.fields.iter().map(move |field| (site, field))
    });
    // The check goes no further than the second field that fails.
    let mut failing = fields.filter_map(|(site, field)| {
        let ty: Ty = field.ty?;
        (!self.is_log_value(ty, site.function)).then_some((site, &field.key, ty))
    });
    let (site, key, ty) = failing.next()?;
    if failing.next().is_some() || !self.is_definition_impl(site.impl_did?) {
        return None;
    }
    let (ty, form) = self.log_field_type_form(ty, site.function)?;
    Some(LogFieldNotLogValue {
        field: key.clone(),
        ty,
        form,
    })
}

/// How the type `ty` of a field that `function` logs reads, and the form that decides its fix.
///
/// A type parameter is generic. An associated type of a type parameter is abstract, whatever its
/// trait is, and reads by its own name. `None` for an associated type of another type and for a
/// hidden type, on which no bound of the function can be written. Any other type is concrete.
#[cgp_fn]
#[uses(
    CanNameTypeParam,
    CanReadWrittenAlias,
    CanNameItem,
    CanRenderTy,
    CanCheckFormatting
)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasWrittenAliasType.{open WrittenAlias})]
pub fn log_field_type_form(&self, ty: Ty, function: DefId) -> Option<(String, LogFieldForm)> {
    let function = self.item_name(function);
    if let Some(name) = self.type_param_name(ty) {
        return Some((name, LogFieldForm::Generic { function }));
    }
    let alias: Option<WrittenAlias> = self.written_alias(ty);
    match alias {
        Some(WrittenAlias::Associated {
            item,
            trait_did,
            self_ty,
        }) => {
            self.type_param_name(self_ty)?;
            let trait_name = self.item_name(trait_did);
            Some((
                self.item_name(item),
                LogFieldForm::Abstract {
                    function,
                    trait_name,
                },
            ))
        }
        Some(WrittenAlias::Other) => None,
        None => Some((
            self.render_ty(ty),
            LogFieldForm::Concrete {
                debug: self.implements_debug(ty),
                display: self.implements_display(ty),
            },
        )),
    }
}
