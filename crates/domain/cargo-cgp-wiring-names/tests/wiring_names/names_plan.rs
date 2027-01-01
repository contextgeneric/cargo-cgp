//! Tests for the plan over the names that do not resolve.

use cargo_cgp_claim::Claim;
use cargo_cgp_stage::{UnprovableContext, UnprovableRequirement};
use cargo_cgp_wiring_names::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentPrivate, EntryKey,
    KeyNamesNoComponent, MisspelledKey, MisspelledTypeName, NameAction, NameSlot, OtherEntry,
    PathTypeNotDeclared, PlanUnresolvedNames as _, ProviderHeader, ProviderNotDeclared, ShortName,
    TypeNotImported, UnresolvedNameCandidate, UnresolvedNamesPlan, UnresolvedWiringName,
};

use crate::wiring_names::names_cx::{At, GREETER, NamesCx, Trio, key, last, program};

type Action = NameAction<NamesCx>;

/// The candidate for the name at `span`.
fn name(span: At) -> UnresolvedNameCandidate<NamesCx> {
    UnresolvedNameCandidate::<NamesCx> {
        span,
        name: span.1.to_owned(),
        module: None,
    }
}

/// The plan of `cx` for the names at `spans`.
fn plan(cx: &NamesCx, spans: &[At]) -> UnresolvedNamesPlan<NamesCx> {
    let candidates: Vec<_> = spans.iter().copied().map(name).collect();
    cx.plan_unresolved_names(&candidates)
}

/// The key of an entry of `Person`.
fn as_key() -> NameSlot<NamesCx> {
    NameSlot::<NamesCx>::Key {
        key: key(None),
        impl_did: "Person",
    }
}

/// The value of the entry of `item` in the wiring of `context`.
fn as_value(item: Option<&'static str>, context: &'static str) -> NameSlot<NamesCx> {
    NameSlot::<NamesCx>::Value {
        key: key(item),
        impl_did: context,
    }
}

/// A type in a path of the entry of [`GREETER`] in the wiring of `Person`.
fn in_path(in_value: bool, whole_segment: bool) -> NameSlot<NamesCx> {
    NameSlot::<NamesCx>::Inside {
        key: key(Some(GREETER.marker)),
        impl_did: "Person",
        in_value,
        whole_segment,
    }
}

/// The mistake of an action, and whether it has a fix.
fn mistake(action: &Option<Claim<Action>>) -> (&UnresolvedWiringName, bool) {
    match action {
        Some(Claim::Take(Action::Fix(name, _))) => (name, true),
        Some(Claim::Take(Action::Reword(name) | Action::RewordHeader(name))) => (name, false),
        other => panic!("the plan rewords the name, and not {other:?}"),
    }
}

/// The report on a component that is not in scope.
fn not_imported(marker: &str) -> UnresolvedWiringName {
    UnresolvedWiringName::ComponentNotImported(ComponentNotImported {
        component: last(marker).to_owned(),
        path: format!("crate::{marker}"),
    })
}

/// The report on a type in a path.
fn path_type(name: &str, whole_segment: bool) -> UnresolvedWiringName {
    UnresolvedWiringName::PathTypeNotDeclared(PathTypeNotDeclared {
        name: name.to_owned(),
        whole_segment,
    })
}

/// The requirements that an entry of [`GREETER`] in the wiring of `context` leaves unprovable.
fn requirements(context: &str) -> Vec<UnprovableRequirement> {
    requirements_of(UnprovableContext::Exactly(context.to_owned()))
}

/// The requirements that an entry of `context` leaves unprovable for the component of [`GREETER`].
fn requirements_of(context: UnprovableContext) -> Vec<UnprovableRequirement> {
    ["CanGreet", "CanUseComponent<GreeterComponent"]
        .map(|required| UnprovableRequirement {
            context: context.clone(),
            required: required.to_owned(),
        })
        .to_vec()
}

/// Another component with the names of [`GREETER`], in another module.
const TWIN: Trio = Trio {
    consumer: "mall::CanGreet",
    provider_trait: "mall::Greeter",
    marker: "mall::GreeterComponent",
};

