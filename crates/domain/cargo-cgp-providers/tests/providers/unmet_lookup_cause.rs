//! The cause that an unmet lookup in a wiring table is, over a program given as lists.
//!
//! `delegate_leaf_shape.rs` holds the choice over every combination of its facts, and these tests
//! hold which cause each shape gives, and what the cause names.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::WiringEntry;
use cargo_cgp_providers::{
    Adapter, CanNameUnmetLookup as _, CanReadUnmetLookup as _, CoreProviderHint, NotAProvider,
    NotAProviderFix, ProvidedComponent, ProviderForOtherArguments,
};
use cargo_cgp_wiring::{
    MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring,
    MissingWiringFix,
};

use crate::providers::fact_cx::TestTy::{self, Applied, Named, Path};
use crate::providers::fact_cx::{
    APP, LOOKUP_TRAIT, TestBound, TestComponent, TestFactCx, TestLeaf, entry,
};

const GREETER: &[TestTy] = &[Named("GreeterComponent")];
const HI_PATH: &[TestTy] = &[Path("Hi")];
const TABLE: TestTy = Named("Table");
const ADA: TestTy = Named("Ada");

/// The obligation that `ty` provides `Greeter` for `args`.
fn greeter(ty: TestTy, args: &'static [TestTy]) -> TestBound {
    TestBound {
        ty,
        trait_name: "Greeter",
        args,
    }
}

/// The lookup of the one key of `key` in the table of `owner`.
fn lookup(owner: TestTy, key: &'static [TestTy]) -> TestBound {
    TestBound {
        ty: owner,
        trait_name: LOOKUP_TRAIT,
        args: key,
    }
}

/// A program with the components of `Greeter` and `Farewell`, and with `impls`.
fn program(impls: &[TestBound]) -> TestFactCx {
    let component = |provider_trait, consumer_trait| TestComponent {
        provider_trait,
        consumer_trait: Some(consumer_trait),
        params: &["Context"],
    };
    TestFactCx {
        components: vec![
            component("Greeter", "CanGreet"),
            component("Farewell", "CanPart"),
        ],
        impls: impls.iter().map(|&bound| ("impl", bound)).collect(),
        ..TestFactCx::default()
    }
}

/// The cause that `bound` is for `App` under `parent`, or none for a dead-end.
fn cause(cx: &TestFactCx, bound: TestBound, parent: Option<TestBound>) -> Option<TestLeaf> {
    let lookup = cx.unmet_lookup(bound, APP, parent);
    match cx.unmet_lookup_cause(&lookup.expect("the bound is a lookup")) {
        Claim::Take(cause) => Some(cause),
        Claim::Drop => None,
    }
}

// Property: a lookup in the context's own table is a component or a path that the context does not
//   wire, with the near miss among its keys.
#[test]
fn the_context_lacks_a_component_or_a_path() {
    let mut cx = program(&[]);
    cx.entries = vec![
        entry(Named("GREETERComponent"), "Hello"),
        entry(Path("hi"), "Hello"),
    ];
    let parent = Some(greeter(APP, &[APP]));
    let component = TestLeaf::MissingWiring(MissingWiring {
        component: "GreeterComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix {
            similar: Some("GREETERComponent".to_owned()),
            routing: None,
            statement: None,
        },
    });
    assert_eq!(cause(&cx, lookup(APP, GREETER), parent), Some(component));
    let path = TestLeaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "PathCons<Hi>".to_owned(),
        context: "App".to_owned(),
        abstract_type: None,
        fix: MissingRedirectWiringFix {
            similar: Some("@hi".to_owned()),
            ..MissingRedirectWiringFix::default()
        },
    });
    assert_eq!(cause(&cx, lookup(APP, HI_PATH), parent), Some(path));
}

// Property: a lookup in another table is the entry that the table lacks, whether the type above it
//   holds the table, only asks about it, or is the table. That holds for a provider with an impl of
//   its own too, which asks for another entry than its component's.
#[test]
fn another_table_lacks_an_entry() {
    let mut cx = program(&[]);
    let lacks = |key: &str| {
        Some(TestLeaf::MissingDispatchEntry(MissingDispatchEntry {
            key: key.to_owned(),
            table: "Table".to_owned(),
            abstract_type: None,
        }))
    };
    let inside = Some(greeter(Applied("Dispatch", "Table"), &[APP]));
    assert_eq!(
        cause(&cx, lookup(TABLE, GREETER), inside),
        lacks("GreeterComponent")
    );
    let asked_by = Some(greeter(ADA, &[APP]));
    assert_eq!(
        cause(&cx, lookup(TABLE, GREETER), asked_by),
        lacks("GreeterComponent")
    );
    let itself = Some(greeter(TABLE, &[APP]));
    assert_eq!(
        cause(&cx, lookup(TABLE, HI_PATH), itself),
        lacks("PathCons<Hi>")
    );
    let mut provider = program(&[greeter(TABLE, &[APP])]);
    let waver = lookup(TABLE, &[Named("WaverComponent")]);
    assert_eq!(cause(&provider, waver, itself), lacks("WaverComponent"));
    provider.impls.clear();
    assert_eq!(cause(&provider, waver, itself), lacks("WaverComponent"));
    let other_entry = entry(Named("WaverComponent"), "Wave");
    cx.entries = vec![WiringEntry::<TestFactCx> {
        table: TABLE,
        ..other_entry
    }];
    assert_eq!(
        cause(&cx, lookup(TABLE, GREETER), itself),
        lacks("GreeterComponent")
    );
}

