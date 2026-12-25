//! The cause that the compiler's context names for an unmet obligation, for the tests of the leaf
//! classifier.

use cargo_cgp_claim::Claim;
use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_facts::{CanResolveProjection as _, ProjectionMismatch};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_leaf_case::CanClassifyLeafCase as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, GenericArg, GenericArgs, Ty};

use crate::driver::subject::{trait_named, with_subject};

/// An obligation that a context does not meet, in the words of a source. A trait comes with its
/// types, separated by commas: the one that should implement it, then its arguments. A type named
/// `Unknown` is a parameter.
#[derive(Clone, Copy)]
pub struct Unmet<'a> {
    /// The context whose wiring the walk follows.
    pub context: &'a str,
    /// The trait of the obligation, with its types.
    pub bound: (&'a str, &'a str),
    /// The trait of the obligation above it, with its types.
    pub parent: Option<(&'a str, &'a str)>,
    /// The associated type of the obligation that is another than required, with the type required.
    pub mismatch: Option<(&'a str, &'a str)>,
}

impl<'a> Unmet<'a> {
    /// The obligation that the first of `types` implements the trait `name` for the others, on the
    /// context `App`, without one above it.
    pub fn bound(name: &'a str, types: &'a str) -> Self {
        Unmet {
            context: "App",
            bound: (name, types),
            parent: None,
            mismatch: None,
        }
    }

    /// The same obligation below another one.
    pub fn below(self, name: &'a str, types: &'a str) -> Self {
        Unmet {
            parent: Some((name, types)),
            ..self
        }
    }

    /// The same obligation, met but for its associated type `assoc`, which has to be `expected`.
    pub fn giving(self, assoc: &'a str, expected: &'a str) -> Self {
        Unmet {
            mismatch: Some((assoc, expected)),
            ..self
        }
    }
}

/// The trait reference of the trait `name` over `types`, with every lifetime of the trait erased.
/// An associated type among `types` stands for what it resolves to.
pub fn obligation<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    name: &str,
    types: &[Ty<'tcx>],
) -> ty::TraitRef<'tcx> {
    let trait_did = trait_named(cx.tcx, name);
    let mut types = types
        .iter()
        .map(|&ty| cx.resolve_projection(ty).unwrap_or(ty));
    let args = GenericArgs::for_item(cx.tcx, trait_did, |param, _| -> GenericArg<'tcx> {
        match param.kind {
            ty::GenericParamDefKind::Lifetime => cx.tcx.lifetimes.re_erased.into(),
            _ => types.next().expect("a type for each parameter").into(),
        }
    });
    assert_eq!(types.next(), None, "`{name}` takes no more types");
    ty::TraitRef::new_from_args(cx.tcx, trait_did, args)
}

/// The mismatch of the associated type `assoc` of `bound`, which has to be `expected`.
pub fn mismatch<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    bound: ty::TraitRef<'tcx>,
    assoc: &str,
    expected: Ty<'tcx>,
) -> ProjectionMismatch<RustcFactTypes<'tcx>> {
    let assoc_did = cx
        .tcx
        .associated_items(bound.def_id)
        .in_definition_order()
        .find(|item| cx.tcx.item_name(item.def_id).as_str() == assoc)
        .expect("the trait declares the associated type")
        .def_id;
    ProjectionMismatch::<RustcFactTypes<'_>> {
        trait_ref: bound,
        trait_did: bound.def_id,
        owner: bound.self_ty(),
        assoc_did,
        alias: Ty::new_projection(cx.tcx, ty::IsRigid::No, assoc_did, bound.args),
        expected,
    }
}

/// The cause that the classifier names for the obligation `bound`, or `None` where it is no cause.
pub fn classify_leaf<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    bound: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
    mismatch: Option<ProjectionMismatch<RustcFactTypes<'tcx>>>,
) -> Option<Leaf> {
    match cx.classify_leaf_case(bound, context, parent, mismatch.as_ref()) {
        Some(Claim::Take(leaf)) => Some(leaf),
        Some(Claim::Drop) => None,
        None => panic!("the last case takes any obligation"),
    }
}

/// The cause that the classifier names for `unmet`, over the program `items`.
pub fn cause_of(items: &str, unmet: Unmet<'_>) -> Option<Leaf> {
    let (bound, types) = unmet.bound;
    let (above, above_types) = unmet.parent.unwrap_or_default();
    let (assoc, expected) = unmet.mismatch.unwrap_or(("", "u8"));
    let context = unmet.context;
    // A list of one type needs its comma, and an empty list has none.
    let above_types = if above_types.is_empty() {
        String::new()
    } else {
        format!("{above_types},")
    };
    let tuple = format!("({context}, ({types},), ({above_types}), {expected})");
    let params = if tuple.contains("Unknown") {
        "<Unknown>"
    } else {
        ""
    };
    let mut found = None;
    with_subject(
        items,
        &format!("Subject{params} = {tuple}"),
        |cx, tuple, _| {
            let parts = tuple.tuple_fields();
            let leaf_ref = obligation(cx, bound, parts[1].tuple_fields());
            let parent = unmet
                .parent
                .map(|_| obligation(cx, above, parts[2].tuple_fields()));
            let mismatch = unmet
                .mismatch
                .map(|_| mismatch(cx, leaf_ref, assoc, parts[3]));
            found =
                with_forced_trimmed_paths!(classify_leaf(cx, leaf_ref, parts[0], parent, mismatch));
        },
    );
    found
}
