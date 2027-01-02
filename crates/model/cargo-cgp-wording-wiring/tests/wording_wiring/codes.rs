//! The `CGP-E` codes of every crate that words a message, together.
//!
//! The specification is the scheme in the error-code catalog
//! (`cgp-knowledge-base/cargo-cgp/error-code.md`). The code of a new class of mistake joins the
//! list here by hand, since no table holds the codes. A new root cause whose code is not listed
//! fails a test.

use std::collections::BTreeSet;

use cargo_cgp_body_mistakes::{
    LOG_FIELD_NOT_LOG_VALUE, QUESTION_MARK_ON_FOREIGN_ERROR, UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
};
use cargo_cgp_bounds::{
    DEP_ABSTRACT_TYPE_BOUND, DEP_ASSOC_TYPE_MISMATCH, DEP_ORDINARY_BOUND, DEP_UNBOUNDED_PARAMETER,
};
use cargo_cgp_builder_mistakes::COMPOSITE_STEP_OUT_OF_ORDER;
use cargo_cgp_cause::{
    DEP_CONSUMER_TRAIT_IMPL, DEP_DISPATCH_STEP, DEP_PROVIDER_TRAIT_IMPL, DEP_REDIRECT_LOOKUP,
    DEP_TRAIT_IMPL,
};
use cargo_cgp_check_tables::{
    CHECK_AT_UNIT_PARAMETERS, CHECK_OF_NON_COMPONENT, DUPLICATE_CHECK, DUPLICATE_CHECK_TRAIT,
};
use cargo_cgp_data::{
    DEP_DATA_TRAIT_UNIMPLEMENTED, DEP_FIELD_ALREADY_SET, DEP_FIELD_NOT_OPTIONAL,
    DEP_FIELDS_ARE_OPTIONAL, DEP_FIELDS_NOT_SET, DEP_MISSING_VARIANT, DEP_PARTIAL_LACKS_DATA_TRAIT,
    DEP_VARIANT_ALREADY_EXTRACTED, DEP_VARIANT_TYPE_MISMATCH, DEP_VARIANTS_NOT_EXTRACTED,
};
use cargo_cgp_diagnosis_plan::{
    ABSTRACT_TYPE_BOUND, ABSTRACT_TYPE_MISMATCH, BUILDER_STEP_UNIMPLEMENTED,
    CONSUMER_TRAIT_UNIMPLEMENTED, DATA_OPERATION_UNIMPLEMENTED, FIELD_TYPE_MISMATCH,
    WRAPPER_TRAIT_UNIMPLEMENTED,
};
use cargo_cgp_dispatch::DEP_PAYLOAD_WITHOUT_TRAIT;
use cargo_cgp_dispatch_overlaps::AUTO_DISPATCH_OVERLAP;
use cargo_cgp_entry_generics::{
    ENTRY_PARAMETERS_NOT_IN_KEY, GENERIC_DEFAULT_IMPL, LOOP_KEY_WITHOUT_VARIABLE,
};
use cargo_cgp_errors::DEP_SOURCE_WITHOUT_ERROR_KIND;
use cargo_cgp_fields::{
    DEP_COPIED_FIELD_NOT_COPY, DEP_FIELD_TYPE_MISMATCH, DEP_MISSING_FIELD,
    DEP_UNIMPLEMENTED_ACCESSOR,
};
use cargo_cgp_getters::GETTER_RETURNS_NON_COPY;
use cargo_cgp_providers::{
    DEP_NOT_A_PROVIDER, DEP_PROVIDER_FOR_OTHER_ARGUMENTS, DEP_WIRING_WITHOUT_PROVIDER_FOR,
};
use cargo_cgp_rewrite::PROVIDER_TRAIT_UNIMPLEMENTED;
use cargo_cgp_trait_misuse::{
    CONSUMER_TRAIT_IN_PROVIDER_BOUND, CONSUMER_TRAIT_IN_PROVIDER_IMPL, NON_CGP_TRAIT_IN_CGP_IMPL,
    PROVIDER_IMPL_WITHOUT_MACRO, PROVIDER_TRAIT_IN_USES,
};
use cargo_cgp_undeclared_requirements::{ABSTRACT_TYPE_NOT_IMPORTED, UNDECLARED_REQUIREMENT};
use cargo_cgp_undeclared_traits::{INNER_PROVIDER_NOT_IMPORTED, UNDECLARED_TRAIT};
use cargo_cgp_wiring::{DEP_MISSING_DELEGATE_ENTRY, DEP_MISSING_DISPATCH_ENTRY};
use cargo_cgp_wiring_conflicts::{
    DUPLICATE_REDIRECT, DUPLICATE_WIRING, MULTIPLE_NAMESPACES, ORPHAN_FOREIGN_NAMESPACE,
    OVERLAPPING_WIRING, REDIRECT_COLLISION,
};
use cargo_cgp_wiring_names::{
    CGP_IMPL_PROVIDER_NOT_DECLARED, COMPONENT_NOT_IMPORTED, CONSUMER_TRAIT_AS_KEY,
    DERIVED_COMPONENT_NAME, KEY_NAMES_NO_COMPONENT, PATH_TYPE_NOT_DECLARED, PROVIDER_NOT_DECLARED,
    STATEMENT_ON_OTHER_KEY,
};
use cargo_cgp_wiring_overflow::{GROWING_LOOKUP, WIRING_CYCLE};

use super::leaf_operations::every_leaf;
use super::support::cause_code;