// Property: a key is one component to import, or the guessed key of one consumer trait, or left.
//   Each component of its own name, or of the trait that it was guessed from, is left unprovable,
//   also when the key itself is left.
#[test]
fn a_key_leaves_the_component_that_it_names_unprovable() {
    let guessed = UnresolvedWiringName::KeyNamesNoComponent(KeyNamesNoComponent {
        key: "CanGreetComponent".to_owned(),
        consumer: "CanGreet".to_owned(),
        component: "GreeterComponent".to_owned(),
    });
    let imported = || Some((not_imported(GREETER.marker), true));
    let greeter = || requirements("Person");
    for (written, trios, unreachable, expected, unprovable) in [
        (
            "GreeterComponent",
            vec![GREETER],
            vec![],
            imported(),
            greeter(),
        ),
        (
            "GreeterComponent",
            vec![GREETER, TWIN],
            vec![],
            None,
            greeter(),
        ),
        (
            "GreeterComponent",
            vec![GREETER],
            vec![GREETER.marker],
            None,
            greeter(),
        ),
        (
            "CanGreetComponent",
            vec![GREETER],
            vec![],
            Some((guessed, false)),
            greeter(),
        ),
        (
            "CanGreetComponent",
            vec![GREETER, TWIN],
            vec![],
            None,
            vec![],
        ),
        ("CanWaveComponent", vec![GREETER], vec![], None, vec![]),
        ("CanGreet", vec![GREETER], vec![], None, vec![]),
    ] {
        let at = At(10, written);
        let cx = NamesCx {
            slots: vec![(at, as_key())],
            unreachable,
            ..program(&trios)
        };
        let plan = plan(&cx, &[at]);
        let found = plan.actions[0].is_some().then(|| mistake(&plan.actions[0]));
        let expected = expected.as_ref().map(|(name, fix)| (name, *fix));
        assert_eq!(found, expected, "`{written}` among {trios:?}");
        assert_eq!(plan.overflow_requirements, unprovable, "`{written}`");
    }
}

// Property: a key close to a component's name is that component misspelled. The edit is offered
//   exactly when the component is in scope and no other entry of the same type has its key. The key
//   is left when a type of its name is declared, which it then lacks the import of.
// Concern: beside an entry with the right key, the edit would wire the component twice.
#[test]
fn a_key_close_to_a_component_is_misspelled_unless_a_type_has_the_name() {
    let at = At(10, "GreeterComponet");
    let misspelled = UnresolvedWiringName::MisspelledKey(MisspelledKey {
        key: "GreeterComponet".to_owned(),
        component: "GreeterComponent".to_owned(),
    });
    for (in_scope, other, offers_edit) in [
        (true, OtherEntry::None, true),
        (true, OtherEntry::ForSome, true),
        (true, OtherEntry::ForSame, false),
        (false, OtherEntry::None, false),
        (false, OtherEntry::ForSome, false),
        (false, OtherEntry::ForSame, false),
    ] {
        for declared in [false, true] {
            let mut cx = NamesCx {
                slots: vec![(at, as_key())],
                other_entries: vec![("Person", GREETER.marker, other)],
                ..program(&[GREETER])
            };
            if in_scope {
                cx.scope.push((GREETER.marker, true));
            }
            if declared {
                cx.declared.push("GreeterComponet");
            }
            let plan = plan(&cx, &[at]);
            let found = plan.actions[0].is_some().then(|| mistake(&plan.actions[0]));
            let expected = (!declared).then_some((&misspelled, offers_edit));
            let case = format!("in scope {in_scope}, {other:?}, declared {declared}");
            assert_eq!(found, expected, "{case}");
            let unprovable = if declared || other == OtherEntry::ForSame {
                vec![]
            } else {
                requirements("Person")
            };
            assert_eq!(plan.overflow_requirements, unprovable, "{case}");
        }
    }
}

// Property: of two components with the name that a key misspells, the edit writes the one in scope,
//   so only an entry with the key of that one takes the edit away.
#[test]
fn an_edit_depends_on_the_component_in_scope() {
    let at = At(10, "GreeterComponet");
    for (wired, offers_edit) in [(GREETER.marker, true), (TWIN.marker, false)] {
        let cx = NamesCx {
            slots: vec![(at, as_key())],
            other_entries: vec![("Person", wired, OtherEntry::ForSame)],
            scope: vec![(TWIN.marker, true)],
            ..program(&[GREETER, TWIN])
        };
        let plan = plan(&cx, &[at]);
        assert_eq!(mistake(&plan.actions[0]).1, offers_edit, "beside `{wired}`");
    }
}

