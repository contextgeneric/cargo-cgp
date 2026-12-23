//! Helping with the causes in extensible data.

use cgp::prelude::*;

use crate::diagnosis::cause::{CauseHelper, CauseHelperComponent};
use crate::diagnosis::leaf::{
    DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldsNotSet, MissingVariant,
    PartialLacksDataTrait, StepsFix, SuggestedCall,
};
use crate::diagnosis::wording::{Grouped, Help, data_trait_lead, derive_data_help};

/// Helps with a builder's field that is set twice.
#[cgp_impl(new HelpFieldAlreadySet)]
impl CauseHelper<FieldAlreadySet> {
    fn cause_helps(&self, cause: &FieldAlreadySet) -> Vec<Help> {
        let help = remove_step_help(&cause.name, &cause.steps);
        help.map(Help::Whole).into_iter().collect()
    }

    fn shared_lead(&self, _cause: &FieldAlreadySet) -> Option<Grouped> {
        None
    }
}

/// Helps with the fields that a builder does not hold yet.
#[cgp_impl(new HelpFieldsNotSet)]
impl CauseHelper<FieldsNotSet> {
    fn cause_helps(&self, cause: &FieldsNotSet) -> Vec<Help> {
        set_field_helps(&cause.steps).map(Help::Whole).collect()
    }

    fn shared_lead(&self, _cause: &FieldsNotSet) -> Option<Grouped> {
        None
    }
}

/// Helps with a variant that the enum does not declare.
#[cgp_impl(new HelpMissingVariant)]
impl CauseHelper<MissingVariant> {
    fn cause_helps(&self, cause: &MissingVariant) -> Vec<Help> {
        let similar = cause.similar.iter().map(|similar| {
            Help::Whole(format!(
                "a similar variant exists on `{}`: `{similar}`",
                cause.owner
            ))
        });
        similar.collect()
    }

    fn shared_lead(&self, _cause: &MissingVariant) -> Option<Grouped> {
        None
    }
}

/// Helps with a type that lacks a trait a data derive supplies.
#[cgp_impl(new HelpDataTraitUnimplemented)]
impl CauseHelper<DataTraitUnimplemented> {
    fn cause_helps(&self, cause: &DataTraitUnimplemented) -> Vec<Help> {
        let derive = cause.derive.iter();
        derive
            .map(|derive| Help::Grouped(derive_data_help(&cause.owner, derive)))
            .collect()
    }

    fn shared_lead(&self, cause: &DataTraitUnimplemented) -> Option<Grouped> {
        Some(data_trait_lead(&cause.owner, &cause.trait_name))
    }
}

/// Helps with a builder's field that is not held as optional.
#[cgp_impl(new HelpFieldNotOptional)]
impl CauseHelper<FieldNotOptional> {
    fn cause_helps(&self, cause: &FieldNotOptional) -> Vec<Help> {
        let convert = cause.convert.iter().map(|call| {
            Help::Whole(format!(
                "call `{}` on the builder first to hold each field as optional{}",
                call.method,
                trait_note(call)
            ))
        });
        convert.collect()
    }

    fn shared_lead(&self, _cause: &FieldNotOptional) -> Option<Grouped> {
        None
    }
}

/// Helps with a partial value given where its struct or enum belongs.
#[cgp_impl(new HelpPartialLacksDataTrait)]
impl CauseHelper<PartialLacksDataTrait> {
    fn cause_helps(&self, cause: &PartialLacksDataTrait) -> Vec<Help> {
        let Some(call) = &cause.replacement else {
            return Vec::new();
        };
        let replaced = call.replaces.iter().map(|replaces| {
            Help::Whole(format!(
                "call `{}` in place of `{replaces}` on {}{}",
                call.method,
                cause.kind.with_article(),
                trait_note(call)
            ))
        });
        replaced.collect()
    }

    fn shared_lead(&self, _cause: &PartialLacksDataTrait) -> Option<Grouped> {
        None
    }
}

/// The `help` for each unset field that a builder step sets: the step to run first, or before the
/// operation that needs the field, as ``set `config` first, with `build_config` ``.
fn set_field_helps(steps: &StepsFix) -> impl Iterator<Item = String> + '_ {
    let when = match &steps.before {
        Some(operation) => format!("before `{operation}`"),
        None => "first".to_owned(),
    };
    steps
        .fields
        .iter()
        .filter(|field| !field.steps.is_empty())
        .map(move |field| {
            format!(
                "set `{}` {when}, with {}",
                field.field,
                alternatives(&field.steps)
            )
        })
}

/// The `help` for a field set twice, naming the steps that set it, when at least two do. A
/// hand-written trait beside one step gets none, since the help would name only that step.
fn remove_step_help(name: &str, steps: &StepsFix) -> Option<String> {
    let field = steps.fields.iter().find(|field| field.field == name)?;
    (field.steps.len() >= 2).then(|| {
        format!(
            "remove one of the steps that set `{name}`: {}",
            alternatives(&field.steps)
        )
    })
}

/// Quoted names joined as alternatives: `` `a` ``, `` `a` or `b` ``, or `` `a`, `b`, or `c` ``.
fn alternatives(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("`{item}`")).collect();
    match quoted.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} or {b}"),
        [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),
    }
}

/// The import a `help`'s method needs, `, with `use cgp::…::Trait;` in scope`, since a data
/// trait is not in the prelude and the compiler's own import suggestion can name a path that does
/// not compile. Empty when no import path is known.
fn trait_note(call: &SuggestedCall) -> String {
    match &call.trait_path {
        Some(path) => format!(", with `use {path};` in scope"),
        None => String::new(),
    }
}