/// The code of each class of mistake and of failure, which starts a main message.
const HEADLINE_CODES: &[&str] = &[
    PROVIDER_TRAIT_UNIMPLEMENTED,
    CONSUMER_TRAIT_UNIMPLEMENTED,
    WRAPPER_TRAIT_UNIMPLEMENTED,
    FIELD_TYPE_MISMATCH,
    ABSTRACT_TYPE_MISMATCH,
    ABSTRACT_TYPE_BOUND,
    DATA_OPERATION_UNIMPLEMENTED,
    BUILDER_STEP_UNIMPLEMENTED,
    WIRING_CYCLE,
    GROWING_LOOKUP,
    DUPLICATE_WIRING,
    OVERLAPPING_WIRING,
    MULTIPLE_NAMESPACES,
    REDIRECT_COLLISION,
    DUPLICATE_REDIRECT,
    ORPHAN_FOREIGN_NAMESPACE,
    DUPLICATE_CHECK,
    DUPLICATE_CHECK_TRAIT,
    CHECK_AT_UNIT_PARAMETERS,
    CHECK_OF_NON_COMPONENT,
    LOOP_KEY_WITHOUT_VARIABLE,
    GENERIC_DEFAULT_IMPL,
    ENTRY_PARAMETERS_NOT_IN_KEY,
    AUTO_DISPATCH_OVERLAP,
    UNDECLARED_TRAIT,
    INNER_PROVIDER_NOT_IMPORTED,
    CONSUMER_TRAIT_IN_PROVIDER_IMPL,
    NON_CGP_TRAIT_IN_CGP_IMPL,
    CONSUMER_TRAIT_IN_PROVIDER_BOUND,
    PROVIDER_TRAIT_IN_USES,
    PROVIDER_IMPL_WITHOUT_MACRO,
    ABSTRACT_TYPE_NOT_IMPORTED,
    UNDECLARED_REQUIREMENT,
    CGP_IMPL_PROVIDER_NOT_DECLARED,
    CONSUMER_TRAIT_AS_KEY,
    STATEMENT_ON_OTHER_KEY,
    COMPONENT_NOT_IMPORTED,
    KEY_NAMES_NO_COMPONENT,
    PROVIDER_NOT_DECLARED,
    PATH_TYPE_NOT_DECLARED,
    DERIVED_COMPONENT_NAME,
    GETTER_RETURNS_NON_COPY,
    COMPOSITE_STEP_OUT_OF_ORDER,
    QUESTION_MARK_ON_FOREIGN_ERROR,
    UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
    LOG_FIELD_NOT_LOG_VALUE,
];

/// The code of each step of a dependency chain, and of each root cause that one ends at.
const ENTRY_CODES: &[&str] = &[
    DEP_CONSUMER_TRAIT_IMPL,
    DEP_PROVIDER_TRAIT_IMPL,
    DEP_REDIRECT_LOOKUP,
    DEP_TRAIT_IMPL,
    DEP_DISPATCH_STEP,
    DEP_MISSING_FIELD,
    DEP_UNIMPLEMENTED_ACCESSOR,
    DEP_FIELD_TYPE_MISMATCH,
    DEP_COPIED_FIELD_NOT_COPY,
    DEP_MISSING_DELEGATE_ENTRY,
    DEP_MISSING_DISPATCH_ENTRY,
    DEP_NOT_A_PROVIDER,
    DEP_PROVIDER_FOR_OTHER_ARGUMENTS,
    DEP_WIRING_WITHOUT_PROVIDER_FOR,
    DEP_ASSOC_TYPE_MISMATCH,
    DEP_ABSTRACT_TYPE_BOUND,
    DEP_ORDINARY_BOUND,
    DEP_UNBOUNDED_PARAMETER,
    DEP_FIELD_ALREADY_SET,
    DEP_FIELDS_NOT_SET,
    DEP_MISSING_VARIANT,
    DEP_VARIANTS_NOT_EXTRACTED,
    DEP_VARIANT_TYPE_MISMATCH,
    DEP_DATA_TRAIT_UNIMPLEMENTED,
    DEP_VARIANT_ALREADY_EXTRACTED,
    DEP_FIELD_NOT_OPTIONAL,
    DEP_PARTIAL_LACKS_DATA_TRAIT,
    DEP_FIELDS_ARE_OPTIONAL,
    DEP_PAYLOAD_WITHOUT_TRAIT,
    DEP_SOURCE_WITHOUT_ERROR_KIND,
];

// Property: no two constants give one code (the catalog's scheme, in which a code names one class
//   or one entry of the tree).
#[test]
fn every_code_is_unique() {
    let mut seen = BTreeSet::new();
    for code in HEADLINE_CODES.iter().chain(ENTRY_CODES) {
        assert!(seen.insert(code), "{code} is declared twice");
    }
}

// Property: a code is `CGP-E` with three digits, whose first is 0 for a main message and 1 for an
//   entry of the dependency tree (the catalog's scheme).
#[test]
fn a_code_says_what_it_classifies() {
    for (codes, family) in [(HEADLINE_CODES, "CGP-E0"), (ENTRY_CODES, "CGP-E1")] {
        for code in codes {
            let number = code.strip_prefix(family).unwrap_or_default();
            assert!(
                number.len() == 2 && number.bytes().all(|digit| digit.is_ascii_digit()),
                "{code} is not a code of the family {family}"
            );
        }
    }
}

// Property: for all kinds of root cause, its code is one of the listed ones.
#[test]
fn every_root_cause_has_a_listed_code() {
    for leaf in every_leaf() {
        let code = cause_code(&leaf);
        assert!(ENTRY_CODES.contains(&code), "{code} of {leaf:?}");
    }
}