// Property: a key records nothing for a component that the same context also wires elsewhere, and
//   is reported all the same.
// Concern: the overflow of a cycle in the other entry would be dropped as the key's consequence.
// Handled: only a component without another entry is recorded.
#[test]
fn a_component_wired_by_another_entry_keeps_its_overflow() {
    for written in ["GreeterComponent", "CanGreetComponent", "GreeterComponet"] {
        let at = At(10, written);
        for (context, unprovable) in [("Person", vec![]), ("Robot", requirements("Person"))] {
            let cx = NamesCx {
                slots: vec![(at, as_key())],
                other_entries: vec![(context, GREETER.marker, OtherEntry::ForSame)],
                ..program(&[GREETER])
            };
            let plan = plan(&cx, &[at]);
            assert!(plan.actions[0].is_some(), "`{written}` is reported");
            assert_eq!(
                plan.overflow_requirements, unprovable,
                "`{written}` beside an entry of `{context}`"
            );
        }
    }
}

// Property: the context of an entry with parameters stands for each of its instances, for a key and
//   for a value, unless another entry wires the component for some of them. It then stands for
//   itself alone. A context without parameters always does.
// Concern: the cycle of an entry for `App<u32>` would be dropped as the consequence of a wrong name
//   on `App<T>`.
// Handled: an instance counts only where no other entry can be for it.
#[test]
fn a_context_with_parameters_stands_for_its_instances() {
    let exactly = UnprovableContext::Exactly("App<T>".to_owned());
    let any = UnprovableContext::AnyInstanceOf {
        context: "App<T>".to_owned(),
        params: vec!["T".to_owned()],
    };
    let as_key = NameSlot::<NamesCx>::Key {
        key: key(None),
        impl_did: "App<T>",
    };
    for (written, slot) in [
        ("GreetHi", as_value(Some(GREETER.marker), "App<T>")),
        ("GreeterComponet", as_key),
    ] {
        let at = At(10, written);
        for (params, other, expected) in [
            (vec!["T"], OtherEntry::None, &any),
            (vec!["T"], OtherEntry::ForSome, &exactly),
            (vec![], OtherEntry::None, &exactly),
        ] {
            let cx = NamesCx {
                slots: vec![(at, slot)],
                params: vec![("App<T>", params)],
                other_entries: vec![("App<T>", GREETER.marker, other)],
                ..program(&[GREETER])
            };
            assert_eq!(
                plan(&cx, &[at]).overflow_requirements,
                requirements_of(expected.clone()),
                "`{written}` beside {other:?}"
            );
        }
    }
}

// Property: each entry at the place of a name records what it leaves unprovable, once however often
//   the name is reported there, and an entry whose key resolves records nothing.
// Concern: a macro of the program can write an entry in two modules, and one of them can have the
//   name. The cycle of that entry would be dropped as the consequence of the other's error.
// Handled: a key that names something is passed, and a value that resolves is no place.
#[test]
fn each_entry_at_a_place_records_its_requirements_once() {
    let of = |key: EntryKey<NamesCx>, context| {
        let impl_did = context;
        NameSlot::<NamesCx>::Key { key, impl_did }
    };
    let resolved = Some(GREETER.marker);
    let both = [requirements("Person"), requirements("Robot")].concat();
    for (written, slots, expected) in [
        (
            "GreetHi",
            vec![as_value(resolved, "Person"), as_value(resolved, "Robot")],
            both.clone(),
        ),
        (
            "GreeterComponent",
            vec![of(key(None), "Person"), of(key(None), "Robot")],
            both.clone(),
        ),
        (
            "GreeterComponent",
            vec![of(key(resolved), "Person"), of(key(None), "Robot")],
            requirements("Robot"),
        ),
    ] {
        let at = At(10, written);
        let cx = NamesCx {
            slots: slots.into_iter().map(|slot| (at, slot)).collect(),
            ..program(&[GREETER])
        };
        assert_eq!(
            plan(&cx, &[at, at]).overflow_requirements,
            expected,
            "`{written}`"
        );
    }
}

