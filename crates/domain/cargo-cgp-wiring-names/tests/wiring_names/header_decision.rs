//! Tests for the component that a provider header derives.

use cargo_cgp_wiring_names::{
    AttributeSource, ClassifyDerivedComponentName as _, ClassifyKeyWithoutLifetimes as _,
    ComponentNotImported, ComponentNotInModule, ComponentPrivate, DerivedComponentFix as _,
    DerivedComponentName, DerivesAnotherStruct as _, HeaderArgs as _, HeaderComponentMistake as _,
    ProviderHeader, UnresolvedWiringName,
};

use crate::wiring_names::names_cx::{At, GREETER, IMPL_START, NamesCx, PROVIDER_END, program};

/// Where the trait's name of each header is.
const NAME: At = At(700, "Greeter");

/// A header that writes the provider trait of [`GREETER`] as `written`, with `args`.
fn header(written: &str, args: &[Option<&str>]) -> ProviderHeader<NamesCx> {
    ProviderHeader::<NamesCx> {
        impl_did: "GreetHello",
        written: written.to_owned(),
        args: args.iter().map(|arg| arg.map(str::to_owned)).collect(),
        provider_trait: GREETER.provider_trait,
        marker: GREETER.marker,
    }
}

/// A program whose headers stand under `#[cgp_impl(new GreetHello)]`, and whose component's key
/// takes `key_params`, of the trait's `trait_params`.
fn with_params(key_params: &[&'static str], trait_params: &[&'static str]) -> NamesCx {
    NamesCx {
        params: vec![
            (GREETER.marker, key_params.to_vec()),
            (GREETER.provider_trait, trait_params.to_vec()),
        ],
        attribute: Some(AttributeSource::HoldsProvider {
            before: "#[cgp_impl(new ".to_owned(),
            provider: "GreetHello".to_owned(),
        }),
        ..program(&[GREETER])
    }
}

/// The mistake of a header for the component of [`GREETER`], which its crate `shop` does not
/// export.
fn private() -> UnresolvedWiringName {
    UnresolvedWiringName::ComponentPrivate(ComponentPrivate {
        component: "GreeterComponent".to_owned(),
        crate_name: "shop".to_owned(),
        exported_trait: "Greeter".to_owned(),
    })
}

/// The names of a header that writes the trait's name as `written`, for a component whose key is
/// declared as `component`, with `attribute` as the header's attribute naming it.
fn derived(written: &str, component: &str, attribute: &str) -> DerivedComponentName {
    DerivedComponentName {
        derived: format!("{written}Component"),
        written: written.to_owned(),
        provider_trait: "Greeter".to_owned(),
        component: component.to_owned(),
        attribute: Some(attribute.to_owned()),
        imports_component: false,
    }
}

// Property: the postcondition of `header_component_mistake`.
#[test]
fn a_header_is_told_what_its_derived_component_lacks() {
    let plain = with_params(&[], &["Context"]);
    let mistake = |cx: &NamesCx, written, name, module| {
        cx.header_component_mistake(&header(written, &[Some("__Context__")]), name, module)
    };
    assert_eq!(
        mistake(&plain, "Greeter", "GreeterComponent", None),
        Some(UnresolvedWiringName::ComponentNotImported(
            ComponentNotImported {
                component: "GreeterComponent".to_owned(),
                path: "crate::shop::GreeterComponent".to_owned(),
            }
        )),
    );
    assert_eq!(
        mistake(&plain, "Greeter", "GreeterComponent", Some("crate::facade")),
        Some(UnresolvedWiringName::ComponentNotInModule(
            ComponentNotInModule {
                component: "GreeterComponent".to_owned(),
                module: "crate::facade".to_owned(),
                trait_path: "crate::shop::Greeter".to_owned(),
            }
        )),
    );
    assert_eq!(
        mistake(&plain, "Hello", "HelloComponent", None),
        Some(UnresolvedWiringName::DerivedComponentName(derived(
            "Hello",
            "GreeterComponent",
            "#[cgp_impl(new GreetHello: crate::shop::GreeterComponent)]",
        ))),
    );
    let parameterized = with_params(&["T"], &["Context", "T"]);
    let of_u32 = header("Greeter", &[Some("__Context__"), Some("u32")]);
    assert_eq!(
        parameterized.header_component_mistake(&of_u32, "GreeterComponent", None),
        Some(UnresolvedWiringName::DerivedComponentName(derived(
            "Greeter",
            "GreeterComponent<T>",
            "#[cgp_impl(new GreetHello: crate::shop::GreeterComponent<u32>)]",
        ))),
    );
}

