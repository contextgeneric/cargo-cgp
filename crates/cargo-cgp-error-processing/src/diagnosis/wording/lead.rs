//! The one-sentence root-cause statement of a leaf, and the codes it carries.

use cgp::prelude::*;

use crate::code::{
    DEP_ASSOC_TYPE_MISMATCH, DEP_COPIED_FIELD_NOT_COPY, DEP_DATA_TRAIT_UNIMPLEMENTED,
    DEP_FIELD_ALREADY_SET, DEP_FIELD_NOT_OPTIONAL, DEP_FIELD_TYPE_MISMATCH, DEP_FIELDS_NOT_SET,
    DEP_MISSING_DELEGATE_ENTRY, DEP_MISSING_DISPATCH_ENTRY, DEP_MISSING_FIELD, DEP_MISSING_VARIANT,
    DEP_NOT_A_PROVIDER, DEP_ORDINARY_BOUND, DEP_PARTIAL_LACKS_DATA_TRAIT,
    DEP_PAYLOAD_WITHOUT_TRAIT, DEP_PROVIDER_FOR_OTHER_ARGUMENTS, DEP_SOURCE_WITHOUT_ERROR_KIND,
    DEP_UNBOUNDED_PARAMETER, DEP_UNIMPLEMENTED_ACCESSOR, DEP_VARIANT_ALREADY_EXTRACTED,
    DEP_VARIANT_TYPE_MISMATCH, DEP_VARIANTS_NOT_EXTRACTED, DEP_WIRING_WITHOUT_PROVIDER_FOR,
};
use crate::diagnosis::cause::{CanDescribeCause, HasLeafType};
use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DataTraitUnimplemented, Field, FieldAlreadySet,
    FieldIssue, FieldNotOptional, FieldTypeMismatch, FieldlessVariant, FieldsNotSet, Leaf,
    MissingDispatchEntry, MissingRedirectWiring, MissingVariant, MissingWiring, NotAProvider,
    PartialLacksDataTrait, PayloadWithoutTrait, ProviderForOtherArguments, SourceWithoutErrorKind,
    UnboundedParameter, UnderivedFields, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted, WiringWithoutProviderFor,
};
use crate::diagnosis::wording::{quoted_list, required_type};

/// What an associated type is called in a message: `abstract type` when it belongs to a CGP
/// abstract-type component (a context *chooses* its concrete type by wiring), and `associated type`
/// for any other trait, where no such choice exists.
pub fn assoc_type_noun(component: Option<&str>) -> &'static str {
    match component {
        Some(_) => "abstract type",
        None => "associated type",
    }
}

/// The statement that a context wires nothing for a key: a component marker for a plain missing
/// wiring, or a redirect path for an unterminated namespace lookup.
pub fn missing_wiring(context: &str, key: &str) -> String {
    format!("missing wiring for `{key}` on `{context}`")
}

