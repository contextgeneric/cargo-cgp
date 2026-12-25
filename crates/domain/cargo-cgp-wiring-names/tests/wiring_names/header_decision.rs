//! Tests for the component that a provider header derives.

use cargo_cgp_wiring_names::{
    AttributeSource, ClassifyDerivedComponentWithoutArgs as _, ComponentNotImported,
    ComponentNotInModule, DerivedComponentFix as _, DerivedComponentName, HeaderArgs as _,
    HeaderComponentMistake as _, ProviderHeader, UnresolvedWiringName,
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

/// The mistake of a header that writes the trait's name as `written`, for a component whose key is
/// declared as `component`, with `attribute` as the header's attribute naming it.
fn derived(written: &str, component: &str, attribute: &str) -> DerivedComponentName {
    DerivedComponentName {
        derived: format!("{written}Component"),
        written: written.to_owned(),
        provider_trait: "Greeter".to_owned(),
        component: component.to_owned(),
        attribute: attribute.to_owned(),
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

// Property: a name that the header does not derive, and a component that nothing can import, leave
//   the error to the compiler.
#[test]
fn a_header_without_a_known_mistake_is_left() {
    let cx = with_params(&[], &["Context"]);
    let header = header("Greeter", &[Some("__Context__")]);
    let other = cx.header_component_mistake(&header, "OtherComponent", None);
    assert_eq!(other, None, "another name");
    let private = NamesCx {
        private: vec![GREETER.marker],
        ..cx
    };
    let mistake = private.header_component_mistake(&header, "GreeterComponent", None);
    assert_eq!(mistake, None, "no import path");
}

// Property: a key goes by its name where it is in scope and by its path elsewhere, or by its name
//   when it has no path, and an import by name is told from one by a glob.
#[test]
fn a_key_is_written_as_the_header_can_name_it() {
    for (scope, private, key, imports_component) in [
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
            private: private.clone(),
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
            "scope {scope:?}, private {private:?}",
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
        let fix = cx.derived_component_fix(&header, NAME).expect("a fix");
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
        let fix = cx.derived_component_fix(&header("Greeter", &args), NAME);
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
    let plain = above("#[cgp_provider]\n").derived_component_fix(&header, NAME);
    let place = At(IMPL_START - 2, "");
    let parts = plain.expect("the attribute takes the key").parts;
    assert_eq!(parts[2], (place, "(GreeterComponent)".to_owned()));
    let conditional = above("#[cfg_attr(all(), cgp_provider)]\n");
    assert_eq!(conditional.derived_component_fix(&header, NAME), None);
    let private = NamesCx {
        private: vec![GREETER.marker],
        ..above("#[cgp_provider]\n")
    };
    assert_eq!(private.derived_component_fix(&header, NAME), None);
}

// Property: an `E0107` is taken only with each of its signs: a header at the caret, whose derived
//   name is its component's, a key with parameters, and that key in the message.
#[test]
fn a_key_without_its_parameters_is_read_only_with_each_sign() {
    let missing = "missing generics for struct `GreeterComponent`";
    let of_trait = "missing generics for trait `Greeter`";
    for signs in 0..16_u32 {
        let sign = |bit: u32| signs & (1 << bit) != 0;
        let params: &[&str] = if sign(0) { &["T"] } else { &[] };
        let written = if sign(1) { "Greeter" } else { "Hello" };
        let message = if sign(2) { missing } else { of_trait };
        let mut cx = with_params(params, &["Context", "T"]);
        if sign(3) {
            let args = [Some("__Context__"), Some("u32")];
            cx.headers = vec![(NAME, header(written, &args))];
        }
        let found = cx.classify_derived_component_without_args(NAME, message);
        assert_eq!(found.is_some(), signs == 15, "signs {signs:04b}");
        if let Some((mistake, fix)) = found {
            let attribute = "#[cgp_impl(new GreetHello: crate::shop::GreeterComponent<u32>)]";
            let expected = derived("Greeter", "GreeterComponent<T>", attribute);
            assert_eq!(mistake, expected);
            assert!(fix.is_some(), "the attribute can be edited");
        }
    }
}
