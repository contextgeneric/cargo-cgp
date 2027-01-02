//! The sentences and the codes of causes in a bound.

use cargo_cgp_bounds::{AbstractTypeBound, AssocTypeMismatch, Bound};

use super::support::{Leaf, cause_code, dependency_tree_leaf};

// Property: an abstract type of the wrong type has the sentence and the code that the error-code
//   catalog's `CGP-E116` gives it, and an ordinary bound keeps the compiler's phrasing, under
//   `CGP-E117`.
#[test]
fn a_mismatch_and_a_bound_have_their_sentences_and_codes() {
    assert_eq!(
        dependency_tree_leaf(&Leaf::AssocTypeMismatch(AssocTypeMismatch {
            assoc: "Error".to_owned(),
            trait_name: "HasErrorType".to_owned(),
            owner: "App".to_owned(),
            expected: "AppError".to_owned(),
            expected_normalized: None,
            actual: "String".to_owned(),
            component: Some("ErrorTypeProviderComponent".to_owned()),
            dispatch: None,
        })),
        "[CGP-E116] abstract type `Error` of `HasErrorType` on `App` is `String`, but `AppError` is required"
    );
    // An ordinary bound keeps the compiler's phrasing, under its own code.
    assert_eq!(
        dependency_tree_leaf(&Leaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: None,
        })),
        "[CGP-E117] the trait bound `f64: Eq` is not satisfied"
    );
    assert_eq!(
        cause_code(&Leaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: None,
        })),
        "CGP-E117"
    );
}

// Property: a type that misses a bound of its abstract type is stated with the abstract type, the
//   context, and the bound, and the own key of the abstract type is called so (the error-code
//   catalog's `CGP-E134`).
#[test]
fn a_type_without_a_bound_is_stated_with_its_abstract_type() {
    let bound_to = |ty: &str, is_own_key| {
        dependency_tree_leaf(&Leaf::AbstractTypeBound(AbstractTypeBound {
            name: "Scalar".to_owned(),
            trait_name: "HasScalarType".to_owned(),
            context: "App".to_owned(),
            ty: ty.to_owned(),
            required: "Copy".to_owned(),
            is_own_key,
        }))
    };
    assert_eq!(
        bound_to("String", false),
        "[CGP-E134] the abstract type `Scalar` of `HasScalarType` is bound to `String` on `App`, \
         but it requires `Copy`"
    );
    assert_eq!(
        bound_to("ScalarTypeProviderComponent", true),
        "[CGP-E134] the abstract type `Scalar` of `HasScalarType` is bound to its own key \
         `ScalarTypeProviderComponent` on `App`, but it requires `Copy`"
    );
}
