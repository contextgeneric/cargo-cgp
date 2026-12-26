//! Tests for naming a component in an attribute, over the source text alone.

use cargo_cgp_wiring_names::{AttributePlace, AttributeSource, attribute_naming};

/// The source of an impl of `Greeter` under what `before` holds.
fn above_impl(before: &str) -> AttributeSource {
    AttributeSource::AboveImpl {
        before: before.to_owned(),
    }
}

/// Check that naming `GreeterComponent` in the source `before` gives the attribute `text`, and, by
/// its edit, the source `edited`.
fn check_above_impl(before: &str, text: &str, edited: Option<&str>) {
    let naming = attribute_naming(&above_impl(before), "GreeterComponent").expect("a naming");
    assert_eq!(naming.text, text, "{before}");
    let result = naming.insertion.map(|(place, insert)| {
        let AttributePlace::BeforeImpl(back) = place else {
            panic!("an attribute above the impl is edited before it: {before}");
        };
        let at = before.len() - usize::try_from(back).expect("a small distance");
        format!("{}{insert}{}", &before[..at], &before[at..])
    });
    assert_eq!(result.as_deref(), edited, "{before}");
}

// Property: an attribute that holds its provider keeps its text up to there, and the component
//   follows the provider.
#[test]
fn a_component_follows_the_provider_of_its_attribute() {
    for (before, text) in [
        (
            "#[cgp_impl(new ",
            "#[cgp_impl(new GreetHello: GreeterComponent)]",
        ),
        ("#[cgp_impl(", "#[cgp_impl(GreetHello: GreeterComponent)]"),
        (
            "#[cgp_impl(First)]\nimpl Greeter {}\n\n#[cgp_impl(",
            "#[cgp_impl(GreetHello: GreeterComponent)]",
        ),
    ] {
        let source = AttributeSource::HoldsProvider {
            before: before.to_owned(),
            provider: "GreetHello".to_owned(),
        };
        let naming = attribute_naming(&source, "GreeterComponent").expect("an attribute opens");
        assert_eq!(naming.text, text);
        let insertion = (
            AttributePlace::AfterProvider,
            ": GreeterComponent".to_owned(),
        );
        assert_eq!(naming.insertion, Some(insertion));
    }
}

// Property: a provider before the trait's name that no attribute opens for gives nothing.
#[test]
fn a_provider_without_an_attribute_has_no_naming() {
    let source = AttributeSource::HoldsProvider {
        before: "impl ".to_owned(),
        provider: "GreetHello".to_owned(),
    };
    assert_eq!(attribute_naming(&source, "GreeterComponent"), None);
}

// Property: a provider attribute above the impl takes the component as its argument, in the
//   spelling of the program, also behind another attribute.
#[test]
fn a_provider_attribute_takes_the_component_as_its_argument() {
    for (before, text, edited) in [
        (
            "#[cgp_provider]\n",
            "#[cgp_provider(GreeterComponent)]",
            "#[cgp_provider(GreeterComponent)]\n",
        ),
        (
            "#[cgp_new_provider]\n#[allow(unused)]\n",
            "#[cgp_new_provider(GreeterComponent)]",
            "#[cgp_new_provider(GreeterComponent)]\n#[allow(unused)]\n",
        ),
        (
            "#[cgp::prelude::cgp_provider]\n",
            "#[cgp::prelude::cgp_provider(GreeterComponent)]",
            "#[cgp::prelude::cgp_provider(GreeterComponent)]\n",
        ),
        (
            "#[cgp_provider( )]\n",
            "#[cgp_provider(GreeterComponent)]",
            "#[cgp_provider(GreeterComponent )]\n",
        ),
    ] {
        check_above_impl(before, text, Some(edited));
    }
}

