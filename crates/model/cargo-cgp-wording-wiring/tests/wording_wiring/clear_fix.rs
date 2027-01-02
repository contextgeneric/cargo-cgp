//! Clearing a leaf of the facts it carries for its `help`s alone, which leaves its identity.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_bounds::{AssocTypeMismatch, Bound, BoundHint, DispatchMismatchOwner};
use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_data::{
    DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldSteps, FieldsNotSet,
    MissingVariant, PartialLacksDataTrait, StepsFix, SuggestedCall,
};
use cargo_cgp_dispatch::{PayloadFix, PayloadWithoutTrait};
use cargo_cgp_errors::{ErrorKindFix, ErrorRoute, FormatTrait, SourceWithoutErrorKind};
use cargo_cgp_fields::{
    CopiedFieldFix, CopiedFieldNotCopy, Field, FieldFix, FieldIssue, ReadAs, ReadSource,
};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_partial::PartialKind;
use cargo_cgp_providers::{
    Adapter, CoreProviderHint, EntryStatement, NotAProvider, NotAProviderFix, ProvidedComponent,
    WiringWithoutProviderFor,
};
use cargo_cgp_wiring::{
    MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring, MissingWiringFix,
    NilPayloadFix, RoutingHint, TypeStatement,
};

use super::support::{cause_code, describe_cause, identity};

/// The leaf that `leaf` builds with the facts `fix`, and the one it builds with none.
fn with_and_without<Fix: Default>(leaf: impl Fn(Fix) -> Leaf, fix: Fix) -> (Leaf, Leaf) {
    (leaf(fix), leaf(Fix::default()))
}

