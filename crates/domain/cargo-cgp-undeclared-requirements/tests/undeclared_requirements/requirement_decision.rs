//! Tests for the decision on a component's requirement, over a program given as lists.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::TraitParam;
use cargo_cgp_undeclared_requirements::{
    ClassifyUndeclaredRequirement as _, DetectedUndeclaredRequirement, UnmetRequirement,
    is_ill_formed_by_requirements, names_requirement_text, share_a_name,
};

use crate::undeclared_requirements::definition_cx::{
    CALL, Change, IN_METHOD, PROVIDER_IMPL, ProgramCx, at, context_impl, error_bound, header,
    requires, shop,
};

/// The header of the test provider, outside its method.
const HEADER: ByteRange = ByteRange { lo: 105, hi: 112 };

/// The program [`shop`] after `change`.
fn with(change: Change) -> ProgramCx {
    let mut program = shop();
    change(&mut program);
    program
}

/// The requirement that the bound `in_error` by `trait_did` leaves, written `bound`, with the type
/// that it imports.
fn unmet(
    trait_did: &'static str,
    in_error: &str,
    bound: &str,
    type_name: Option<&str>,
) -> UnmetRequirement<&'static str> {
    UnmetRequirement {
        trait_did,
        bound: bound.to_owned(),
        type_name: type_name.map(str::to_owned),
        bare_uses: Vec::new(),
        error_bounds: vec![error_bound(in_error, "?Context")],
        is_declarable: true,
        named_items: vec![(
            bound.split('<').next().unwrap_or(bound).to_owned(),
            trait_did,
        )],
    }
}

// Property: the postcondition of `classify_undeclared_requirement` on the provider's places: it is
//   found from its header, a signature, the body of a method, and the call of its macro, and not
//   from elsewhere.
#[test]
fn a_provider_is_found_from_every_place_of_its_impl() {
    let expected = DetectedUndeclaredRequirement {
        provider_trait: "Greeter".to_owned(),
        provider: "GreetHello".to_owned(),
        impl_did: PROVIDER_IMPL,
        requirements: vec![
            unmet("shop::HasName", "HasName", "HasName", None),
            unmet(
                "cgp::HasErrorType",
                "HasErrorType",
                "HasErrorType",
                Some("Error"),
            ),
        ],
    };
    for caret in [
        HEADER,
        at(100, 200),
        at(142, 148),
        IN_METHOD,
        at(150, 180),
        at(195, 200),
        CALL,
        at(90, 99),
    ] {
        let detected = shop().classify_undeclared_requirement(caret);
        assert_eq!(detected.as_ref(), Some(&expected), "at {caret:?}");
    }
    for caret in [at(95, 99), at(195, 205), at(0, 5)] {
        let detected = shop().classify_undeclared_requirement(caret);
        assert_eq!(detected, None, "at {caret:?}");
    }
}

// Property: an impl that is no provider's is passed, and the first provider at the caret decides.
// Concern: a provider without an unmet requirement could pass the search on to the next impl.
// Handled: the search ends at the first provider, whose list is then empty.
#[test]
fn the_first_provider_at_the_caret_decides() {
    let no_providers = [
        (
            "a trait of no component",
            header("shop::CanGreet", "GreetHello", Some("?Context")),
        ),
        (
            "the impl that delegates",
            header("shop::Greeter", "?Provider", Some("?Context")),
        ),
        (
            "a context of the program",
            header("shop::Greeter", "GreetHello", Some("App")),
        ),
        ("no context", header("shop::Greeter", "GreetHello", None)),
    ];
    for (why, passed) in no_providers {
        let mut program = shop();
        program.context_impls = vec![context_impl("impl First", 100, CALL)];
        program.headers.push(("impl First", passed));
        let found = program.classify_undeclared_requirement(HEADER);
        assert_eq!(found, None, "{why}");
        program
            .context_impls
            .push(context_impl(PROVIDER_IMPL, 100, CALL));
        let found = program.classify_undeclared_requirement(HEADER);
        assert_eq!(
            found.map(|found| found.impl_did),
            Some(PROVIDER_IMPL),
            "{why}"
        );
    }
    let mut program = shop();
    let satisfied = header("shop::Greeter", "GreetFirst", Some("?Context"));
    program.headers.push(("impl First", satisfied));
    program
        .context_impls
        .insert(0, context_impl("impl First", 100, CALL));
    assert_eq!(program.classify_undeclared_requirement(HEADER), None);
}