// Property: a name that the header does not derive, and an exported component that nothing can
//   import, leave the error to the compiler.
#[test]
fn a_header_without_a_known_mistake_is_left() {
    let cx = with_params(&[], &["Context"]);
    let header = header("Greeter", &[Some("__Context__")]);
    let other = cx.header_component_mistake(&header, "OtherComponent", None);
    assert_eq!(other, None, "another name");
    let unreachable = NamesCx {
        unreachable: vec![GREETER.marker],
        ..cx
    };
    let mistake = unreachable.header_component_mistake(&header, "GreeterComponent", None);
    assert_eq!(mistake, None, "no import path");
}

// Property: a component that its crate does not export is private under each name that a header can
//   derive, through each path, since an attribute that names the key would not resolve either.
#[test]
fn a_component_that_is_not_exported_is_private() {
    for (written, name, params, module) in [
        ("Greeter", "GreeterComponent", vec![], None),
        ("Greeter", "GreeterComponent", vec![], Some("shop")),
        ("Hello", "HelloComponent", vec![], None),
        ("Greeter", "GreeterComponent", vec!["T"], None),
    ] {
        let cx = NamesCx {
            private: vec![(GREETER.marker, "shop")],
            ..with_params(&params, &["Context"])
        };
        let header = header(written, &[Some("__Context__")]);
        let mistake = cx.header_component_mistake(&header, name, module);
        assert_eq!(mistake, Some(private()), "`{written}`, {params:?}");
    }
}

// Property: a key goes by its name where it is in scope and by its path elsewhere, or by its name
//   when it has no path, and an import by name is told from one by a glob.
#[test]
fn a_key_is_written_as_the_header_can_name_it() {
    for (scope, unreachable, key, imports_component) in [
        (vec![], vec![], "crate::shop::GreeterComponent", false),
        (vec![], vec![GREETER.marker], "GreeterComponent", false),
        (
            vec![(GREETER.marker, false)],
            vec![],
            "GreeterComponent",
            false,
        ),
        (
            vec![(GREETER.marker, true)],
            vec![],
            "GreeterComponent",
            true,
        ),
    ] {
        let cx = NamesCx {
            scope: scope.clone(),
            unreachable: unreachable.clone(),
            ..with_params(&[], &["Context"])
        };
        let header = header("Hello", &[Some("__Context__")]);
        let mistake = cx.header_component_mistake(&header, "HelloComponent", None);
        let attribute = format!("#[cgp_impl(new GreetHello: {key})]");
        let expected = DerivedComponentName {
            imports_component,
            ..derived("Hello", "GreeterComponent", &attribute)
        };
        assert_eq!(
            mistake,
            Some(UnresolvedWiringName::DerivedComponentName(expected)),
            "scope {scope:?}, unreachable {unreachable:?}",
        );
    }
}

