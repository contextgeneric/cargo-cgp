//! Clearing a leaf of the facts it carries for its `help`s alone, which leaves its identity.

use cargo_cgp_error_processing::{
    Adapter, AssocTypeMismatch, BorrowShape, Bound, BoundFix, BoundHint, CopiedFieldFix,
    CopiedFieldNotCopy, CoreProviderHint, DataTraitUnimplemented, DeriveFix, DispatchMismatchFix,
    DispatchMismatchOwner, EntryFix, ErrorKindFix, ErrorRoute, Field, FieldAlreadySet, FieldFix,
    FieldIssue, FieldNotOptional, FieldSteps, FieldsNotSet, FormatTrait, KeySegment, Leaf,
    MethodFix, MissingRedirectWiring, MissingRedirectWiringFix, MissingVariant, MissingWiring,
    MissingWiringFix, NearMiss, NilPayloadFix, NotAProvider, NotAProviderFix, PartialKind,
    PartialLacksDataTrait, PayloadFix, PayloadWithoutTrait, ProvidedComponent, RoutingHint,
    SourceWithoutErrorKind, StepsFix, SuggestedCall, WiringWithoutProviderFor,
    dependency_leaf_code, root_cause_lead,
};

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

/// The steps that set `port`, before `finalize_build`.
fn steps() -> StepsFix {
    StepsFix {
        fields: vec![FieldSteps {
            field: owned("port"),
            steps: vec![owned("build_port")],
        }],
        before: some("finalize_build"),
    }
}

/// A call of `downcast_fields` in place of `downcast`.
fn call() -> MethodFix {
    MethodFix(Some(SuggestedCall {
        method: owned("downcast_fields"),
        replaces: some("downcast"),
        trait_path: some("cgp::core::field::impls::CanDowncastFields"),
    }))
}

/// Each kind of leaf that carries facts for a `help`, with every fact set and with none.
fn leaves_with_facts() -> Vec<(Leaf, Leaf)> {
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
                ty: some("f64"),
                similar: some("hieght"),
                index_tag: some("Index<0>"),
            },
        ),
        with_and_without(
            |fix| {
                Leaf::MissingWiring(MissingWiring {
                    component: owned("GreeterComponent"),
                    owner: owned("App"),
                    fix,
                })
            },
            MissingWiringFix {
                similar: some("@app.GreeterComponent"),
                routing: Some(RoutingHint::Open),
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
                provides: vec![ProvidedComponent {
                    provider_trait: owned("Farewell"),
                    component: owned("FarewellComponent"),
                }],
                core: Some(CoreProviderHint::UseFields),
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
            EntryFix(some("GreetHello")),
        ),
        with_and_without(
            |fix| {
                Leaf::MissingRedirectWiring(MissingRedirectWiring {
                    path: owned("@ComputerComponent.Area.Nil"),
                    context: owned("App"),
                    fix,
                })
            },
            MissingRedirectWiringFix {
                similar: some("@ComputerComponent.Nil"),
                segment: Some(KeySegment {
                    param: owned("Code"),
                    key: owned("@ComputerComponent.<Code> Code.Nil"),
                }),
                nil_payload: NilPayloadFix {
                    nil_key: true,
                    variant: some("Empty"),
                },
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
            DispatchMismatchFix(Some(DispatchMismatchOwner::PayloadImpl)),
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
            NearMiss(some("Circle")),
        ),
        with_and_without(
            |derive| {
                Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
                    owner: owned("Shape"),
                    trait_name: owned("HasFields"),
                    derive,
                })
            },
            DeriveFix(some("HasFields")),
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
            BoundFix(Some(BoundHint::DynField {
                field: owned("greeter"),
                dyn_trait: owned("DynGreeter<App>"),
                consumer: owned("CanGreet"),
            })),
        ),
    ]
}

// Property: for all leaves that carry facts for a `help`, the identity is the leaf with every such
//   fact empty and every other field as it was (`Leaf::identity`'s doc).
#[test]
fn an_identity_drops_every_help_fact_and_nothing_else() {
    for (leaf, without_facts) in leaves_with_facts() {
        assert_ne!(leaf, without_facts, "the leaf carries a fact to clear");
        assert_eq!(leaf.identity(), without_facts);
    }
}

// Property: the property of `CanClearFix`: clearing a leaf changes neither its sentence nor its
//   code, and clearing it again changes nothing.
#[test]
fn clearing_a_leaf_keeps_its_sentence_and_its_code() {
    for (leaf, _) in leaves_with_facts() {
        let identity = leaf.identity();
        assert_eq!(root_cause_lead(&identity), root_cause_lead(&leaf));
        assert_eq!(dependency_leaf_code(&identity), dependency_leaf_code(&leaf));
        assert_eq!(identity.identity(), identity);
    }
}