// Property: a definition inside a method's body decides for its own places, whether or not it is a
//   provider, and the provider around it for the rest of the body.
// Concern: both name their context `__Context__`, so an error on the inner one could be taken for
//   the outer provider's.
// Handled: an impl around the caret goes before a body that holds it, and of two bodies the inner.
#[test]
fn a_definition_inside_a_body_decides_for_itself() {
    let mut inner = context_impl("impl Inner", 155, at(152, 154));
    inner.range = at(155, 175);
    inner.method_bodies = vec![at(165, 172)];
    for (what, inner_header, expected) in [
        (
            "a provider",
            header("shop::Greeter", "GreetInner", Some("?Context")),
            Some("impl Inner"),
        ),
        (
            "a function",
            header("fns::Wave", "?Context", Some("?Context")),
            None,
        ),
    ] {
        let mut program = shop();
        program.context_impls.push(inner.clone());
        program.headers.push(("impl Inner", inner_header));
        let name = requires("shop::HasName", "HasName", "?Context");
        program.required.push(("impl Inner", name));
        // The macro writes the provider's marker for the same text, without a method.
        let marker = context_impl("impl Marker", 100, CALL);
        program.context_impls.insert(0, marker);
        program.context_impls[0].method_bodies.clear();
        let of_marker = header("cgp::IsProviderFor", "GreetHello", Some("Key"));
        program.headers.push(("impl Marker", of_marker));
        let found = |caret| {
            let found = program.classify_undeclared_requirement(caret);
            found.map(|found| found.impl_did)
        };
        for caret in [at(153, 154), at(156, 158), at(166, 168)] {
            assert_eq!(found(caret), expected, "{what} at {caret:?}");
        }
        assert_eq!(found(at(176, 178)), Some(PROVIDER_IMPL), "around {what}");
    }
}

// Property: for all requirements of a trait, the answer holds those on the context that do not hold
//   under the impl's declarations, in the order of the trait, and nothing is left when none is.
#[test]
fn only_an_unmet_bound_on_the_context_is_a_requirement() {
    let names = |program: ProgramCx| -> Vec<String> {
        let found = program.classify_undeclared_requirement(HEADER);
        let requirements = found.map_or(Vec::new(), |found| found.requirements);
        requirements.into_iter().map(|unmet| unmet.bound).collect()
    };
    let declared = with(|program| {
        program.declared = vec![(PROVIDER_IMPL, ("HasName", "?Context"))];
    });
    assert_eq!(names(declared), ["HasErrorType"]);
    let declared_elsewhere = with(|program| {
        program.declared = vec![("impl Other", ("HasName", "?Context"))];
    });
    assert_eq!(names(declared_elsewhere), ["HasName", "HasErrorType"]);
    let on_another_type = with(|program| program.required[0].1.bounded = "?Item");
    assert_eq!(names(on_another_type), ["HasErrorType"]);
    let all_declared = with(|program| {
        program.declared = vec![
            (PROVIDER_IMPL, ("HasName", "?Context")),
            (PROVIDER_IMPL, ("HasErrorType", "?Context")),
        ];
    });
    assert_eq!(all_declared.classify_undeclared_requirement(HEADER), None);
}