// Property: each parameter of the key takes the argument at the place of the trait's parameter of
//   that name, or keeps its name, and the answer tells whether each was written.
#[test]
fn a_key_takes_the_arguments_that_the_header_writes() {
    let context = Some("__Context__");
    for (key_params, trait_params, args, expected, all_written) in [
        (vec![], vec!["Context"], vec![context], vec![], true),
        (
            vec!["T"],
            vec!["Context", "Code", "T"],
            vec![context, Some("u8"), Some("u32")],
            vec!["u32"],
            true,
        ),
        (
            vec!["'a", "T"],
            vec!["'a", "Context", "T"],
            vec![Some("'static"), context, Some("u32")],
            vec!["'static", "u32"],
            true,
        ),
        // The header leaves the lifetime out, so no argument has a known place.
        (
            vec!["'a", "T"],
            vec!["'a", "Context", "T"],
            vec![context, Some("u32")],
            vec!["'a", "T"],
            false,
        ),
        (
            vec!["Other", "T"],
            vec!["Context", "T"],
            vec![context, Some("u32")],
            vec!["Other", "u32"],
            false,
        ),
        (
            vec!["T"],
            vec!["Context", "T"],
            vec![context, None],
            vec!["T"],
            false,
        ),
        (vec!["T"], vec!["Context", "T"], vec![], vec!["T"], false),
    ] {
        let cx = with_params(&key_params, &trait_params);
        let given = cx.header_args(&header("Greeter", &args));
        let expected: Vec<String> = expected.into_iter().map(str::to_owned).collect();
        assert_eq!(given, (expected, all_written), "{key_params:?} of {args:?}");
    }
}

// Property: the fix names the key in the attribute, and imports it when it is not in scope and the
//   module has a place for a `use` line.
#[test]
fn a_fix_names_the_key_and_imports_it_where_it_can() {
    let named = |key: &str| (At(PROVIDER_END, ""), format!(": {key}"));
    let import = (
        At(0, ""),
        "    use crate::shop::GreeterComponent;\n".to_owned(),
    );
    let kept = (NAME, "Greeter".to_owned());
    let both = "import the component and name it in the attribute";
    let alone = "name the component in the attribute";
    for (in_scope, has_place, message, parts) in [
        (
            true,
            true,
            alone,
            vec![named("GreeterComponent"), kept.clone()],
        ),
        (
            false,
            true,
            both,
            vec![import, named("GreeterComponent"), kept.clone()],
        ),
        (
            false,
            false,
            alone,
            vec![named("crate::shop::GreeterComponent"), kept],
        ),
    ] {
        let mut cx = with_params(&[], &["Context"]);
        if in_scope {
            cx.scope.push((GREETER.marker, true));
        }
        if !has_place {
            cx.use_place = None;
        }
        let header = header("Hello", &[Some("__Context__")]);
        let fix = cx
            .derived_component_fix(&header, NAME, false)
            .expect("a fix");
        assert_eq!(fix.message, message);
        assert_eq!(fix.parts, parts, "{message}");
        assert!(fix.machine_applicable, "{message}");
    }
}

// Property: the fix is machine-applicable when the header writes each argument, and one path alone
//   imports a key that the fix imports.
#[test]
fn a_fix_with_a_choice_is_not_machine_applicable() {
    for (args, several_paths, in_scope, expected) in [
        (vec![Some("C"), Some("u32")], false, false, true),
        (vec![Some("C")], false, false, false),
        (vec![Some("C")], false, true, false),
        (vec![Some("C"), Some("u32")], true, false, false),
        // The fix imports nothing, so the paths do not count.
        (vec![Some("C"), Some("u32")], true, true, true),
    ] {
        let mut cx = with_params(&["T"], &["Context", "T"]);
        if several_paths {
            cx.several_paths.push(GREETER.marker);
        }
        if in_scope {
            cx.scope.push((GREETER.marker, true));
        }
        let fix = cx.derived_component_fix(&header("Greeter", &args), NAME, false);
        assert_eq!(
            fix.expect("a fix").machine_applicable,
            expected,
            "{args:?}, several paths {several_paths}, in scope {in_scope}",
        );
    }
}