/// The component of `HasScalarType`, whose key has the short name [`SCALAR`].
const SCALAR_TYPE: Trio = Trio {
    consumer: "shop::HasScalarType",
    provider_trait: "shop::ScalarTypeProvider",
    marker: "shop::ScalarTypeProviderComponent",
};

/// The short name of the key of `HasScalarType`.
const SCALAR: &str = "shop::scalar_type_provider::Scalar";

/// The short name of the key of another abstract type `Scalar`.
const OTHER_SCALAR: &str = "mall::scalar_type_provider::Scalar";

/// A program with [`SCALAR_TYPE`], where `span` is the key of a `type` statement of `Person`, or a
/// type in the path of one.
fn statement(span: At, in_path: bool) -> NamesCx {
    let slot = if in_path {
        NameSlot::<NamesCx>::Inside {
            key: key(None),
            impl_did: "Person",
            in_value: false,
            whole_segment: true,
        }
    } else {
        as_key()
    };
    NamesCx {
        slots: vec![(span, slot)],
        statement_keys: vec![span],
        short_names_of_keys: vec![short_name(SCALAR, SCALAR_TYPE.marker)],
        ..program(&[GREETER, SCALAR_TYPE])
    }
}

/// The short name `alias` of the key `marker`.
fn short_name(alias: &'static str, marker: &'static str) -> ShortName<NamesCx> {
    ShortName::<NamesCx> { alias, marker }
}

/// The report on [`SCALAR`] as a name that is not in scope, and as the one that `name` misspells.
fn scalar_reports(name: &str) -> [UnresolvedWiringName; 2] {
    [
        UnresolvedWiringName::TypeNotImported(TypeNotImported {
            name: "Scalar".to_owned(),
            path: format!("crate::{SCALAR}"),
        }),
        UnresolvedWiringName::MisspelledTypeName(MisspelledTypeName {
            name: name.to_owned(),
            similar: "Scalar".to_owned(),
        }),
    ]
}

/// The requirements that an unresolved statement for `Scalar` on `Person` leaves unprovable.
fn scalar_requirements() -> Vec<UnprovableRequirement> {
    [
        "HasScalarType",
        "CanUseComponent<ScalarTypeProviderComponent",
    ]
    .map(|required| UnprovableRequirement {
        context: UnprovableContext::Exactly("Person".to_owned()),
        required: required.to_owned(),
    })
    .to_vec()
}

// Property: the name in a statement is the one short name of that name to import, or the closest
//   one misspelled, plain and in a path. A type of that name elsewhere changes nothing. Two short
//   names of the name leave it to the compiler, and so does one that no path imports. A plain
//   statement leaves the component of each short name that it can mean unprovable.
#[test]
fn a_name_in_a_statement_means_a_short_name() {
    let [not_imported, misspelled] = scalar_reports("Scaler");
    for (written, declared, short_names, unreachable, expected) in [
        (
            "Scalar",
            vec![],
            vec![SCALAR],
            vec![],
            Some((&not_imported, true)),
        ),
        (
            "Scalar",
            vec!["Scalar"],
            vec![SCALAR],
            vec![],
            Some((&not_imported, true)),
        ),
        (
            "Scaler",
            vec![],
            vec![SCALAR],
            vec![],
            Some((&misspelled, false)),
        ),
        (
            "Scaler",
            vec!["Scaler"],
            vec![SCALAR],
            vec![],
            Some((&misspelled, false)),
        ),
        (
            "Scalar",
            vec!["Scalar"],
            vec![SCALAR, OTHER_SCALAR],
            vec![],
            None,
        ),
        (
            "Scalar",
            vec!["Scalar"],
            vec![SCALAR, OTHER_SCALAR],
            vec![OTHER_SCALAR],
            Some((&not_imported, true)),
        ),
        ("Scalar", vec!["Scalar"], vec![SCALAR], vec![SCALAR], None),
        ("Zebra", vec!["Zebra"], vec![SCALAR], vec![], None),
    ] {
        for in_path in [false, true] {
            let at = At(10, written);
            let short_names = short_names.iter();
            let cx = NamesCx {
                declared: declared.clone(),
                short_names_of_keys: short_names
                    .map(|alias| short_name(alias, SCALAR_TYPE.marker))
                    .collect(),
                unreachable: unreachable.clone(),
                ..statement(at, in_path)
            };
            let plan = plan(&cx, &[at]);
            let found = plan.actions[0].is_some().then(|| mistake(&plan.actions[0]));
            let case = format!("`{written}` in a path {in_path} without {unreachable:?}");
            assert_eq!(found, expected, "{case}");
            let is_meant = !in_path && written != "Zebra" && !unreachable.contains(&SCALAR);
            let unprovable = if is_meant {
                scalar_requirements()
            } else {
                vec![]
            };
            assert_eq!(plan.overflow_requirements, unprovable, "{case}");
        }
    }
}

