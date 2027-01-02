//! What each operation on a cause changes, checked over every kind of cause: the facts that a merge
//! of two routes keeps, and the kinds that an operation leaves alone.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_bounds::{AbstractTypeBound, UnboundedParameter};
use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_cause::{
    CanClearFix as _, CanOmitStep as _, CanRecognizeUnimplementedProvider as _,
    CanReconcileCause as _,
};
use cargo_cgp_data::{
    FieldsAreOptional, NeededState, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted,
};
use cargo_cgp_dispatch::FieldlessVariant;
use cargo_cgp_errors::{ErrorKindFix, ErrorRoute, FormatTrait};
use cargo_cgp_fields::{CopiedFieldFix, FieldFix, FieldTypeMismatch, ReadSource, UnderivedFields};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_providers::{
    Adapter, CoreProviderHint, NotAProviderFix, ProvidedComponent, ProviderForOtherArguments,
};
use cargo_cgp_wiring::{
    MissingDispatchEntry, MissingRedirectWiringFix, MissingWiringFix, NilPayloadFix, RoutingHint,
};
use cgp::core::field::traits::{HasFields, StaticString};
use cgp::core::field::types::{Either, Field, Void};

use super::clear_fix::{entry_statement, leaves_with_facts, read_as, statement};
use super::support::{
    LeafCx, below_fieldless_variant, cause_helps, help_messages, is_data_state, shared_leads,
};

fn owned(text: &str) -> String {
    text.to_owned()
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

/// The kinds of leaf that carry no fact for a `help`.
fn leaves_without_facts() -> Vec<Leaf> {
    vec![
        Leaf::FieldTypeMismatch(FieldTypeMismatch {
            name: owned("height"),
            owner: owned("Rectangle"),
            expected: owned("f64"),
            expected_normalized: None,
            actual: owned("i32"),
        }),
        Leaf::UnderivedFields(UnderivedFields {
            names: vec![owned("height"), owned("width")],
            owner: owned("Rectangle"),
        }),
        Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: owned("u64"),
            table: owned("Handlers"),
            abstract_type: None,
        }),
        Leaf::ProviderForOtherArguments(ProviderForOtherArguments {
            provider: owned("SayBye"),
            provider_trait: owned("Greeter"),
            param: None,
            provided: vec![owned("Person")],
            required: owned("Robot"),
        }),
        Leaf::UnboundedParameter(UnboundedParameter {
            param: owned("Context"),
            trait_name: owned("CanGreet"),
            item: owned("run"),
            bound: some("Context: CanGreet"),
        }),
        Leaf::AbstractTypeBound(AbstractTypeBound {
            name: owned("Scalar"),
            trait_name: owned("HasScalarType"),
            context: owned("App"),
            ty: owned("String"),
            required: owned("Copy"),
            is_own_key: false,
        }),
        Leaf::VariantAlreadyExtracted(VariantAlreadyExtracted {
            name: owned("Circle"),
            owner: owned("Shape"),
        }),
        Leaf::FieldsAreOptional(FieldsAreOptional {
            names: vec![owned("port")],
            owner: owned("App"),
            needed: NeededState::Unset,
        }),
        Leaf::VariantsNotExtracted(VariantsNotExtracted {
            names: vec![owned("Circle")],
            owner: owned("Shape"),
        }),
        Leaf::VariantTypeMismatch(VariantTypeMismatch {
            name: owned("Foo"),
            owner: owned("FooBarBaz"),
            expected: owned("u64"),
            actual: owned("u32"),
        }),
        Leaf::FieldlessVariant(FieldlessVariant {
            variant: owned("Empty"),
            trait_name: owned("HasArea"),
            owner: some("Shape"),
        }),
    ]
}

/// The names of the variants in the `Fields` of an enum, in the order of its declaration.
trait VariantNames {
    /// Each variant's name.
    fn variant_names() -> Vec<String>;
}

impl VariantNames for Void {
    fn variant_names() -> Vec<String> {
        Vec::new()
    }
}

impl<Tag: StaticString, Payload, Rest: VariantNames> VariantNames
    for Either<Field<Tag, Payload>, Rest>
{
    fn variant_names() -> Vec<String> {
        let mut names = vec![owned(Tag::VALUE)];
        names.extend(Rest::variant_names());
        names
    }
}