// Property: a requirement that the trait has several times is listed once, at its first place, and
//   two that only read alike are both listed.
// Concern: the help writes `one::HasTag` and `two::HasTag` alike, so an equal text does not make a
//   repeat.
// Handled: a repeat has the same trait and the same text in an error too, which has the paths.
#[test]
fn a_repeated_requirement_is_listed_once() {
    let mut program = shop();
    let [name, error] = [0, 1].map(|at| program.required[at]);
    let of_one = requires("one::HasTag", "one::HasTag", "?Context");
    let of_two = requires("two::HasTag", "two::HasTag", "?Context");
    let tag_of = |bound| (PROVIDER_IMPL, requires("shop::TagFor", bound, "?Context"));
    program.required = vec![
        error,
        name,
        (PROVIDER_IMPL, of_one),
        name,
        (PROVIDER_IMPL, of_two),
        tag_of("TagFor<u8>"),
        error,
        tag_of("TagFor<u16>"),
        (PROVIDER_IMPL, of_one),
        tag_of("TagFor<u8>"),
    ];
    program.module_names = vec![
        (PROVIDER_IMPL, "one::HasTag", "HasTag"),
        (PROVIDER_IMPL, "two::HasTag", "HasTag"),
    ];
    let found = program.classify_undeclared_requirement(HEADER);
    let requirements = found.expect("no requirement is declared").requirements;
    let bounds: Vec<&str> = requirements.iter().map(|unmet| &*unmet.bound).collect();
    assert_eq!(
        bounds,
        [
            "HasErrorType",
            "HasName",
            "HasTag",
            "HasTag",
            "TagFor<u8>",
            "TagFor<u16>"
        ]
    );
}