// Property: the edit to a similar short name is offered exactly when that name is in scope and no
//   other entry of the same type binds it. Beside such an entry, nothing is left unprovable.
// Concern: beside the right statement, the edit would bind the type twice.
#[test]
fn a_misspelled_short_name_has_an_edit_where_it_can_be_bound() {
    let at = At(10, "Scaler");
    for (in_scope, other, offers_edit) in [
        (true, OtherEntry::None, true),
        (true, OtherEntry::ForSome, true),
        (true, OtherEntry::ForSame, false),
        (false, OtherEntry::None, false),
    ] {
        let mut cx = NamesCx {
            other_entries: vec![("Person", SCALAR_TYPE.marker, other)],
            ..statement(at, false)
        };
        if in_scope {
            cx.scope.push((SCALAR, true));
        }
        let plan = plan(&cx, &[at]);
        let case = format!("in scope {in_scope}, {other:?}");
        let [_, misspelled] = scalar_reports("Scaler");
        assert_eq!(
            mistake(&plan.actions[0]),
            (&misspelled, offers_edit),
            "{case}"
        );
        let unprovable = if other == OtherEntry::ForSame {
            vec![]
        } else {
            scalar_requirements()
        };
        assert_eq!(plan.overflow_requirements, unprovable, "{case}");
    }
}

// Property: each statement with an unresolved short name is reported, plain or in a path, also
//   after a path that reported the name.
// Concern: two modules each need an import of their own, so a dropped repeat would hide a mistake.
#[test]
fn a_short_name_is_reported_in_each_statement() {
    for (written, report) in [("Scalar", 0), ("Scaler", 1)] {
        for in_path in [false, true] {
            let (first, second) = (At(10, written), At(20, written));
            let mut cx = statement(first, in_path);
            cx.slots.extend(statement(second, in_path).slots);
            cx.statement_keys.push(second);
            let plan = plan(&cx, &[first, second]);
            let expected = &scalar_reports(written)[report];
            for action in &plan.actions {
                assert_eq!(mistake(action).0, expected, "in a path {in_path}");
            }
        }
    }
    let (entry, in_statement) = (At(10, "Scaler"), At(20, "Scaler"));
    let mut cx = statement(in_statement, true);
    cx.slots.push((entry, in_path(false, true)));
    let plan = plan(&cx, &[entry, in_statement]);
    let undeclared = path_type("Scaler", true);
    assert_eq!(mistake(&plan.actions[0]), (&undeclared, false));
    let [_, misspelled] = scalar_reports("Scaler");
    assert_eq!(mistake(&plan.actions[1]), (&misspelled, false));
}

// Property: a full key in a statement is a component, as in a `:` entry. A short name means nothing
//   in such an entry, where the name is left to the compiler.
#[test]
fn a_short_name_counts_in_a_statement_alone() {
    let at = At(10, "ScalarTypeProviderComponent");
    let full_key = plan(&statement(at, false), &[at]);
    let imported = not_imported(SCALAR_TYPE.marker);
    assert_eq!(mistake(&full_key.actions[0]), (&imported, true));
    for written in ["Scalar", "Scaler"] {
        let at = At(10, written);
        let entry = NamesCx {
            statement_keys: vec![],
            declared: vec!["Scalar"],
            ..statement(at, false)
        };
        assert_eq!(plan(&entry, &[at]).actions, [None], "`{written}`");
        let searches = entry.searches.borrow();
        assert!(
            !searches.contains(&"short names".to_owned()),
            "{searches:?}"
        );
    }
}

