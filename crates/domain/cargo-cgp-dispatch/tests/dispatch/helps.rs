//! The `help`s of the causes in the payload of a dispatched variant.

use cargo_cgp_dispatch::{PayloadFix, PayloadWithoutTrait};

use super::support::{Leaf, app_cause, dependency_tree_leaf, fix_help_messages};

/// The payload `payload` of the variant `variant` without `HasArea`, under `#[cgp_auto_dispatch]`.
fn payload_without_trait(payload: &str, variant: &str, owner: Option<&str>, local: bool) -> Leaf {
    Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
        payload: payload.to_owned(),
        variant: variant.to_owned(),
        trait_name: "HasArea".to_owned(),
        owner: owner.map(str::to_owned),
        fix: PayloadFix { local },
    })
}

// Property: for all local payloads that lack one dispatched trait, the causes share one `help` that
//   implements the trait for each payload once, and it names the enum when the leaves know it (the
//   error-code catalog's `CGP-E130`).
#[test]
fn local_payloads_without_the_trait_share_one_implement_help() {
    let square = payload_without_trait("Square", "Square", Some("Shape"), true);
    assert_eq!(
        dependency_tree_leaf(&square),
        "[CGP-E130] the payload `Square` of the variant `Square` does not implement `HasArea`"
    );
    let causes = [
        app_cause(square.clone()),
        app_cause(payload_without_trait(
            "Triangle",
            "Triangle",
            Some("Shape"),
            true,
        )),
        app_cause(square),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "implement `HasArea` for `Square` and `Triangle`: `#[cgp_auto_dispatch]` implements \
             it for `Shape` by calling each variant's payload"
                .to_owned()
        ]
    );
    let unnamed = payload_without_trait("Box<Expr>", "Neg", None, true);
    assert_eq!(
        fix_help_messages(&[app_cause(unnamed)]),
        vec![
            "implement `HasArea` for `Box<Expr>`: `#[cgp_auto_dispatch]` implements it for the \
             enum by calling each variant's payload"
                .to_owned()
        ]
    );
}

// Property: local payloads of two enums that lack one dispatched trait get one `help` for each
//   enum, which the help names (the error-code catalog's `CGP-E130`).
#[test]
fn local_payloads_of_two_enums_get_a_help_each() {
    let causes = [
        app_cause(payload_without_trait(
            "Square",
            "Square",
            Some("Shape"),
            true,
        )),
        app_cause(payload_without_trait("Red", "Red", Some("Color"), true)),
        app_cause(payload_without_trait(
            "Triangle",
            "Triangle",
            Some("Shape"),
            true,
        )),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "implement `HasArea` for `Square` and `Triangle`: `#[cgp_auto_dispatch]` implements \
             it for `Shape` by calling each variant's payload"
                .to_owned(),
            "implement `HasArea` for `Red`: `#[cgp_auto_dispatch]` implements it for `Color` by \
             calling each variant's payload"
                .to_owned(),
        ]
    );
}

// Property: the payload struct for a foreign type is one that the program can write. It has the
//   name of the variant, and a longer one where the payload names a type like the variant. For a
//   payload that is printed without its lifetime, the `help` writes no struct (the error-code
//   catalog's `CGP-E130`).
#[test]
fn a_foreign_payload_gets_a_struct_that_can_hold_it() {
    let help = |payload: &str, variant: &str| {
        let leaf = payload_without_trait(payload, variant, Some("Shape"), false);
        fix_help_messages(&[app_cause(leaf)]).join("\n")
    };
    for (payload, variant, name) in [
        ("String", "Named", "Named"),
        ("String", "String", "StringPayload"),
        ("Vec<Line>", "Line", "LinePayload"),
        ("Vec<Lines>", "Line", "Line"),
        ("Vec<line_Line>", "Line", "Line"),
        ("std::rc::Rc<u8>", "Rc", "RcPayload"),
        ("Box<dyn for<'a> Fn(&'a str)>", "Run", "Run"),
    ] {
        assert_eq!(
            help(payload, variant),
            format!(
                "hold `{payload}` in a payload struct, as `{variant}({name})` with \
                 `pub struct {name}(pub {payload});`, and implement `HasArea` for `{name}`; an \
                 impl for `{payload}` conflicts with the macro's blanket impl"
            )
        );
    }
    for payload in ["&str", "&mut String", "Cow<'_, str>", "Vec<&u8>"] {
        assert_eq!(
            help(payload, "Label"),
            format!(
                "hold `{payload}` in a payload struct that the variant `Label` takes in its \
                 place, and implement `HasArea` for that struct; an impl for `{payload}` \
                 conflicts with the macro's blanket impl"
            )
        );
    }
}
