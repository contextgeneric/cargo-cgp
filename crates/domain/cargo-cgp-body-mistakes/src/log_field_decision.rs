//! Deciding which log fields have a type that cannot be logged (`[CGP-E083]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_facts::{
    CanNameItem, CanNameTypeParam, CanPrintTy, CanRecognizeMacroImpl, CanRenderTy,
    GeneratedContext, HasDefIdType, HasSpanType, HasTyType,
};
use cargo_cgp_trait_misuse::is_instance_of_type;
use cgp::prelude::*;

use crate::{
    BodySite, CanCheckFormatting, CanCheckLogValue, CanListLogCalls, CanReadWrittenAlias,
    HasBodySiteType, HasLogCallTypes, HasWrittenAliasType, LogCall, LogFieldForm,
    LogFieldNotLogValue, WrittenAlias,
};

/// The fields of one type, which is no `LogValue`, that one function logs.
struct FailingFields<Site, Ty> {
    /// The place of the first field.
    site: Site,
    ty: Ty,
    keys: Vec<String>,
    /// Whether each field's value is the variable of its key.
    keys_are_variables: bool,
}

/// The fields of the log call at `caret` that an error on the type `reported` is about, or `None`
/// when it is about something else.
///
/// The compiler gives one error at the caret for each type that is no `LogValue`, whatever number
/// of fields have it, and `reported` is its text for the type.
///
/// Postcondition: `Some` only when a field at `caret` has a type that can be read and is no
/// `LogValue`, in the impl of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`. The type is
/// `reported`, or the only one that the error can be about: every field at `caret` can be read, and
/// no field of another type fails. The report then has every field of the type in that function.
///
/// A field whose type prints otherwise than `reported` keeps the compiler's error beside one of
/// another type. That holds for a wrapper, as `Box<User>`, whose error is on `User`.
#[cgp_fn]
#[uses(
    CanListLogCalls,
    CanCheckLogValue,
    CanRecognizeMacroImpl,
    CanPrintTy,
    GeneratedContext,
    LogFieldTypeForm
)]
#[use_type(
    HasSpanType.Span,
    HasTyType.Ty,
    HasBodySiteType.{open BodySite},
    HasLogCallTypes.{open LogCall},
)]
pub fn classify_log_field_not_log_value(
    &self,
    caret: Span,
    reported: &str,
) -> Option<LogFieldNotLogValue> {
    let calls: Vec<LogCall> = self.log_calls_at(caret);
    let mut failing: Vec<FailingFields<BodySite, Ty>> = Vec::new();
    let mut is_all_read = true;
    for call in &calls {
        let site: BodySite = call.site;
        for field in &call.fields {
            let Some(ty) = field.ty else {
                is_all_read = false;
                continue;
            };
            if self.is_log_value(ty, site.function) {
                continue;
            }
            let mut found = failing.iter_mut();
            match found.find(|of| of.site.function == site.function && of.ty == ty) {
                Some(of) => {
                    // A macro of the program can repeat a call with its keys.
                    if !of.keys.contains(&field.key) {
                        of.keys.push(field.key.clone());
                    }
                    of.keys_are_variables &= field.is_variable_of_key;
                }
                None => failing.push(FailingFields {
                    site,
                    ty,
                    keys: vec![field.key.clone()],
                    keys_are_variables: field.is_variable_of_key,
                }),
            }
        }
    }
    let FailingFields {
        site,
        ty,
        keys,
        keys_are_variables,
    } = if is_all_read && failing.len() == 1 {
        failing.pop()?
    } else {
        failing.into_iter().find(|of| {
            // The compiler's text can hold the name of a lifetime, which is not compared.
            is_instance_of_type(reported, &self.print_ty(of.ty), &[])
        })?
    };
    let impl_did = site.impl_did?;
    if !self.is_definition_impl(impl_did) {
        return None;
    }
    let context = self.generated_context(impl_did).map(|(context, _)| context);
    let (ty, form) = self.log_field_type_form(ty, site.function, context)?;
    let mut keys = keys.into_iter();
    Some(LogFieldNotLogValue {
        field: keys.next()?,
        other_fields: keys.collect(),
        ty,
        form,
        keys_are_variables,
    })
}

/// How the type `ty` of a field that `function` logs reads, and the form that decides its fix.
/// `context` is the type parameter that stands for the context, where there is one.
///
/// A type parameter is generic, and one of an `impl Trait` has no name. An associated type of a
/// type parameter is abstract, whatever its trait is, and reads by its own name. Only one of
/// `context` has a trait to bound it by. `None` for an associated type of another type and for a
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
pub fn log_field_type_form(
    &self,
    ty: Ty,
    function: DefId,
    context: Option<Ty>,
) -> Option<(String, LogFieldForm)> {
    let function = self.item_name(function);
    if let Some(name) = self.type_param_name(ty) {
        // The compiler names the parameter of an `impl Trait` by the whole type.
        let is_named = !name.starts_with("impl ");
        return Some((name, LogFieldForm::Generic { function, is_named }));
    }
    let alias: Option<WrittenAlias> = self.written_alias(ty);
    match alias {
        Some(WrittenAlias::Associated {
            item,
            trait_did,
            self_ty,
        }) => {
            self.type_param_name(self_ty)?;
            let is_of_context = context == Some(self_ty);
            let trait_name = is_of_context.then(|| self.item_name(trait_did));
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