// Property: a value is reported with the entry's key as written, and with a near miss among the
//   providers of the key's component alone.
#[test]
fn a_value_is_reported_with_a_near_miss_of_its_component() {
    let at = At(10, "GreetHelo");
    for (item, written_key, near_miss) in [
        (
            Some(GREETER.marker),
            "GreeterComponent",
            Some("GreetHello".to_owned()),
        ),
        (Some("shop::OtherComponent"), "OtherComponent", None),
        (Some("cgp::PathCons"), "@app.greeter", None),
        (None, "(u8, u16)", None),
    ] {
        let cx = NamesCx {
            slots: vec![(at, as_value(item, "Person"))],
            written_key,
            providers: vec![
                ("GreetLoudly", GREETER.provider_trait),
                ("GreetHello", GREETER.provider_trait),
                ("GreetHelp", "shop::Other"),
            ],
            ..program(&[GREETER])
        };
        let plan = plan(&cx, &[at]);
        let expected = UnresolvedWiringName::ProviderNotDeclared(ProviderNotDeclared {
            provider: "GreetHelo".to_owned(),
            key: written_key.to_owned(),
            near_miss,
        });
        assert_eq!(mistake(&plan.actions[0]), (&expected, false), "{item:?}");
    }
}

// Property: a value records what its entry leaves unprovable whatever becomes of the name, and only
//   an entry for a component leaves something.
// Concern: the overflow after an entry whose value is declared elsewhere has the same cause.
// Handled: the requirements are recorded before the name is judged.
#[test]
fn a_value_leaves_its_requirements_unprovable_in_each_case() {
    let at = At(10, "GreetHello");
    let provider = At(90, "GreetHello");
    for (item, declared, in_header, expected) in [
        (Some(GREETER.marker), false, false, requirements("Person")),
        (Some(GREETER.marker), true, false, requirements("Person")),
        (Some(GREETER.marker), false, true, requirements("Person")),
        (Some("shop::Text"), false, false, vec![]),
        (None, false, false, vec![]),
    ] {
        let mut cx = NamesCx {
            slots: vec![(at, as_value(item, "Person"))],
            ..program(&[GREETER])
        };
        let mut spans = vec![at];
        if declared {
            cx.declared.push("GreetHello");
        }
        if in_header {
            cx.slots
                .push((provider, NameSlot::<NamesCx>::CgpImplProvider));
            spans.push(provider);
        }
        let plan = plan(&cx, &spans);
        assert_eq!(plan.overflow_requirements, expected, "{item:?}");
        match (declared, in_header) {
            (true, _) => assert_eq!(plan.actions, [None], "the name was not imported"),
            (_, true) => {
                let header =
                    UnresolvedWiringName::CgpImplProviderNotDeclared(CgpImplProviderNotDeclared {
                        provider: "GreetHello".to_owned(),
                    });
                assert_eq!(plan.actions[0], Some(Claim::Drop));
                assert_eq!(mistake(&plan.actions[1]), (&header, false));
            }
            _ => assert!(matches!(plan.actions[0], Some(Claim::Take(_)))),
        }
    }
}

// Property: a provider of a `#[cgp_impl]` header that is declared elsewhere is left, and so is a
//   value that names it.
#[test]
fn a_provider_that_is_declared_elsewhere_is_left() {
    let (value, provider) = (At(10, "GreetHello"), At(90, "GreetHello"));
    let cx = NamesCx {
        slots: vec![
            (value, as_value(Some(GREETER.marker), "Person")),
            (provider, NameSlot::<NamesCx>::CgpImplProvider),
        ],
        declared: vec!["GreetHello"],
        ..program(&[GREETER])
    };
    assert_eq!(plan(&cx, &[value, provider]).actions, [None, None]);
}