// Property: a header has no fix when its attribute is not found, or when nothing imports its key.
#[test]
fn a_header_without_an_editable_attribute_has_no_fix() {
    let header = header("Hello", &[Some("__Context__")]);
    let above = |before: &str| NamesCx {
        attribute: Some(AttributeSource::AboveImpl {
            before: before.to_owned(),
        }),
        ..with_params(&[], &["Context"])
    };
    let plain = above("#[cgp_provider]\n").derived_component_fix(&header, NAME, false);
    let place = At(IMPL_START - 2, "");
    let parts = plain.expect("the attribute takes the key").parts;
    assert_eq!(parts[2], (place, "(GreeterComponent)".to_owned()));
    let conditional = above("#[cfg_attr(all(), cgp_provider)]\n");
    assert_eq!(
        conditional.derived_component_fix(&header, NAME, false),
        None
    );
    let unreachable = NamesCx {
        unreachable: vec![GREETER.marker],
        ..above("#[cgp_provider]\n")
    };
    assert_eq!(
        unreachable.derived_component_fix(&header, NAME, false),
        None
    );
}

/// The struct of the derived name that is no component's key.
const OTHER: &str = "here::GreeterComponent";
const MISSING: &str = "missing generics for struct `GreeterComponent`";
const UNMARKED: &str = "the trait bound `GreetHello: IsProviderFor<GreeterComponent, C>` is not \
                        satisfied";

// Property: an `E0107` on a key without its parameters is taken only with each of its signs: a
//   header at the caret, whose derived name is its component's, a key with parameters, and that key
//   in the message.
#[test]
fn a_key_without_its_parameters_is_read_only_with_each_sign() {
    let of_trait = "missing generics for trait `Greeter`";
    for signs in 0..16_u32 {
        let sign = |bit: u32| signs & (1 << bit) != 0;
        let params: &[&str] = if sign(0) { &["T"] } else { &[] };
        let written = if sign(1) { "Greeter" } else { "Hello" };
        let message = if sign(2) { MISSING } else { of_trait };
        let mut cx = with_params(params, &["Context", "T"]);
        if sign(3) {
            let args = [Some("__Context__"), Some("u32")];
            cx.headers = vec![(NAME, header(written, &args))];
        }
        let found = cx.classify_derived_component_name(NAME, message);
        assert_eq!(found.is_some(), signs == 15, "signs {signs:04b}");
        if let Some((impl_did, mistake, fix)) = found {
            let attribute = "#[cgp_impl(new GreetHello: crate::shop::GreeterComponent<u32>)]";
            let expected = derived("Greeter", "GreeterComponent<T>", attribute);
            let expected = UnresolvedWiringName::DerivedComponentName(expected);
            assert_eq!((impl_did, mistake), ("GreetHello", expected));
            assert!(fix.is_some(), "the attribute can be edited");
        }
    }
}

// Property: a header derives another struct exactly when its macro marked the provider for a struct
//   of the derived name that is not the component's key.
#[test]
fn a_header_derives_another_struct_by_what_its_macro_marked() {
    let header = header("Greeter", &[Some("__Context__")]);
    for (marked, expected) in [
        (Some(OTHER), true),
        // The macro read the right key, or the attribute named one of another name.
        (Some(GREETER.marker), false),
        (Some("shop::WaverComponent"), false),
        (None, false),
    ] {
        let mut cx = with_params(&[], &["Context"]);
        cx.marked = marked.into_iter().map(|key| ("GreetHello", key)).collect();
        assert_eq!(cx.derives_another_struct(&header), expected, "{marked:?}");
    }
}

