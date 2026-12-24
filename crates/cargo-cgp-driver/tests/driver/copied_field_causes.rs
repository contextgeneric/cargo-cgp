//! The causes that an owned `#[implicit]` read states at its getter, over fields that the compiler
//! built.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::ResolveCache;
use cargo_cgp_fields::{
    CanNameCopiedField as _, CopiedFieldFix, CopiedFieldNotCopy, FieldTypeMismatch,
};
use cargo_cgp_leaf::Leaf;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, TyCtxt, Upcast as _};

use crate::driver::causes::{Unmet, cause_of, obligation};
use crate::driver::subject::{trait_named, with_subject};

/// `App` holds a field that is `Clone` alone and one that is neither, and `Building` is a builder
/// of it that holds the first. `own` has the program's own types of the getters' names.
const SHOP: &str = "use cgp::core::component::UseContext;\n\
                    use cgp::core::field::impls::{CloneField, CopyField, UseField};\n\
                    use cgp::core::field::traits::{BuildField, HasBuilder, ValueGetter};\n\
                    pub struct Handle;\n\
                    #[derive(CgpData)]\n\
                    pub struct App { pub name: String, pub handle: Handle }\n\
                    pub type Building = <<App as HasBuilder>::Builder as BuildField<Symbol!(\"name\")>>::Output;\n\
                    #[cgp_type]\n\
                    pub trait HasUnitType { type Unit; }\n\
                    delegate_components! { App { UnitTypeProviderComponent: UseType<String> } }\n\
                    pub trait Rare {}\n\
                    pub mod own {\n\
                        pub struct CopyField<G>(pub core::marker::PhantomData<G>);\n\
                        pub struct UseContext;\n\
                    }";

/// An owned read of the field `name` of `App`, as its getter's obligation.
const READ: &str = "CopyField<UseContext>, App, Symbol!(\"name\")";

/// The cause that the obligation `node` of a getter states, where the requirements `failing` fail.
fn copied_field_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    node: ty::TraitRef<'tcx>,
    failing: &[ty::PolyTraitClause<'tcx>],
) -> Option<Leaf> {
    let cache = ResolveCache::default();
    let cx = RustcCx { tcx, cache: &cache };
    let cause = cx.copied_field_not_copy(node, failing)?;
    Some(Leaf::CopiedFieldNotCopy(cause))
}

/// The cause at the getter `getter`, an obligation of `ValueGetter`, where the obligations that
/// `failing` lists fail, each a trait and its type.
fn cause_at(getter: &str, failing: &[(&str, &str)]) -> Option<Leaf> {
    let types: Vec<_> = failing.iter().map(|(_, ty)| format!("{ty},")).collect();
    let params = if types.concat().contains("Unknown") {
        "<Unknown>"
    } else {
        ""
    };
    let alias = format!("Subject{params} = (({getter}), ({}))", types.concat());
    let mut found = None;
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let parts = tuple.tuple_fields();
        let node = obligation(cx, "ValueGetter", parts[0].tuple_fields());
        let clauses: Vec<ty::PolyTraitClause<'_>> = failing
            .iter()
            .zip(parts[1].tuple_fields())
            .map(|(&(name, _), ty)| {
                // The clause keeps an associated type that it names, as the getter's impl does.
                let trait_did = trait_named(cx.tcx, name);
                let clause = ty::TraitRef::new(cx.tcx, trait_did, [ty]);
                ty::Binder::dummy(clause).upcast(cx.tcx)
            })
            .collect();
        found = with_forced_trimmed_paths!(copied_field_leaf(cx.tcx, node, &clauses));
    });
    found
}

/// The cause of a field of `App` that is read by value and is not `Copy`.
fn not_copy(field: &str, field_ty: &str, borrow: BorrowShape, clone: bool) -> Option<Leaf> {
    Some(Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
        field: field.to_owned(),
        owner: "App".to_owned(),
        field_ty: field_ty.to_owned(),
        fix: CopiedFieldFix { borrow, clone },
    }))
}

// Property: a read whose `Copy` bound alone fails names the field with its type, and whether the
//   type can be cloned. A type that goes through the wiring is named as what it reduces to.
#[test]
fn a_read_of_a_field_that_is_not_copy_names_the_field() {
    let name = not_copy("name", "String", BorrowShape::Str, true);
    assert_eq!(cause_at(READ, &[("Copy", "String")]), name);
    let reduced = [("Copy", "<App as HasUnitType>::Unit")];
    assert_eq!(cause_at(READ, &reduced), name);
    let read = "CopyField<UseContext>, App, Symbol!(\"handle\")";
    let handle = not_copy("handle", "Handle", BorrowShape::Ref, false);
    assert_eq!(cause_at(read, &[("Copy", "Handle")]), handle);
}