fn owned(text: &str) -> String {
    text.to_owned()
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

/// The abstract type `Scalar` of `App`.
pub fn read_as() -> Option<ReadAs> {
    Some(ReadAs {
        name: owned("Scalar"),
        trait_name: owned("HasScalarType"),
        context: owned("App"),
    })
}

/// The statement that binds `Scalar` in place of an entry.
pub fn entry_statement() -> Option<EntryStatement> {
    Some(EntryStatement {
        statement: statement()?,
        ty: owned("f64"),
    })
}

/// The statement that binds `Scalar`.
pub fn statement() -> Option<TypeStatement> {
    Some(TypeStatement {
        key: owned("Scalar"),
        import: some("crate::scalar_type_provider::Scalar"),
    })
}

/// The two steps that set `port`, before `finalize_build`.
fn steps() -> StepsFix {
    StepsFix {
        fields: vec![FieldSteps {
            field: owned("port"),
            steps: vec![owned("build_port"), owned("load_port")],
        }],
        before: some("finalize_build"),
    }
}

/// A call of `downcast_fields` in place of `downcast`.
fn call() -> Option<SuggestedCall> {
    Some(SuggestedCall {
        method: owned("downcast_fields"),
        replaces: some("downcast"),
        trait_path: some("cgp::core::field::impls::CanDowncastFields"),
    })
}

/// Each kind of leaf that carries facts for a `help`, with every fact set and with none.
pub fn leaves_with_facts() -> Vec<(Leaf, Leaf)> {
    vec![
        with_and_without(
            |fix| {
                Leaf::Field(Field {
                    name: owned("height"),
                    owner: owned("Person"),
                    issue: FieldIssue::Missing,
                    fix,
                })
            },
            FieldFix {
                confirmed: true,
                ty: Some(cargo_cgp_fields::FieldTyText::Writable("f64".to_owned())),
                similar: some("hieght"),
                index_tag: some("Index<0>"),
            },
        ),
        with_and_without(
            |fix| {
                Leaf::MissingWiring(MissingWiring {
                    component: owned("GreeterComponent"),
                    owner: owned("App"),
                    abstract_type: None,
                    fix,
                })
            },
            MissingWiringFix {
                similar: some("@app.GreeterComponent"),
                routing: Some(RoutingHint::Open),
                statement: statement(),
            },
        ),
        with_and_without(
            |fix| {
                Leaf::NotAProvider(NotAProvider {
                    provider: owned("SayBye"),
                    provider_trait: owned("Greeter"),
                    fix,
                })
            },
            NotAProviderFix {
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
            },
        ),
        with_and_without(
            |delegate| {
                Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
                    component: owned("GreeterComponent"),
                    owner: owned("App"),
                    delegate,
                })
            },
            some("GreetHello"),
        ),
        with_and_without(
            |fix| {
                Leaf::MissingRedirectWiring(MissingRedirectWiring {
                    path: owned("@ComputerComponent.Area.Nil"),
                    context: owned("App"),
                    abstract_type: None,
                    fix,
                })
            },
            MissingRedirectWiringFix {
                similar: some("@ComputerComponent.Nil"),
                nil_payload: NilPayloadFix {
                    nil_key: true,
                    variant: some("Empty"),
                },
                statement: statement(),
            },
        ),
        with_and_without(
            |dispatch| {
                Leaf::AssocTypeMismatch(AssocTypeMismatch {
                    assoc: owned("Output"),
                    trait_name: owned("HasArea"),
                    owner: owned("Circle"),
                    expected: owned("f64"),
                    expected_normalized: None,
                    actual: owned("u32"),
                    component: None,
                    dispatch,
                })
            },
            Some(DispatchMismatchOwner::PayloadImpl),
        ),
        with_and_without(
            |steps| {
                Leaf::FieldAlreadySet(FieldAlreadySet {
                    name: owned("port"),
                    owner: owned("Config"),
                    steps,
                })
            },
            steps(),
        ),
        with_and_without(
            |steps| {
                Leaf::FieldsNotSet(FieldsNotSet {
                    names: vec![owned("port")],
                    owner: owned("Config"),
                    steps,
                })
            },
            steps(),
        ),
        with_and_without(
            |similar| {
                Leaf::MissingVariant(MissingVariant {
                    name: owned("Circel"),
                    owner: owned("Shape"),
                    similar,
                })
            },
            some("Circle"),
        ),
        with_and_without(
            |derive| {
                Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
                    owner: owned("Shape"),
                    trait_name: owned("HasFields"),
                    derive,
                })
            },
            some("HasFields"),
        ),
        with_and_without(
            |convert| {
                Leaf::FieldNotOptional(FieldNotOptional {
                    name: owned("port"),
                    owner: owned("Config"),
                    convert,
                })
            },
            call(),
        ),
        with_and_without(
            |replacement| {
                Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
                    kind: PartialKind::Extractor,
                    target: owned("Shape"),
                    trait_name: owned("HasExtractor"),
                    replacement,
                })
            },
            call(),
        ),
        with_and_without(
            |fix| {
                Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
                    field: owned("name"),
                    owner: owned("App"),
                    field_ty: owned("String"),
                    fix,
                })
            },
            CopiedFieldFix {
                borrow: BorrowShape::Str,
                clone: true,
                source: Some(ReadSource::Context),
                read_as: read_as(),
            },
        ),
        with_and_without(
            |fix| {
                Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind {
                    source: owned("ConfigError"),
                    context: owned("App"),
                    fix,
                })
            },
            ErrorKindFix {
                local: true,
                format: Some(FormatTrait::Display),
                route: Some(ErrorRoute::Redirect {
                    path: owned("@app.errors"),
                }),
            },
        ),
        with_and_without(
            |fix| {
                Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
                    payload: owned("Square"),
                    variant: owned("Square"),
                    trait_name: owned("HasArea"),
                    owner: some("Shape"),
                    fix,
                })
            },
            PayloadFix { local: true },
        ),
        with_and_without(
            |fix| {
                Leaf::Bound(Bound {
                    summary: owned("Box<dyn CanGreet>: DynGreeter<App>"),
                    fix,
                })
            },
            Some(BoundHint::DynField {
                field: owned("greeter"),
                dyn_trait: owned("DynGreeter<App>"),
                consumer: owned("CanGreet"),
            }),
        ),
    ]
}

// Property: for all leaves that carry facts for a `help`, the identity is the leaf with every such
//   fact empty and every other field as it was (`CauseIdentity`'s doc).
#[test]
fn an_identity_drops_every_help_fact_and_nothing_else() {
    for (leaf, without_facts) in leaves_with_facts() {
        assert_ne!(leaf, without_facts, "the leaf carries a fact to clear");
        assert_eq!(identity(&leaf), without_facts);
    }
}

// Property: the property of `CanClearFix`: clearing a leaf changes neither its sentence nor its
//   code, and clearing it again changes nothing.
#[test]
fn clearing_a_leaf_keeps_its_sentence_and_its_code() {
    for (leaf, _) in leaves_with_facts() {
        let cleared = identity(&leaf);
        assert_eq!(describe_cause(&cleared), describe_cause(&leaf));
        assert_eq!(cause_code(&cleared), cause_code(&leaf));
        assert_eq!(identity(&cleared), cleared);
    }
}