/// A requirement that names `items`, each by its name and its path.
fn naming(items: &[(&str, &'static str)]) -> UnmetRequirement<&'static str> {
    let items = items.iter().map(|&(name, item)| (name.to_owned(), item));
    UnmetRequirement {
        named_items: items.collect(),
        ..giving(&[])
    }
}

// Property: requirements share a name exactly when it stands for two items among all that they
//   name, in one requirement or in two. An item that is named twice shares nothing, and neither do
//   two items by other names.
#[test]
fn a_name_is_shared_by_two_items_alone() {
    let tag = ("HasTag", "one::HasTag");
    let red = ("Red", "one::Red");
    for (requirements, expected) in [
        (vec![], false),
        (vec![naming(&[tag, red])], false),
        (vec![naming(&[tag, red, red]), naming(&[tag])], false),
        (vec![naming(&[tag, red, ("Red", "two::Red")])], true),
        (
            vec![naming(&[tag]), naming(&[("HasTag", "two::HasTag")])],
            true,
        ),
        (
            vec![naming(&[tag]), naming(&[("Tagged", "two::HasTag")])],
            false,
        ),
        (
            vec![naming(&[tag, red]), naming(&[tag, ("Red", "two::Red")])],
            true,
        ),
        // A trait and a type of one name.
        (vec![naming(&[tag, ("HasTag", "one::kinds::HasTag")])], true),
    ] {
        assert_eq!(share_a_name(&requirements), expected, "{requirements:?}");
    }
}

// Property: a requirement says whether the attribute can hold its bound, for its own impl.
#[test]
fn a_requirement_says_whether_an_attribute_can_hold_it() {
    for (of, expected) in [(PROVIDER_IMPL, false), ("impl Other", true)] {
        let program = with(|program| program.undeclarable = vec![]);
        let program = ProgramCx {
            undeclarable: vec![(of, "HasName")],
            ..program
        };
        let found = program.classify_undeclared_requirement(HEADER);
        let requirements = found.expect("two requirements are unmet").requirements;
        let declarable: Vec<bool> = requirements
            .iter()
            .map(|unmet| unmet.is_declarable)
            .collect();
        assert_eq!(declarable, [expected, true], "{of}");
    }
}

// Property: a requirement has the bare uses of its type in the provider, and one without a type to
//   import has none.
#[test]
fn a_requirement_has_the_bare_uses_of_its_type() {
    let mut program = shop();
    program.bare = vec![
        (PROVIDER_IMPL, "Error", at(110, 115)),
        (PROVIDER_IMPL, "HasName", at(120, 127)),
        ("impl Other", "Error", at(300, 305)),
        (PROVIDER_IMPL, "Error", IN_METHOD),
    ];
    let found = program.classify_undeclared_requirement(HEADER);
    let requirements = found.expect("two requirements are unmet").requirements;
    let uses: Vec<_> = requirements
        .iter()
        .map(|unmet| &unmet.bare_uses[..])
        .collect();
    assert_eq!(uses, [&[][..], &[at(110, 115), IN_METHOD]]);
}

// Property: the provider trait and each requirement have the name that the module around the impl
//   has for the trait, with the arguments of the bound, and any other name where it has none.
#[test]
fn a_requirement_has_the_name_that_the_module_gives_it() {
    let mut program = shop();
    let compares = requires("shop::CanCompare", "CanCompare<?Context>", "?Context");
    program.required = vec![(PROVIDER_IMPL, compares), program.required[1]];
    program.module_names = vec![
        (PROVIDER_IMPL, "shop::Greeter", "GreetProvider"),
        (PROVIDER_IMPL, "shop::CanCompare", "Compares"),
        ("another impl", "cgp::HasErrorType", "FailsWith"),
    ];
    let found = program.classify_undeclared_requirement(HEADER);
    let found = found.expect("two requirements are unmet");
    assert_eq!(found.provider_trait, "GreetProvider");
    assert_eq!(
        found.requirements,
        [
            unmet(
                "shop::CanCompare",
                "CanCompare<?Context>",
                "Compares<Self>",
                None
            ),
            unmet(
                "cgp::HasErrorType",
                "HasErrorType",
                "HasErrorType",
                Some("Error")
            ),
        ]
    );
}

// Property: the message names the provider with its arguments and each bound with the context as
//   `Self`. A bound has a type to import exactly when its trait is an abstract type's without a
//   parameter of its own.
#[test]
fn a_requirement_says_whether_an_import_declares_it() {
    let mut program = shop();
    program.headers[0].1.self_type = "GreetWith<?Inner>";
    let compares = requires("shop::CanCompare", "CanCompare<?Context>", "?Context");
    program.required = vec![(PROVIDER_IMPL, compares), program.required[1]];
    program
        .trait_at("cgp::HasErrorType")
        .params
        .push(TraitParam {
            name: "Tag".to_owned(),
            is_type: true,
        });
    let found = program
        .classify_undeclared_requirement(HEADER)
        .expect("two requirements are unmet");
    assert_eq!(found.provider, "GreetWith<Inner>");
    assert_eq!(
        found.requirements,
        [
            unmet(
                "shop::CanCompare",
                "CanCompare<?Context>",
                "CanCompare<Self>",
                None
            ),
            unmet("cgp::HasErrorType", "HasErrorType", "HasErrorType", None),
        ]
    );
}

// Property: for all messages of an error, `names_requirement_text` holds exactly when the bound
//   that fails, or one that fails for that reason, is a requirement or a supertrait of one, with
//   the same arguments and on the context. A requirement over every lifetime counts for each.
// Relies on: the tests of `is_instance_over_lifetimes` in `cargo-cgp-bound-text`.
#[test]
fn a_message_names_a_requirement_by_its_whole_bound() {
    let mut program = shop();
    program.required = vec![
        (
            PROVIDER_IMPL,
            requires("shop::TagFor", "TagFor<?Context, u32>", "?Context"),
        ),
        (
            PROVIDER_IMPL,
            requires("shop::HasMore", "one::HasMore", "?Context"),
        ),
        (
            PROVIDER_IMPL,
            requires("shop::CanBorrow", "for<'b> CanBorrow<'b>", "?Context"),
        ),
    ];
    program.supertraits = vec![("one::HasMore", "HasBase"), ("HasOther", "HasName")];
    let found = program.classify_undeclared_requirement(HEADER);
    let requirements = found.expect("no requirement is declared").requirements;
    let names = |text: &str| names_requirement_text(text, &requirements);
    for bound in ["TagFor<__Context__, u32>", "one::HasMore", "HasBase"] {
        let unmet = format!("the trait bound `__Context__: {bound}` is not satisfied");
        assert!(names(&unmet), "{unmet}");
        assert!(names(&format!("{unmet} in `Named<__Context__>`")));
        let behind = format!("required for `__Context__` to implement `{bound}`");
        assert!(names(&behind), "{behind}");
        let on_other = format!("the trait bound `Item: {bound}` is not satisfied");
        assert!(!names(&on_other), "{on_other}");
        let of_other = format!("required for `Item` to implement `{bound}`");
        assert!(!names(&of_other), "{of_other}");
        assert!(!names(&format!("required by a bound in `{bound}`")));
    }
    for bound in ["TagFor<__Context__, u8>", "two::HasMore", "HasName"] {
        let unmet = format!("the trait bound `__Context__: {bound}` is not satisfied");
        assert!(!names(&unmet), "{unmet}");
        let behind = format!("required for `__Context__` to implement `{bound}`");
        assert!(!names(&behind), "{behind}");
    }
    for (binder, path) in [("", "CanBorrow<'static>"), ("for<'c> ", "CanBorrow<'c>")] {
        let unmet = format!("the trait bound `{binder}__Context__: {path}` is not satisfied");
        assert!(names(&unmet), "{unmet}");
        let behind = format!("required for `__Context__` to implement `{binder}{path}`");
        assert!(names(&behind), "{behind}");
    }
    let on_other = "the trait bound `for<'b> Item: CanBorrow<'b>` is not satisfied";
    assert!(!names(on_other), "{on_other}");
    assert!(!names_requirement_text::<&str>(
        "the trait bound `__Context__: HasBase` is not satisfied",
        &[]
    ));
}

/// The requirement whose trait gives `types`, as an error writes them.
fn giving(types: &[&str]) -> UnmetRequirement<&'static str> {
    let mut bound = error_bound("HasItem", "?Context");
    bound.types = types.iter().map(|&ty| ty.to_owned()).collect();
    UnmetRequirement {
        trait_did: "shop::HasItem",
        bound: "HasItem".to_owned(),
        type_name: None,
        bare_uses: Vec::new(),
        error_bounds: vec![bound],
        is_declarable: true,
        named_items: Vec::new(),
    }
}

// Property: a type is ill-formed by the requirements exactly when it holds a type that they give
//   and names the context nowhere else.
// Concern: the declaration of the requirements leaves a second fault of the type, whose error is
//   then the only one that names it.
// Handled: any other place of the context keeps the error, also inside a type that only starts with
//   the name of a given one.
#[test]
fn a_type_is_ill_formed_by_the_requirements_that_give_its_parts() {
    const ERROR: &str = "<__Context__ as HasErrorType>::Error";
    const ITEM: &str = "<__Context__ as HasItem<<__Context__ as HasErrorType>::Error>>::Item";
    let requirements = [giving(&[ERROR]), giving(&[ITEM])];
    for (ty, expected) in [
        (ERROR.to_owned(), true),
        (format!("Result<{ERROR}, Vec<{ERROR}>>"), true),
        (format!("Result<{ITEM}, {ERROR}>"), true),
        (format!("(Named<__Context__>, {ERROR})"), false),
        (format!("Option<{ERROR}Kind>"), false),
        (format!("Option<({ERROR}, {ERROR}_2)>"), false),
        (
            format!("(<__Context__ as HasItem<u8>>::Item, {ERROR})"),
            false,
        ),
        ("Option<u8>".to_owned(), false),
    ] {
        for text in [
            format!("the type `{ty}` is not well-formed"),
            format!("impl has extra requirement `{ty} well-formed`"),
        ] {
            let found = is_ill_formed_by_requirements(&text, &requirements);
            assert_eq!(found, expected, "{text}");
        }
    }
    let of_error = "the type `<__Context__ as HasErrorType>::Error` is not well-formed";
    assert!(!is_ill_formed_by_requirements(of_error, &requirements[1..]));
    let bound = "the trait bound `__Context__: HasErrorType` is not satisfied";
    assert!(!is_ill_formed_by_requirements(bound, &requirements));
}