// Property: both errors on a header that derives another struct give one mistake, each at its own
//   place, and an error at the place of the other gives none. An `E0277` on any other header is
//   left, also when the key lacks its parameters.
// Concern: the provider of a correct header can fail to be marked for another reason.
// Handled: the key that the macro marked it for has to be another struct.
#[test]
fn both_errors_on_another_struct_are_one_mistake() {
    let provider = At(400, "GreetHello");
    let mut cx = with_params(&["T"], &["Context", "T"]);
    let of_impl = header("Greeter", &[Some("C"), Some("u32")]);
    cx.headers = vec![(NAME, of_impl.clone())];
    cx.provider_headers = vec![(provider, of_impl)];
    assert_eq!(cx.classify_derived_component_name(provider, UNMARKED), None);

    cx.marked = vec![("GreetHello", OTHER)];
    let by_provider = cx.classify_derived_component_name(provider, UNMARKED);
    let by_name = cx.classify_derived_component_name(NAME, MISSING);
    let (impl_did, mistake, fix) = by_provider.expect("the provider's error");
    let of_name = by_name.expect("the name's error");
    assert_eq!((of_name.0, &of_name.1), (impl_did, &mistake));
    assert!(fix.is_some() && of_name.2.is_some());
    assert_eq!(cx.classify_derived_component_name(NAME, UNMARKED), None);
    assert_eq!(cx.classify_derived_component_name(provider, MISSING), None);
}

// Property: a key whose name another struct has where the header is goes by its path, in the
//   message, the attribute, and the fix, which imports nothing.
// Concern: an import of the key would clash with the struct.
// Handled: the attribute names the key by its path, which needs no import.
#[test]
fn a_key_whose_name_is_taken_goes_by_its_path() {
    let provider = At(400, "GreetHello");
    let mut cx = with_params(&[], &["Context"]);
    cx.provider_headers = vec![(provider, header("Greeter", &[Some("C")]))];
    cx.marked = vec![("GreetHello", OTHER)];
    let found = cx.classify_derived_component_name(provider, UNMARKED);
    let (_, mistake, fix) = found.expect("the provider's error");
    let path = "crate::shop::GreeterComponent";
    let attribute = format!("#[cgp_impl(new GreetHello: {path})]");
    let expected = derived("Greeter", path, &attribute);
    assert_eq!(
        mistake,
        UnresolvedWiringName::DerivedComponentName(expected)
    );
    let parts = fix.expect("the attribute can be edited").parts;
    let expected = [
        (provider, "GreetHello".to_owned()),
        (At(PROVIDER_END, ""), format!(": {path}")),
    ];
    assert_eq!(parts, expected);
}

// Property: the postcondition of `word_derived_component_name`, for a key in scope and elsewhere,
//   with and without a path to import it by. The attribute names the key as the header can, and
//   none does where only the taken name is left.
// Concern: the headline would name one component as the wrong one and as the right one.
// Handled: it gives the key by a path in each case.
#[test]
fn a_key_whose_name_is_taken_reads_apart_from_the_other_struct() {
    let provider = At(400, "GreetHello");
    let (path, of_definition) = ("crate::shop::GreeterComponent", "shop::GreeterComponent");
    for (in_scope, unreachable, component, key) in [
        (false, false, path, Some(path)),
        (true, false, path, Some("GreeterComponent")),
        (false, true, of_definition, None),
        (true, true, of_definition, Some("GreeterComponent")),
    ] {
        let mut cx = with_params(&[], &["Context"]);
        cx.provider_headers = vec![(provider, header("Greeter", &[Some("C")]))];
        cx.marked = vec![("GreetHello", OTHER)];
        if in_scope {
            cx.scope.push((GREETER.marker, false));
        }
        if unreachable {
            cx.unreachable.push(GREETER.marker);
        }
        let found = cx.classify_derived_component_name(provider, UNMARKED);
        let (_, mistake, fix) = found.expect("the provider's error");
        let attribute = key.map(|key| format!("#[cgp_impl(new GreetHello: {key})]"));
        let expected = DerivedComponentName {
            attribute,
            ..derived("Greeter", component, "")
        };
        let case = format!("in scope {in_scope}, unreachable {unreachable}");
        assert_eq!(
            mistake,
            UnresolvedWiringName::DerivedComponentName(expected),
            "{case}"
        );
        assert_eq!(fix.is_some(), key.is_some(), "{case}");
    }
}