// Property: a provider with an impl of its own is the provider for the arguments that the impl
//   takes, and a dead-end where no one argument explains the mismatch.
#[test]
fn a_provider_with_an_impl_is_for_other_arguments_or_a_dead_end() {
    let cx = program(&[greeter(ADA, &[Named("Person")])]);
    let bound = lookup(ADA, GREETER);
    let other = TestLeaf::ProviderForOtherArguments(ProviderForOtherArguments {
        provider: "Ada".to_owned(),
        provider_trait: "Greeter".to_owned(),
        param: None,
        provided: vec!["Person".to_owned()],
        required: "App".to_owned(),
    });
    assert_eq!(cause(&cx, bound, Some(greeter(ADA, &[APP]))), Some(other));
    let accepted = greeter(ADA, &[Named("Person")]);
    assert_eq!(cause(&cx, bound, Some(accepted)), None);
    assert_eq!(cause(&cx, bound, None), None);
}

// Property: any other type is no provider, with each fix that serves the place.
#[test]
fn any_other_type_is_no_provider() {
    let farewell = TestBound {
        trait_name: "Farewell",
        ..greeter(ADA, &[APP])
    };
    let mut cx = program(&[farewell, greeter(Applied("Wrap", "Ada"), &[APP])]);
    cx.adapters = vec![("Greeter", "Wrap")];
    let not_a_provider = |provider: &str, fix| {
        Some(TestLeaf::NotAProvider(NotAProvider {
            provider: provider.to_owned(),
            provider_trait: "Greeter".to_owned(),
            fix,
        }))
    };
    let fix = NotAProviderFix {
        adapters: vec![Adapter {
            ty: "Wrap<Ada>".to_owned(),
            import: Some("crate::Wrap".to_owned()),
        }],
        statement: None,
        provides: vec![ProvidedComponent {
            provider_trait: "Farewell".to_owned(),
            component: "FarewellComponent".to_owned(),
        }],
        core: None,
        misdirected_impls: Vec::new(),
    };
    let find = |ty| cause(&cx, lookup(ty, GREETER), Some(greeter(ty, &[APP])));
    assert_eq!(find(ADA), not_a_provider("Ada", fix));
    let fix = NotAProviderFix {
        core: Some(CoreProviderHint::DeriveDispatch {
            consumer: "CanGreet".to_owned(),
        }),
        ..NotAProviderFix::default()
    };
    let dispatch = Named("UseDispatch");
    assert_eq!(find(dispatch), not_a_provider("UseDispatch", fix));
}

// Property: a type that is no provider is still named where the obligation holds an unknown type,
//   without a fix.
#[test]
fn an_unknown_type_leaves_the_cause_without_a_fix() {
    let cx = program(&[]);
    let dispatch = Named("UseDispatch");
    let unknown = greeter(dispatch, &[TestTy::Param]);
    let expected = TestLeaf::NotAProvider(NotAProvider {
        provider: "UseDispatch".to_owned(),
        provider_trait: "Greeter".to_owned(),
        fix: NotAProviderFix::default(),
    });
    assert_eq!(
        cause(&cx, lookup(dispatch, GREETER), Some(unknown)),
        Some(expected)
    );
}

// Property: a type that is no provider has the place of its own impl whose header names the
//   consumer trait of the wanted component, and no place for another type or another component.
#[test]
fn a_type_with_a_wrong_header_has_the_place_of_its_impl() {
    let place = ByteRange { lo: 40, hi: 90 };
    let mut cx = program(&[]);
    cx.misdirected = vec![
        (Named("Grace"), "Greeter", ByteRange { lo: 0, hi: 9 }),
        (ADA, "Farewell", ByteRange { lo: 10, hi: 19 }),
    ];
    let find = |cx: &TestFactCx| {
        let found = cause(cx, lookup(ADA, GREETER), Some(greeter(ADA, &[APP])));
        let Some(TestLeaf::NotAProvider(cause)) = found else {
            panic!("`Ada` is no provider: {found:?}");
        };
        cause.fix.misdirected_impls
    };
    assert_eq!(find(&cx), []);
    cx.misdirected.push((ADA, "Greeter", place));
    assert_eq!(find(&cx), [place]);
}