// Property: a `#[cgp_impl]` above the impl takes the component after its provider, in the spelling
//   of the program, also under another attribute whose name ends in `impl`. One of an earlier impl
//   is left.
// Concern: a macro of the program can pass the provider to the attribute, which then stands above
//   the impl in the macro and does not hold the text of the provider.
// Handled: the attribute is searched for in the text above the impl, as a `#[cgp_provider]` is.
#[test]
fn an_impl_attribute_above_takes_the_component_after_its_provider() {
    for (attribute, named) in [
        (
            "cgp_impl(new $provider)",
            "cgp_impl(new $provider: GreeterComponent)",
        ),
        (
            "cgp_impl($provider)",
            "cgp_impl($provider: GreeterComponent)",
        ),
        (
            "cgp::prelude::cgp_impl(new Fixed<($value, [u8; 2])>)",
            "cgp::prelude::cgp_impl(new Fixed<($value, [u8; 2])>: GreeterComponent)",
        ),
    ] {
        for own in ["\n", "\n#[default_impl(String in Table)]\n/// Greets.\n"] {
            check_above_impl(
                &format!("#[cgp_provider]\nimpl A {{}}\n#[{attribute}]{own}"),
                &format!("#[{named}]"),
                Some(&format!("#[cgp_provider]\nimpl A {{}}\n#[{named}]{own}")),
            );
        }
    }
    let earlier = "#[cgp_impl(new First)]\nimpl A {}\n";
    check_above_impl(earlier, "#[cgp_provider(GreeterComponent)]", None);
}

// Property: an attribute with an argument is not edited, and a source without a provider attribute
//   gives `#[cgp_provider]` as the text alone.
#[test]
fn an_attribute_that_cannot_take_the_component_is_not_edited() {
    let text = "#[cgp_provider(GreeterComponent)]";
    check_above_impl("#[cgp_provider(OtherComponent)]\n", text, None);
    check_above_impl("#[cfg_attr(all(), cgp_provider)]\n", text, None);
    check_above_impl("", text, None);
}

// Property: only a provider attribute of the impl itself is edited, with other attributes and
//   comments between the two at most.
#[test]
fn only_an_attribute_of_the_impl_itself_is_edited() {
    let text = "#[cgp_provider(GreeterComponent)]";
    let conditional = "#[cfg_attr(all(), cgp_provider)]\n";
    for own in [
        "\n",
        "\n#[doc = \"[a] list\"]\n#[allow(unused)]\n",
        "\n/// Greets.\n// #[cgp_new_provider]\n",
        " /* greets */\n/* #[cgp_new_provider] */\n",
    ] {
        check_above_impl(
            &format!("#[cgp_new_provider]\nimpl A {{}}\n#[cgp_provider]{own}"),
            text,
            Some(&format!(
                "#[cgp_new_provider]\nimpl A {{}}\n#[cgp_provider(GreeterComponent)]{own}"
            )),
        );
    }
    for other in [
        "#[cgp_provider]\nimpl A {}\n",
        "#[cgp_provider]\npub struct A;\n",
        "// Like `#[cgp_provider]`.\n",
        "// #[cgp_provider]\n",
        "/// #[cgp_provider]\n",
        "/* #[cgp_provider] */\n",
        "/*\n#[cgp_provider]\n*/\n",
    ] {
        check_above_impl(other, text, None);
        check_above_impl(&format!("{other}{conditional}"), text, None);
    }
}

// Concern: a bracket in a string could close an attribute early, or carry the search over an
//   earlier item to a bracket in another string.
// Handled: the brackets inside a string do not count, also behind an escaped quote.
#[test]
fn a_bracket_in_a_string_closes_no_attribute() {
    let text = "#[cgp_provider(GreeterComponent)]";
    for string in ["a [ b", "a ] b", r#"a \" ] b"#, r"a [ \\"] {
        let doc = format!("#[doc = \"{string}\"]\n");
        check_above_impl(
            &format!("#[cgp_provider]\n{doc}"),
            text,
            Some(&format!("#[cgp_provider(GreeterComponent)]\n{doc}")),
        );
        check_above_impl(
            &format!("#[cgp_provider]\n{doc}impl A {{}}\n#[doc = \"]\"]\n"),
            text,
            None,
        );
    }
}