/// The one sentence that states a root cause. It is the cause wherever the cause appears: the
/// headline of a block with this one cause, the `root cause:` line, and the tree's last entry
/// (see `cgp-knowledge-base/cargo-cgp/error-code.md`). A missing field, wiring, or table
/// entry names what is missing and where; a present field without `HasField` names the derive that
/// is missing, whose fix rides in a `help`; a projection mismatch names the type supplied and the
/// type required, as a provider for other arguments names the arguments its impls take and the one
/// the wiring gives; an extensible-data cause names the field or variant whose state the operation
/// does not allow, or the data trait a type lacks; a dispatched payload names its variant; an
/// ordinary bound keeps the compiler's wording.
pub fn root_cause_lead(leaf: &Leaf) -> String {
    match leaf {
        Leaf::Field(Field {
            name,
            owner,
            issue: FieldIssue::Missing,
            ..
        }) => format!("missing field `{name}` on `{owner}`"),
        Leaf::MissingWiring(MissingWiring {
            component, owner, ..
        }) => missing_wiring(owner, component),
        Leaf::MissingDispatchEntry(MissingDispatchEntry { key, table }) => {
            format!("missing entry for `{key}` in provider `{table}`")
        }
        Leaf::NotAProvider(NotAProvider {
            provider,
            provider_trait,
            ..
        }) => format!("`{provider}` is not a provider of `{provider_trait}`"),
        Leaf::ProviderForOtherArguments(ProviderForOtherArguments {
            provider,
            provider_trait,
            param,
            provided,
            required,
        }) => {
            // The context reads as the `for` of the `#[cgp_impl]` header that names it; a component
            // argument reads as the parameter it binds.
            let argument = |ty: &str| match param {
                Some(param) => format!("`{param} = {ty}`"),
                None => format!("`{ty}`"),
            };
            let provided: Vec<String> = provided.iter().map(|ty| argument(ty)).collect();
            let preposition = if param.is_some() { "with" } else { "for" };
            format!(
                "`{provider}` implements `{provider_trait}` only {preposition} {}, not {}",
                provided.join(" or "),
                argument(required)
            )
        }
        Leaf::MissingRedirectWiring(MissingRedirectWiring { path, context, .. }) => {
            missing_wiring(context, path)
        }
        Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
            component, owner, ..
        }) => format!("the wiring of `{component}` on `{owner}` has no `IsProviderFor` impl"),
        Leaf::UnboundedParameter(UnboundedParameter {
            param,
            trait_name,
            item,
        }) => format!("the type parameter `{param}` of `{item}` is not bounded by `{trait_name}`"),
        Leaf::Field(Field { name, owner, .. }) => {
            format!("`HasField` not derived for field `{name}` of `{owner}`")
        }
        Leaf::UnderivedFields(UnderivedFields { names, owner }) => {
            format!(
                "`HasField` not derived for fields {} of `{owner}`",
                quoted_list(names)
            )
        }
        Leaf::FieldTypeMismatch(FieldTypeMismatch {
            name,
            owner,
            expected,
            expected_normalized,
            actual,
        }) => {
            let required = required_type(expected, expected_normalized.as_deref());
            format!("field `{name}` on `{owner}` has type `{actual}`, but {required} is required")
        }
        Leaf::AssocTypeMismatch(AssocTypeMismatch {
            assoc,
            trait_name,
            owner,
            expected,
            expected_normalized,
            actual,
            component,
            ..
        }) => {
            let noun = assoc_type_noun(component.as_deref());
            let required = required_type(expected, expected_normalized.as_deref());
            format!(
                "{noun} `{assoc}` of `{trait_name}` on `{owner}` is `{actual}`, but {required} is required"
            )
        }
        Leaf::FieldAlreadySet(FieldAlreadySet { name, owner, .. }) => {
            format!("field `{name}` of `{owner}` is already set")
        }
        Leaf::FieldsNotSet(FieldsNotSet { names, owner, .. }) => match names.as_slice() {
            [one] => format!("field `{one}` of `{owner}` is not set"),
            _ => format!("fields {} of `{owner}` are not set", quoted_list(names)),
        },
        Leaf::MissingVariant(MissingVariant { name, owner, .. }) => {
            format!("missing variant `{name}` on `{owner}`")
        }
        Leaf::VariantsNotExtracted(VariantsNotExtracted { names, owner }) => match names.as_slice()
        {
            [one] => format!("variant `{one}` of `{owner}` is not extracted"),
            _ => format!(
                "variants {} of `{owner}` are not extracted",
                quoted_list(names)
            ),
        },
        Leaf::VariantTypeMismatch(VariantTypeMismatch {
            name,
            owner,
            expected,
            actual,
        }) => format!(
            "variant `{name}` on `{owner}` has type `{actual}`, but `{expected}` is required"
        ),
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner, trait_name, ..
        }) => format!("`{owner}` does not implement `{trait_name}`"),
        Leaf::VariantAlreadyExtracted(VariantAlreadyExtracted { name, owner }) => {
            format!("variant `{name}` of `{owner}` is already extracted")
        }
        Leaf::FieldNotOptional(FieldNotOptional { name, owner, .. }) => {
            format!("field `{name}` of `{owner}` is not optional")
        }
        Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
            kind,
            target,
            trait_name,
            ..
        }) => format!(
            "{} of `{target}` does not implement `{trait_name}`",
            kind.with_article()
        ),
        Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
            field,
            owner,
            field_ty,
            ..
        }) => format!(
            "the field `{field}` of `{owner}` is read by value, and `{field_ty}` is not `Copy`"
        ),
        Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind { source, .. }) => {
            format!("`{source}` has no error kind: it does not implement `core::error::Error`")
        }
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload,
            variant,
            trait_name,
            ..
        }) => format!(
            "the payload `{payload}` of the variant `{variant}` does not implement `{trait_name}`"
        ),
        Leaf::FieldlessVariant(FieldlessVariant {
            variant,
            trait_name,
            ..
        }) => format!(
            "the fieldless variant `{variant}` has no payload that implements `{trait_name}`"
        ),
        Leaf::Bound(Bound { summary, .. }) => {
            format!("the trait bound `{summary}` is not satisfied")
        }
    }
}