// Property: a type in a path is a component to import when it is a whole segment, and otherwise a
//   type that is not declared, whose own header alone is reworded. One that is declared is left.
#[test]
fn a_type_in_a_path_is_imported_or_declared() {
    for (written, whole_segment, declared, expected) in [
        (
            "GreeterComponent",
            true,
            false,
            Some((not_imported(GREETER.marker), true)),
        ),
        (
            "GreeterComponent",
            false,
            false,
            Some((path_type("GreeterComponent", false), false)),
        ),
        (
            "Missing",
            true,
            false,
            Some((path_type("Missing", true), false)),
        ),
        ("Missing", true, true, None),
        ("Missing", false, true, None),
    ] {
        let at = At(10, written);
        let mut cx = NamesCx {
            slots: vec![(at, in_path(false, whole_segment))],
            ..program(&[GREETER])
        };
        if declared {
            cx.declared.push(written);
        }
        let plan = plan(&cx, &[at]);
        let found = plan.actions[0].is_some().then(|| mistake(&plan.actions[0]));
        let expected = expected.as_ref().map(|(name, fix)| (name, *fix));
        assert_eq!(
            found, expected,
            "`{written}`, whole segment {whole_segment}"
        );
        if let Some((UnresolvedWiringName::PathTypeNotDeclared(_), _)) = found {
            let keeps_advice =
                matches!(plan.actions[0], Some(Claim::Take(Action::RewordHeader(_))));
            assert!(keeps_advice, "rustc's advice stays");
        }
        assert!(plan.overflow_requirements.is_empty(), "a path in a key");
    }
}

// Property: the one component of a name that its crate does not export is private, as a key and as
//   a whole segment of a path, beside the trait of it that is exported. The name is left to the
//   compiler when a type of the program has it, when another component does, or when the crate
//   exports none of the traits.
// Concern: a library's hidden component can have the name of one that the program forgot to
//   declare.
// Handled: a component is private only beside a trait that the program could know.
#[test]
fn a_component_that_is_not_exported_is_private() {
    let private = |exported_trait: &str| {
        UnresolvedWiringName::ComponentPrivate(ComponentPrivate {
            component: "GreeterComponent".to_owned(),
            crate_name: "shop".to_owned(),
            exported_trait: exported_trait.to_owned(),
        })
    };
    let at = At(10, "GreeterComponent");
    let (consumer, provider_trait) = (GREETER.consumer, GREETER.provider_trait);
    for slot in [as_key(), in_path(false, true)] {
        for (trios, hidden_traits, declared, expected) in [
            (vec![GREETER], vec![], vec![], Some("Greeter")),
            (
                vec![GREETER],
                vec![provider_trait],
                vec![],
                Some("CanGreet"),
            ),
            (vec![GREETER], vec![consumer], vec![], Some("Greeter")),
            (vec![GREETER], vec![consumer, provider_trait], vec![], None),
            (vec![GREETER], vec![], vec!["GreeterComponent"], None),
            (vec![GREETER, TWIN], vec![], vec![], None),
        ] {
            let hidden = hidden_traits.iter().chain([&GREETER.marker]);
            let cx = NamesCx {
                slots: vec![(at, slot)],
                private: hidden.map(|item| (*item, "shop")).collect(),
                declared,
                ..program(&trios)
            };
            let plan = plan(&cx, &[at]);
            let found = plan.actions[0].is_some().then(|| mistake(&plan.actions[0]));
            let found =
                found.filter(|(name, _)| matches!(name, UnresolvedWiringName::ComponentPrivate(_)));
            let expected = expected.map(private);
            let expected = expected.as_ref().map(|name| (name, false));
            assert_eq!(found, expected, "{trios:?} without {hidden_traits:?}");
        }
    }
    let nested = NamesCx {
        slots: vec![(at, in_path(false, false))],
        private: vec![(GREETER.marker, "shop")],
        ..program(&[GREETER])
    };
    let plan = plan(&nested, &[at]);
    let undeclared = path_type("GreeterComponent", false);
    assert_eq!(mistake(&plan.actions[0]), (&undeclared, false), "nested");
}

// Property: a name that one path reported is dropped in every later path, nested or not, and a path
//   in a value records its requirements all the same.
#[test]
fn a_name_in_paths_is_reported_once() {
    let (first, nested, value) = (At(10, "Missing"), At(20, "Missing"), At(30, "Missing"));
    let component = [At(40, "GreeterComponent"), At(50, "GreeterComponent")];
    let cx = NamesCx {
        slots: vec![
            (first, in_path(false, true)),
            (nested, in_path(false, false)),
            (value, in_path(true, true)),
            (component[0], in_path(false, true)),
            (component[1], in_path(false, true)),
        ],
        ..program(&[GREETER])
    };
    let plan = plan(&cx, &[first, nested, value, component[0], component[1]]);
    assert_eq!(
        mistake(&plan.actions[0]),
        (&path_type("Missing", true), false)
    );
    assert_eq!(plan.actions[1], Some(Claim::Drop), "nested in a segment");
    assert_eq!(plan.actions[2], Some(Claim::Drop), "in a value");
    let import = not_imported(GREETER.marker);
    assert_eq!(mistake(&plan.actions[3]), (&import, true));
    assert_eq!(plan.actions[4], Some(Claim::Drop), "the component again");
    assert_eq!(plan.overflow_requirements, requirements("Person"));
}

