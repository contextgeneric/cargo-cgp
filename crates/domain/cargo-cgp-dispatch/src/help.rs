//! Helping with the causes in the payload of a dispatched variant.

use cargo_cgp_cause::{CauseHelper, CauseHelperComponent, Grouped, Help};
use cgp::prelude::*;

use crate::groups::{fieldless_variant_lead, implement_for_payload_help, payload_lead};
use crate::{FieldlessVariant, PayloadWithoutTrait};

/// Whether the printed type `payload` leaves a lifetime out, as `&str` and `Cow<'_, str>` do. A
/// struct cannot have a field of such a type, so a `help` does not write one.
///
/// It also holds for a function that takes a reference, as `fn(&str)`, which a field can have.
fn elides_lifetime(payload: &str) -> bool {
    let mut references = payload.split('&').skip(1);
    payload.contains("'_") || references.any(|referent| !referent.starts_with('\''))
}

/// The name of a struct that holds `payload` for `variant`: that of the variant, or a longer one
/// where `payload` names a type like the variant, since the struct would then hold itself.
///
/// Postcondition: `payload` does not name the result, unless it names a type of the longer name
/// too.
fn payload_struct_name(variant: &str, payload: &str) -> String {
    let mut names = payload.split(|c: char| !c.is_alphanumeric() && c != '_');
    if names.any(|name| name == variant) {
        format!("{variant}Payload")
    } else {
        variant.to_owned()
    }
}

/// Helps with a payload without the dispatched trait.
#[cgp_impl(new HelpPayloadWithoutTrait)]
impl CauseHelper<PayloadWithoutTrait> {
    fn cause_helps(&self, cause: &PayloadWithoutTrait) -> Vec<Help> {
        let PayloadWithoutTrait {
            payload,
            variant,
            trait_name,
            owner,
            fix,
        } = cause;
        if fix.local {
            let owner = owner.as_deref();
            let implement = implement_for_payload_help(trait_name, owner, payload);
            return vec![Help::Grouped(implement)];
        }
        let hold = if elides_lifetime(payload) {
            format!(
                "hold `{payload}` in a payload struct that the variant `{variant}` takes in its \
                 place, and implement `{trait_name}` for that struct"
            )
        } else {
            let name = payload_struct_name(variant, payload);
            format!(
                "hold `{payload}` in a payload struct, as `{variant}({name})` with \
                 `pub struct {name}(pub {payload});`, and implement `{trait_name}` for `{name}`"
            )
        };
        vec![Help::Whole(format!(
            "{hold}; an impl for `{payload}` conflicts with the macro's blanket impl"
        ))]
    }

    fn shared_lead(&self, cause: &PayloadWithoutTrait) -> Option<Grouped> {
        Some(payload_lead(&cause.trait_name, &cause.payload))
    }
}

/// Helps with a fieldless variant under a dispatch walk.
#[cgp_impl(new HelpFieldlessVariant)]
impl CauseHelper<FieldlessVariant> {
    fn cause_helps(&self, cause: &FieldlessVariant) -> Vec<Help> {
        let FieldlessVariant {
            variant,
            trait_name,
            ..
        } = cause;
        vec![Help::Whole(format!(
            "give the variant `{variant}` a payload, as `{variant}({variant})` with \
             `pub struct {variant};`, and implement `{trait_name}` for `{variant}`, or dispatch the \
             enum with `#[derive_dispatch]`; an impl for `Nil` conflicts with the macro's blanket \
             impl"
        ))]
    }

    fn shared_lead(&self, cause: &FieldlessVariant) -> Option<Grouped> {
        Some(fieldless_variant_lead(&cause.trait_name, &cause.variant))
    }
}