/// One leaf of each kind, with every fact that it can carry for a `help`. A kind that `Leaf` gains
/// fails here until it joins the leaves with facts or those without, so its author has to say
/// which it is.
pub fn every_leaf() -> Vec<Leaf> {
    let with_facts = leaves_with_facts().into_iter().map(|(leaf, _)| leaf);
    let every: Vec<Leaf> = with_facts.chain(leaves_without_facts()).collect();
    let mut declared = <Leaf as HasFields>::Fields::variant_names();
    declared.sort();
    assert_eq!(kinds(&every), declared, "one leaf for each kind");
    every
}

/// The name of `leaf`'s variant.
fn kind(leaf: &Leaf) -> String {
    let text = format!("{leaf:?}");
    text.split('(').next().unwrap_or_default().to_owned()
}

/// The kinds of `leaves`, sorted, each once.
fn kinds(leaves: &[Leaf]) -> Vec<String> {
    let mut kinds: Vec<String> = leaves.iter().map(kind).collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

/// The kinds of leaf, of all of them, that `operate` changes.
fn kinds_changed_by(operate: impl Fn(&mut Leaf)) -> Vec<String> {
    let changed: Vec<Leaf> = every_leaf()
        .into_iter()
        .filter(|leaf| {
            let mut operated = leaf.clone();
            operate(&mut operated);
            operated != *leaf
        })
        .collect();
    kinds(&changed)
}

/// `leaf` with `fix` in place of the facts it carries. Only a kind whose facts are a struct of
/// several takes one.
fn with_fix(leaf: &Leaf, fix: &Facts) -> Leaf {
    let mut leaf = leaf.clone();
    match (&mut leaf, fix) {
        (Leaf::Field(cause), Facts::Field(fix)) => cause.fix = fix.clone(),
        (Leaf::MissingWiring(cause), Facts::Wiring(fix)) => cause.fix = fix.clone(),
        (Leaf::MissingRedirectWiring(cause), Facts::Redirect(fix)) => cause.fix = fix.clone(),
        (Leaf::NotAProvider(cause), Facts::Provider(fix)) => cause.fix = fix.clone(),
        (Leaf::CopiedFieldNotCopy(cause), Facts::Copied(fix)) => cause.fix = fix.clone(),
        (Leaf::SourceWithoutErrorKind(cause), Facts::Source(fix)) => cause.fix = fix.clone(),
        (leaf, _) => panic!("{leaf:?} takes other facts"),
    }
    leaf
}

/// The facts of a kind of leaf that carries several.
enum Facts {
    Field(FieldFix),
    Wiring(MissingWiringFix),
    Redirect(MissingRedirectWiringFix),
    Provider(NotAProviderFix),
    Copied(CopiedFieldFix),
    Source(ErrorKindFix),
}

/// For each kind of leaf that carries several facts, the facts of one route and those of another
/// that differs in a single fact. The merge drops that fact alone.
fn routes_that_differ_in_one_fact() -> Vec<(&'static str, Vec<[Facts; 2]>)> {
    let field = FieldFix {
        confirmed: true,
        ty: Some(cargo_cgp_fields::FieldTyText::Writable("f64".to_owned())),
        similar: some("hieght"),
        index_tag: some("Index<0>"),
    };
    let wiring = MissingWiringFix {
        similar: some("@app.GreeterComponent"),
        routing: Some(RoutingHint::Open),
        statement: statement(),
    };
    let redirect = MissingRedirectWiringFix {
        similar: some("@ComputerComponent.Nil"),
        nil_payload: NilPayloadFix {
            nil_key: true,
            variant: some("Empty"),
        },
        statement: statement(),
    };
    let provider = NotAProviderFix {
        adapters: vec![Adapter {
            ty: owned("Promote<SayBye>"),
            import: None,
        }],
        statement: entry_statement(),
        provides: vec![ProvidedComponent {
            provider_trait: owned("Farewell"),
            component: owned("FarewellComponent"),
        }],
        core: Some(CoreProviderHint::UseFields),
        misdirected_impls: vec![ByteRange { lo: 40, hi: 90 }],
    };
    let source = ErrorKindFix {
        local: true,
        format: Some(FormatTrait::Display),
        route: Some(ErrorRoute::Redirect {
            path: owned("@app.errors"),
        }),
    };
    vec![
        (
            "Field",
            [
                FieldFix {
                    confirmed: false,
                    ..field.clone()
                },
                FieldFix {
                    ty: None,
                    ..field.clone()
                },
                FieldFix {
                    similar: None,
                    ..field.clone()
                },
                FieldFix {
                    index_tag: None,
                    ..field.clone()
                },
            ]
            .map(|other| [Facts::Field(field.clone()), Facts::Field(other)])
            .into(),
        ),
        (
            "MissingWiring",
            [
                MissingWiringFix {
                    similar: None,
                    ..wiring.clone()
                },
                MissingWiringFix {
                    routing: None,
                    ..wiring.clone()
                },
                MissingWiringFix {
                    statement: None,
                    ..wiring.clone()
                },
            ]
            .map(|other| [Facts::Wiring(wiring.clone()), Facts::Wiring(other)])
            .into(),
        ),
        (
            "MissingRedirectWiring",
            [
                MissingRedirectWiringFix {
                    similar: None,
                    ..redirect.clone()
                },
                // The path ends in `Nil` on every route to one cause.
                MissingRedirectWiringFix {
                    nil_payload: NilPayloadFix {
                        nil_key: true,
                        variant: None,
                    },
                    ..redirect.clone()
                },
                MissingRedirectWiringFix {
                    statement: None,
                    ..redirect.clone()
                },
            ]
            .map(|other| [Facts::Redirect(redirect.clone()), Facts::Redirect(other)])
            .into(),
        ),
        (
            "NotAProvider",
            [
                NotAProviderFix {
                    adapters: Vec::new(),
                    ..provider.clone()
                },
                NotAProviderFix {
                    statement: None,
                    ..provider.clone()
                },
                NotAProviderFix {
                    provides: Vec::new(),
                    ..provider.clone()
                },
                NotAProviderFix {
                    core: None,
                    ..provider.clone()
                },
                NotAProviderFix {
                    misdirected_impls: Vec::new(),
                    ..provider.clone()
                },
            ]
            .map(|other| [Facts::Provider(provider.clone()), Facts::Provider(other)])
            .into(),
        ),
        (
            "CopiedFieldNotCopy",
            // The borrowed form follows from the field's type, so every route gives the same one.
            [
                (false, Some(ReadSource::Context), read_as()),
                (true, None, read_as()),
                (true, Some(ReadSource::Context), None),
            ]
            .map(|(clone, source, other_type)| {
                let borrow = BorrowShape::Str;
                let all = CopiedFieldFix {
                    borrow,
                    clone: true,
                    source: Some(ReadSource::Context),
                    read_as: read_as(),
                };
                let other = CopiedFieldFix {
                    borrow,
                    clone,
                    source,
                    read_as: other_type,
                };
                [Facts::Copied(all), Facts::Copied(other)]
            })
            .into(),
        ),
        (
            "SourceWithoutErrorKind",
            [
                ErrorKindFix {
                    local: false,
                    ..source.clone()
                },
                ErrorKindFix {
                    format: None,
                    ..source.clone()
                },
                ErrorKindFix {
                    route: None,
                    ..source.clone()
                },
            ]
            .map(|other| [Facts::Source(source.clone()), Facts::Source(other)])
            .into(),
        ),
    ]
}

/// `mine` after the facts of `theirs`, the same cause, are folded into it.
fn reconciled(mine: &Leaf, theirs: &Leaf) -> Leaf {
    let mut merged = mine.clone();
    LeafCx.reconcile_cause(&mut merged, theirs.clone());
    merged
}

// Property: for all pairs of routes to one cause that differ in a single fact, which one route
//   lacks, the merge drops that fact and keeps every other, whichever route comes first
//   (`CanReconcileCause`'s doc).
#[test]
fn a_merge_drops_the_one_fact_on_which_two_routes_differ() {
    let leaves = every_leaf();
    for (name, routes) in routes_that_differ_in_one_fact() {
        let leaf = leaves.iter().find(|leaf| kind(leaf) == name);
        let leaf = leaf.expect("each name is a kind of leaf");
        for [full, lacking] in &routes {
            let full = with_fix(leaf, full);
            let lacking = with_fix(leaf, lacking);
            assert_ne!(full, lacking, "the routes differ");
            assert_eq!(reconciled(&full, &lacking), lacking);
            assert_eq!(reconciled(&lacking, &full), lacking);
        }
    }
}

// Property: for all causes, a merge with a route that carries none of the facts drops each of them,
//   whichever route comes first. Two facts follow from the cause itself, so every route gives the
//   same one: the borrowed form of a copied field, and whether a path ends in `Nil`
//   (`CanReconcileCause`'s doc).
#[test]
fn a_merge_with_a_route_without_facts_drops_them() {
    for (leaf, mut without) in leaves_with_facts() {
        match (&leaf, &mut without) {
            (Leaf::CopiedFieldNotCopy(full), Leaf::CopiedFieldNotCopy(without)) => {
                without.fix.borrow = full.fix.borrow;
            }
            (Leaf::MissingRedirectWiring(_), Leaf::MissingRedirectWiring(without)) => {
                without.fix.nil_payload.nil_key = true;
            }
            _ => {}
        }
        assert_ne!(leaf, without, "the leaf carries a fact to drop");
        assert_eq!(reconciled(&leaf, &without), without);
        assert_eq!(reconciled(&without, &leaf), without);
    }
}

// Property: a merge of routes to a type that is no provider keeps the impls with a wrong header of
//   both, each once, and none when one of the routes has none, in any order of the merges.
// Concern: a component with arguments can have two such impls. A failure that needs both would keep
//   a report beside theirs if the merge dropped them, and one that needs a third would lose its own
//   if the merge kept them.
// Handled: the merge joins the impls of both routes, unless one of them has none.
#[test]
fn a_merge_keeps_the_misdirected_impls_of_every_route() {
    let at = |lo| ByteRange { lo, hi: lo + 9 };
    let route = |places: &[u32]| {
        let fix = NotAProviderFix {
            misdirected_impls: places.iter().map(|&lo| at(lo)).collect(),
            ..NotAProviderFix::default()
        };
        let leaves = every_leaf();
        let leaf = leaves.iter().find(|leaf| kind(leaf) == "NotAProvider");
        with_fix(leaf.expect("a kind of leaf"), &Facts::Provider(fix))
    };
    for (routes, merged) in [
        ([&[10][..], &[20], &[10]], &[10, 20][..]),
        ([&[10], &[20], &[30]], &[10, 20, 30]),
        ([&[10], &[20], &[]], &[]),
        ([&[10], &[], &[20]], &[]),
        ([&[], &[10], &[20]], &[]),
    ] {
        let [first, second, third] = routes.map(route);
        let found = reconciled(&reconciled(&first, &second), &third);
        assert_eq!(found, route(merged), "of {routes:?}");
    }
}

// Property: for all causes, a merge with a route that carries the same facts changes nothing
//   (`CanReconcileCause`'s doc).
#[test]
fn a_merge_keeps_the_facts_on_which_two_routes_agree() {
    for leaf in every_leaf() {
        assert_eq!(reconciled(&leaf, &leaf), leaf);
    }
}

// Property: clearing changes exactly the kinds of cause that carry facts for a `help`, once each
//   of them carries one (`CanClearFix`'s doc).
#[test]
fn clearing_changes_only_the_kinds_with_facts() {
    let with_facts: Vec<Leaf> = leaves_with_facts()
        .into_iter()
        .map(|(leaf, _)| leaf)
        .collect();
    assert_eq!(
        kinds_changed_by(|leaf| LeafCx.clear_fix(leaf)),
        kinds(&with_facts)
    );
}

// Property: leaving out a step changes an unset field's cause alone, also where a field set twice
//   lists the step (`CanOmitStep`'s doc).
#[test]
fn leaving_out_a_step_changes_only_an_unset_field() {
    assert_eq!(
        kinds_changed_by(|leaf| LeafCx.omit_step(leaf, "build_port")),
        ["FieldsNotSet"]
    );
}

// Property: naming the fieldless variant above a cause changes only a redirect path that ends in
//   `Nil` (`CanNameFieldlessVariant`'s doc).
#[test]
fn a_fieldless_variant_is_named_only_on_a_path_that_ends_in_nil() {
    assert_eq!(
        kinds_changed_by(|leaf| below_fieldless_variant(leaf, "Unit")),
        ["MissingRedirectWiring"]
    );
}

// Property: only the cause that a type is no provider says that a given provider has no impl of the
//   trait, and only for that type (`CanRecognizeUnimplementedProvider`'s doc).
// Reaches: a provider for other arguments names the same provider, `SayBye`.
#[test]
fn only_a_type_that_is_no_provider_is_an_unimplemented_provider() {
    let recognized: Vec<Leaf> = every_leaf()
        .into_iter()
        .filter(|leaf| LeafCx.is_unimplemented_provider(leaf, "SayBye"))
        .collect();
    assert_eq!(kinds(&recognized), ["NotAProvider"]);
    assert!(!LeafCx.is_unimplemented_provider(&recognized[0], "SayHello"));
}

// Property: the causes read off a partial value's markers, or a list of fields or variants, are the
//   data states, and no other cause is one (`CanRecognizeDataState`'s doc).
#[test]
fn the_data_states_are_exactly_these_kinds() {
    let states: Vec<Leaf> = every_leaf().into_iter().filter(is_data_state).collect();
    assert_eq!(
        kinds(&states),
        [
            "Field",
            "FieldAlreadySet",
            "FieldNotOptional",
            "FieldsAreOptional",
            "FieldsNotSet",
            "MissingVariant",
            "PartialLacksDataTrait",
            "VariantAlreadyExtracted",
            "VariantsNotExtracted",
        ]
    );
}

// Property: a cause whose headline or sentence already states the fix, or that no single entry
//   fixes, gets no `help`
//   (`cgp-knowledge-base/cargo-cgp/implementation/causes/README.md`'s *The fix `help`s*), and every
//   other kind gets one once its facts are known.
#[test]
fn these_kinds_of_cause_get_no_help() {
    let silent: Vec<Leaf> = every_leaf()
        .into_iter()
        .filter(|leaf| cause_helps(leaf).is_empty())
        .collect();
    assert_eq!(
        kinds(&silent),
        [
            "AbstractTypeBound",
            "FieldTypeMismatch",
            "FieldsAreOptional",
            "MissingDispatchEntry",
            "ProviderForOtherArguments",
            "VariantAlreadyExtracted",
            "VariantTypeMismatch",
            "VariantsNotExtracted",
        ]
    );
}

// Property: a merged headline states causes of these kinds alone together
//   (`cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/output.md`'s rules for the
//   displayed headline).
#[test]
fn these_kinds_of_cause_share_a_headline() {
    let shared: Vec<Leaf> = every_leaf()
        .into_iter()
        .filter(|leaf| !shared_leads(leaf).is_empty())
        .collect();
    assert_eq!(
        kinds(&shared),
        [
            "DataTraitUnimplemented",
            "Field",
            "FieldlessVariant",
            "MissingDispatchEntry",
            "MissingRedirectWiring",
            "MissingWiring",
            "PayloadWithoutTrait",
        ]
    );
}

// Property: a type that is no provider lists its `help`s in one order: the component it provides,
//   then the adapter, then what serves the slot in a core provider's place (assumed from the code).
//   A `type` statement that serves takes the place of the adapter.
#[test]
fn a_non_provider_lists_its_helps_in_one_order() {
    let leaves = every_leaf();
    let leaf = leaves.iter().find(|leaf| kind(leaf) == "NotAProvider");
    let with_statement = leaf.expect("a kind of leaf").clone();
    let mut with_adapter = with_statement.clone();
    if let Leaf::NotAProvider(cause) = &mut with_adapter {
        cause.fix.statement = None;
    }
    for (leaf, second) in [
        (with_adapter, "wire `Promote<SayBye>`"),
        (with_statement, "import `"),
    ] {
        let helps = help_messages(&leaf);
        let starts = ["`SayBye` provides", second, "wire `UseFields`"];
        assert_eq!(helps.len(), starts.len(), "{helps:?}");
        for (help, start) in helps.iter().zip(starts) {
            assert!(help.starts_with(start), "{helps:?}");
        }
    }
}