// Property: a repeat of a name at one place in the wiring is dropped, and one outside it is left as
//   often as the compiler reports it.
#[test]
fn a_repeat_is_dropped_in_the_wiring_alone() {
    let (wired, elsewhere) = (At(10, "CanWaveComponent"), At(70, "Missing"));
    let cx = NamesCx {
        slots: vec![(wired, as_key())],
        ..program(&[GREETER])
    };
    let plan = plan(&cx, &[wired, elsewhere, wired, elsewhere]);
    assert_eq!(plan.actions, [None, None, Some(Claim::Drop), None]);
}

// Property: a name with a module is no name of an entry, and it is read as a header's.
#[test]
fn a_name_in_a_module_is_read_as_a_header_alone() {
    let at = At(10, "GreeterComponent");
    let in_facade = UnresolvedNameCandidate::<NamesCx> {
        module: Some("crate::facade".to_owned()),
        ..name(at)
    };
    let mut cx = NamesCx {
        slots: vec![(at, as_key())],
        ..program(&[GREETER])
    };
    let candidates = [in_facade.clone(), in_facade];
    let plan = cx.plan_unresolved_names(&candidates);
    assert_eq!(plan.actions, [None, None], "the key of an entry");

    cx.headers = vec![(
        at,
        ProviderHeader::<NamesCx> {
            impl_did: "GreetHello",
            written: "Greeter".to_owned(),
            args: vec![Some("__Context__".to_owned())],
            provider_trait: GREETER.provider_trait,
            marker: GREETER.marker,
        },
    )];
    let plan = cx.plan_unresolved_names(&candidates);
    let (found, has_fix) = mistake(&plan.actions[0]);
    assert!(matches!(found, UnresolvedWiringName::ComponentNotInModule(_)) && !has_fix);
    assert_eq!(plan.actions[1], Some(Claim::Drop), "a repeat at a header");

    let in_scope = cx.plan_unresolved_names(&[UnresolvedNameCandidate::<NamesCx> {
        module: None,
        ..candidates[0].clone()
    }]);
    assert_eq!(
        mistake(&in_scope.actions[0]),
        (&not_imported(GREETER.marker), true),
        "the entry's key comes before the header",
    );
}

// Property: a header that lacks the import of its component gets the fix that inserts it.
#[test]
fn a_header_gets_the_import_of_its_component() {
    let at = At(10, "GreeterComponent");
    let cx = NamesCx {
        headers: vec![(
            at,
            ProviderHeader::<NamesCx> {
                impl_did: "GreetHello",
                written: "Greeter".to_owned(),
                args: vec![Some("__Context__".to_owned())],
                provider_trait: GREETER.provider_trait,
                marker: GREETER.marker,
            },
        )],
        ..program(&[GREETER])
    };
    let plan = plan(&cx, &[at]);
    let import = not_imported(GREETER.marker);
    assert_eq!(mistake(&plan.actions[0]), (&import, true));
}

// Property: a plan searches the program once for its components, and once for each name.
#[test]
fn a_plan_searches_the_program_once_for_each_question() {
    let spans = [
        At(10, "GreetHelo"),
        At(20, "GreetHelo"),
        At(30, "Missing"),
        At(40, "CanWaveComponent"),
    ];
    let cx = NamesCx {
        slots: vec![
            (spans[0], as_value(Some(GREETER.marker), "Person")),
            (spans[1], as_value(Some(GREETER.marker), "Robot")),
            (spans[2], in_path(false, true)),
            (spans[3], as_key()),
        ],
        ..program(&[GREETER])
    };
    let plan = plan(&cx, &spans);
    let both = [requirements("Person"), requirements("Robot")].concat();
    assert_eq!(plan.overflow_requirements, both);
    let mut searches = cx.searches.take();
    searches.sort();
    assert_eq!(searches, ["GreetHelo", "Missing", "components"]);
}
