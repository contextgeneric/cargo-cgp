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

// Property: an attribute with an argument is not edited, and a source without a provider attribute
//   gives `#[cgp_provider]` as the text alone.
#[test]
fn an_attribute_that_cannot_take_the_component_is_not_edited() {
    let text = "#[cgp_provider(GreeterComponent)]";
    check_above_impl("#[cgp_provider(OtherComponent)]\n", text, None);
    check_above_impl("#[cfg_attr(all(), cgp_provider)]\n", text, None);
    check_above_impl("", text, None);
}

// Property: the last provider attribute before the impl counts, whichever impl it is of. The edit
//   of an earlier impl is wrong, and the output that shows it is pinned as it is.
#[test]
fn the_nearest_provider_attribute_counts() {
    let text = "#[cgp_provider(GreeterComponent)]";
    check_above_impl(
        "#[cgp_new_provider]\nimpl A {}\n#[cgp_provider]\n",
        text,
        Some("#[cgp_new_provider]\nimpl A {}\n#[cgp_provider(GreeterComponent)]\n"),
    );
    check_above_impl(
        "#[cgp_provider]\nimpl A {}\n#[cfg_attr(all(), cgp_provider)]\n",
        text,
        Some("#[cgp_provider(GreeterComponent)]\nimpl A {}\n#[cfg_attr(all(), cgp_provider)]\n"),
    );
    check_above_impl(
        "// Like `#[cgp_provider]`.\n#[cfg_attr(all(), cgp_provider)]\n",
        text,
        Some("// Like `#[cgp_provider(GreeterComponent)]`.\n#[cfg_attr(all(), cgp_provider)]\n"),
    );
}