// Property: a read on a builder names the struct that it builds.
#[test]
fn a_read_on_a_builder_names_its_struct() {
    let read = "CopyField<UseContext>, Building, Symbol!(\"name\")";
    let name = not_copy("name", "String", BorrowShape::Str, true);
    assert_eq!(cause_at(read, &[("Copy", "String")]), name);
}

// Property: the read states no cause unless `Copy` is the one bound that fails, on a type that is
//   known.
#[test]
fn a_read_states_no_other_cause() {
    for failing in [
        &[][..],
        &[("Copy", "String"), ("Rare", "String")],
        &[("Rare", "String")],
        &[("Copy", "Unknown")],
        &[("Copy", "Vec<Unknown>")],
        &[("Copy", "<Handle as HasUnitType>::Unit")],
    ] {
        assert_eq!(cause_at(READ, failing), None, "{failing:?}");
    }
}

// Property: only CGP's `CopyField` over `UseContext` reads the field that its tag spells. Another
//   getter, a program's own type of either name, and a tag that spells no name state no cause.
#[test]
fn only_a_copied_read_of_the_named_field_counts() {
    for getter in [
        "CloneField<UseContext>, App, Symbol!(\"name\")",
        "CopyField<UseField<Symbol!(\"name\")>>, App, Symbol!(\"name\")",
        "CopyField<u8>, App, Symbol!(\"name\")",
        "own::CopyField<UseContext>, App, Symbol!(\"name\")",
        "CopyField<own::UseContext>, App, Symbol!(\"name\")",
        "u8, App, Symbol!(\"name\")",
        "CopyField<UseContext>, App, u8",
    ] {
        assert_eq!(cause_at(getter, &[("Copy", "String")]), None, "`{getter}`");
    }
}

// Property: another trait than `ValueGetter` is no read, one with the same arguments included.
#[test]
fn another_trait_is_no_read() {
    let alias = format!("Subject = ({READ}, String)");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let copy = trait_named(cx.tcx, "Copy");
        let clause = ty::Binder::dummy(ty::TraitRef::new(cx.tcx, copy, [types[3]])).upcast(cx.tcx);
        for (name, counts) in [("ValueGetter", true), ("FieldGetter", false)] {
            let node = obligation(cx, name, &types[..3]);
            let found = copied_field_leaf(cx.tcx, node, &[clause]);
            assert_eq!(found.is_some(), counts, "`{name}`");
        }
    });
}

/// The cause where the `Value` of the getter `getter` has to be `expected`.
fn mismatch_at(getter: &str, expected: &str) -> Option<Leaf> {
    let unmet = Unmet::bound("ValueGetter", getter).giving("Value", expected);
    cause_of(SHOP, unmet)
}

/// The cause of a field of `App` that is a `String`.
fn other_type(name: &str, expected: &str, reduced: Option<&str>) -> Option<Leaf> {
    Some(Leaf::FieldTypeMismatch(FieldTypeMismatch {
        name: name.to_owned(),
        owner: "App".to_owned(),
        expected: expected.to_owned(),
        expected_normalized: reduced.map(str::to_owned),
        actual: "String".to_owned(),
    }))
}

// Property: a copied or a cloned read of a field of another type names the field on the struct,
//   also where a builder of the struct is read.
#[test]
fn a_read_of_another_type_names_the_field() {
    for getter in [
        READ,
        "CloneField<UseContext>, App, Symbol!(\"name\")",
        "CopyField<UseContext>, Building, Symbol!(\"name\")",
    ] {
        let expected = other_type("name", "u8", None);
        assert_eq!(mismatch_at(getter, "u8"), expected, "`{getter}`");
    }
}

// Property: a required type that goes through the wiring keeps its form, with what it reduces to
//   beside it.
#[test]
fn a_required_type_through_the_wiring_is_reduced_beside_it() {
    let unit = "<App as HasUnitType>::Unit";
    assert_eq!(
        mismatch_at(READ, unit),
        other_type("name", unit, Some("String"))
    );
}

// Property: a read of a field that the struct does not declare, or through another getter, is a
//   mismatch of the getter's own associated type.
#[test]
fn another_read_is_a_mismatch_of_the_getter() {
    for getter in [
        "CopyField<UseContext>, App, Symbol!(\"age\")",
        "CopyField<UseField<Symbol!(\"name\")>>, App, Symbol!(\"name\")",
    ] {
        let found = mismatch_at(getter, "u8");
        let on_getter =
            matches!(&found, Some(Leaf::AssocTypeMismatch(cause)) if cause.assoc == "Value");
        assert!(on_getter, "`{getter}`: {found:?}");
    }
}