/// The `CGP-E1xx` code of a root-cause leaf, carried both by the tree's last entry and by the
/// `root cause:` line that names it. Each kind of leaf has its own code: a missing field, a
/// present-but-underived field, a missing delegate entry (plain or redirect), a missing dispatch
/// entry, a non-provider, a provider for other arguments, the two mismatch leaves (a field's value
/// type and any other associated type), each extensible-data cause, a wiring without
/// `IsProviderFor`, an unbounded type parameter, a dispatched payload without its trait, a copied
/// field that is not `Copy`, a source error without an error kind, and an ordinary trait bound.
pub fn dependency_leaf_code(leaf: &Leaf) -> &'static str {
    match leaf {
        Leaf::Field(Field {
            issue: FieldIssue::Missing,
            ..
        }) => DEP_MISSING_FIELD,
        Leaf::Field(_) | Leaf::UnderivedFields(_) => DEP_UNIMPLEMENTED_ACCESSOR,
        Leaf::MissingWiring(_) | Leaf::MissingRedirectWiring(_) => DEP_MISSING_DELEGATE_ENTRY,
        Leaf::MissingDispatchEntry(_) => DEP_MISSING_DISPATCH_ENTRY,
        Leaf::NotAProvider(_) => DEP_NOT_A_PROVIDER,
        Leaf::ProviderForOtherArguments(_) => DEP_PROVIDER_FOR_OTHER_ARGUMENTS,
        Leaf::WiringWithoutProviderFor(_) => DEP_WIRING_WITHOUT_PROVIDER_FOR,
        Leaf::UnboundedParameter(_) => DEP_UNBOUNDED_PARAMETER,
        Leaf::FieldTypeMismatch(_) => DEP_FIELD_TYPE_MISMATCH,
        Leaf::AssocTypeMismatch(_) => DEP_ASSOC_TYPE_MISMATCH,
        Leaf::FieldAlreadySet(_) => DEP_FIELD_ALREADY_SET,
        Leaf::FieldsNotSet(_) => DEP_FIELDS_NOT_SET,
        Leaf::MissingVariant(_) => DEP_MISSING_VARIANT,
        Leaf::VariantsNotExtracted(_) => DEP_VARIANTS_NOT_EXTRACTED,
        Leaf::VariantTypeMismatch(_) => DEP_VARIANT_TYPE_MISMATCH,
        Leaf::DataTraitUnimplemented(_) => DEP_DATA_TRAIT_UNIMPLEMENTED,
        Leaf::VariantAlreadyExtracted(_) => DEP_VARIANT_ALREADY_EXTRACTED,
        Leaf::FieldNotOptional(_) => DEP_FIELD_NOT_OPTIONAL,
        Leaf::PartialLacksDataTrait(_) => DEP_PARTIAL_LACKS_DATA_TRAIT,
        Leaf::CopiedFieldNotCopy(_) => DEP_COPIED_FIELD_NOT_COPY,
        Leaf::SourceWithoutErrorKind(_) => DEP_SOURCE_WITHOUT_ERROR_KIND,
        Leaf::PayloadWithoutTrait(_) | Leaf::FieldlessVariant(_) => DEP_PAYLOAD_WITHOUT_TRAIT,
        Leaf::Bound(_) => DEP_ORDINARY_BOUND,
    }
}

/// The terminal root-cause leaf as it appears in the dependency tree: its sentence with its code
/// prefixed. The `root cause:` note lead repeats the same text and code.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>)]
#[use_type(HasLeafType.Leaf)]
pub fn dependency_tree_leaf(&self, leaf: &Leaf) -> String {
    format!("[{}] {}", self.cause_code(leaf), self.describe_cause(leaf))
}
