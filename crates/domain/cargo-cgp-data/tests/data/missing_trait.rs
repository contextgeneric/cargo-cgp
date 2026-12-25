//! The cause that a missing trait of extensible data is, over a program given as lists.

use cargo_cgp_data::{
    CanNameDataCause as _, DataLeaf, DataTraitUnimplemented, PartialLacksDataTrait, SuggestedCall,
};
use cargo_cgp_partial::Marker;
use cargo_cgp_partial::PartialKind::{Builder, Extractor};

use super::fact_cx::TestTy::{Named, Partial, Symbol};
use super::fact_cx::{TestBound, TestFactCx, bound, mismatch};

/// The requirement that the extractor of `Shape` has an extractor itself.
fn nested() -> TestBound {
    let extractor = Partial(Extractor, "Shape");
    bound(extractor, "HasExtractor", extractor)
}

// Property: a type without a trait that a derive implements names the trait, with the derive only
//   where the type can gain it.
#[test]
fn a_missing_trait_has_the_derive_that_applies() {
    let cx = TestFactCx {
        derivable: vec![("Shape", "ExtractField"), ("Shape", "HasFields")],
        ..TestFactCx::default()
    };
    for (owner, trait_name, derive) in [
        ("Shape", "HasExtractor", Some("ExtractField")),
        ("Shape", "HasFields", Some("HasFields")),
        ("Shape", "FromVariant", None),
        ("u8", "HasExtractor", None),
    ] {
        let expected = DataLeaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner: owner.to_owned(),
            trait_name: trait_name.to_owned(),
            derive: derive.map(str::to_owned),
        });
        let unmet = bound(Named(owner), trait_name, Symbol("Circle"));
        let found = cx.data_cause(unmet, None, None);
        assert_eq!(found, Some(expected), "`{trait_name}` of `{owner}`");
    }
}

// Property: a trait that no derive implements has no cause, on a partial value either, and neither
//   has one that is no trait of extensible data.
#[test]
fn a_trait_without_a_derive_is_passed_on() {
    let cx = TestFactCx::default();
    for owner in [Named("Shape"), Partial(Extractor, "Shape")] {
        for trait_name in ["CanUpcast", "Clone"] {
            let unmet = bound(owner, trait_name, owner);
            assert_eq!(cx.data_cause(unmet, None, None), None, "{unmet:?}");
        }
    }
}

// Property: a partial value without the trait is named by its kind, and building a variant of one
//   counts as any other trait, whatever its tag names.
#[test]
fn a_partial_value_is_named_by_its_kind() {
    let cx = TestFactCx {
        impls: vec![("FromVariant", "Shape")],
        ..TestFactCx::default()
    };
    for (kind, trait_name, tag) in [
        (Builder, "HasFields", Symbol("Circle")),
        (Extractor, "FromVariant", Symbol("Circle")),
        (Extractor, "FromVariant", Named("u8")),
    ] {
        let expected = DataLeaf::PartialLacksDataTrait(PartialLacksDataTrait {
            kind,
            target: "Shape".to_owned(),
            trait_name: trait_name.to_owned(),
            replacement: None,
        });
        let unmet = bound(Partial(kind, "Shape"), trait_name, tag);
        assert_eq!(cx.data_cause(unmet, None, None), Some(expected));
    }
}

// Property: a partial value gets the call for one exactly when the obligation above is an operation
//   on the same value that has such a call, the call holds, and both have a method to name.
#[test]
fn a_partial_value_gets_the_call_for_one() {
    let extractor = Partial(Extractor, "Shape");
    let call = SuggestedCall {
        method: "downcast_fields".to_owned(),
        replaces: Some("downcast".to_owned()),
        trait_path: Some("cgp::CanDowncastFields".to_owned()),
    };
    let holding = TestFactCx {
        holding: vec!["CanDowncastFields"],
        ..TestFactCx::default()
    };
    let failing = TestFactCx::default();
    let without = |trait_name| TestFactCx {
        holding: vec!["CanDowncastFields"],
        without_method: vec![trait_name],
        ..TestFactCx::default()
    };
    let [nameless, replacing_none] = ["CanDowncastFields", "CanDowncast"].map(without);
    let downcast = bound(extractor, "CanDowncast", Named("Round"));
    let on_another = bound(Partial(Extractor, "Round"), "CanDowncast", Named("Round"));
    let upcast = bound(extractor, "CanUpcast", Named("Round"));
    let clone = bound(extractor, "Clone", Named("Round"));
    for (cx, parent, expected) in [
        (&holding, Some(downcast), Some(call)),
        (&failing, Some(downcast), None),
        (&nameless, Some(downcast), None),
        (&replacing_none, Some(downcast), None),
        (&holding, Some(on_another), None),
        (&holding, Some(upcast), None),
        (&holding, Some(clone), None),
        (&holding, None, None),
    ] {
        let found = cx.data_cause(nested(), parent, None);
        let Some(DataLeaf::PartialLacksDataTrait(cause)) = found else {
            panic!("an extractor has no extractor: {found:?}");
        };
        assert_eq!(cause.replacement, expected, "below {parent:?}");
    }
}

// Property: an associated type of another type is a cause here only for an update of a field and
//   for the payload of a variant that an enum is built from.
#[test]
fn another_associated_type_is_passed_on() {
    let cx = TestFactCx {
        members: vec![("Circle", Marker::Void), ("Square", Marker::Present)],
        ..TestFactCx::default()
    };
    let extractor = Partial(Extractor, "Shape");
    let builder = Partial(Builder, "Shape");
    for (owner, trait_name) in [
        (builder, "FinalizeBuild"),
        (extractor, "ExtractField"),
        (extractor, "FinalizeExtract"),
        (extractor, "FromVariant"),
        (extractor, "HasExtractor"),
        (Named("Shape"), "HasFields"),
    ] {
        let met = bound(owner, trait_name, Symbol("Circle"));
        let mismatch = mismatch(met, "Value", Named("u8"));
        assert!(
            cx.data_cause(met, None, None).is_some(),
            "`{trait_name}` of {owner:?} without a mismatch"
        );
        let found = cx.data_cause(met, None, Some(&mismatch));
        assert_eq!(found, None, "`{trait_name}` of {owner:?}");
    }
}