// Property: the postcondition of `report_derived_name` on a private component, through each error
//   that a header with a resolved derived name gives.
// Concern: a struct of the program has the derived name, so the header reads as one that derives
//   the wrong name, and naming the key in the attribute would change nothing.
// Handled: the key's crate is asked before the names are compared.
#[test]
fn a_private_key_is_reported_whatever_has_the_derived_name() {
    let provider = At(400, "GreetHello");
    let path = At(690, "shop::Greeter");
    for written in ["Greeter", "Hello"] {
        let other = if written == "Greeter" {
            OTHER
        } else {
            "here::HelloComponent"
        };
        let missing = format!("missing generics for struct `{written}Component`");
        let mut cx = with_params(&[], &["Context"]);
        let of_impl = header(written, &[Some("C")]);
        cx.headers = vec![(NAME, of_impl.clone())];
        cx.provider_headers = vec![(provider, of_impl.clone())];
        cx.path_headers = vec![(path, of_impl)];
        cx.marked = vec![("GreetHello", other)];
        cx.params.push((other, vec!["'b"]));
        cx.private = vec![(GREETER.marker, "shop")];
        for found in [
            cx.classify_derived_component_name(provider, UNMARKED),
            cx.classify_derived_component_name(NAME, &missing),
            cx.classify_key_without_lifetimes(path),
        ] {
            assert_eq!(found, Some(("GreetHello", private(), None)), "`{written}`");
        }
    }
}

// Property: the postcondition of `classify_key_without_lifetimes`, with the report on the key that
//   the header's arguments give, and with the key's path where another struct has its name.
#[test]
fn a_key_without_its_lifetimes_is_read_by_what_its_macro_marked() {
    let path = At(690, "shop::Greeter");
    let with_marked = |marked: Option<&'static str>, params: &[&'static str]| {
        let mut cx = with_params(&["'a"], &["'a", "Context"]);
        cx.path_headers = vec![(path, header("Greeter", &[Some("'x"), Some("C")]))];
        cx.marked = marked.into_iter().map(|key| ("GreetHello", key)).collect();
        cx.params.push((OTHER, params.to_vec()));
        cx.params.push(("shop::WaverComponent", vec!["'a"]));
        cx
    };
    for (marked, params, key) in [
        (Some(GREETER.marker), &[][..], "GreeterComponent"),
        (Some(OTHER), &["'b"], "crate::shop::GreeterComponent"),
        (Some(OTHER), &["'b", "T"], "crate::shop::GreeterComponent"),
    ] {
        let mut cx = with_marked(marked, params);
        cx.scope = vec![(GREETER.marker, false)];
        if marked == Some(OTHER) {
            cx.scope = Vec::new();
        }
        let found = cx.classify_key_without_lifetimes(path);
        let (impl_did, mistake, fix) = found.expect("the derived name takes a lifetime");
        let attribute = format!("#[cgp_impl(new GreetHello: {key}<'x>)]");
        assert_eq!(impl_did, "GreetHello");
        let expected = derived("Greeter", &format!("{key}<'a>"), &attribute);
        assert_eq!(
            mistake,
            UnresolvedWiringName::DerivedComponentName(expected)
        );
        assert!(fix.is_some_and(|fix| fix.machine_applicable));
        assert!(cx.classify_key_without_lifetimes(NAME).is_none(), "{key}");
    }
    for (marked, params, why) in [
        (Some(OTHER), &["T"][..], "no lifetime is left out"),
        (Some(OTHER), &[], "no parameter is left out"),
        (
            Some("shop::WaverComponent"),
            &[],
            "the attribute names a key",
        ),
        (None, &[], "no macro derives a key"),
    ] {
        let found = with_marked(marked, params).classify_key_without_lifetimes(path);
        assert_eq!(found, None, "{why}");
    }
}
