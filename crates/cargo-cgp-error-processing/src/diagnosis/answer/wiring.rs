//! Naming the fieldless variant whose payload a missing path looks up.

use cgp::prelude::*;

use crate::diagnosis::cause::{FieldlessVariantNamer, FieldlessVariantNamerComponent};
use crate::diagnosis::leaf::MissingRedirectWiring;

/// Names the variant on a missing path that ends in `Nil`.
#[cgp_impl(new NameNilPayloadVariant)]
impl FieldlessVariantNamer<MissingRedirectWiring> {
    fn name_fieldless_variant(&self, cause: &mut MissingRedirectWiring, variant: &str) {
        let nil_payload = &mut cause.fix.nil_payload;
        if nil_payload.nil_key {
            nil_payload.variant = Some(variant.to_owned());
        }
    }
}
