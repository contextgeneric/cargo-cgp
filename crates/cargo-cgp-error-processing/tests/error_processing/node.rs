//! The label of each kind of hop, and the hops below a dispatch step to a fieldless variant.

use cargo_cgp_error_processing::{DepNode, Subject};
use cargo_cgp_partial::{PartialKind, PartialValue};

/// The builder of `target` with `host` set.
fn builder(target: &str) -> PartialValue {
    PartialValue {
        kind: PartialKind::Builder,
        target: target.to_owned(),
        marked: vec!["host".to_owned()],
        optional: Vec::new(),
    }
}

// Property: each kind of hop prints the template that the error-code catalog gives its code. A type
//   is a "context" in a consumer hop only when it carries wiring, and always in a provider hop. A
//   partial value is named in words, never by its generated type.
#[test]
fn each_kind_of_hop_prints_the_template_of_its_code() {
    let consumer = |context: &str, is_context| DepNode::Consumer {
        trait_ref: "CanGreet<u32>".to_owned(),
        subject: Subject::Type(context.to_owned()),
        is_context,
    };
    let labels = [
        (
            consumer("App", true),
            "[CGP-E101] consumer trait impl `CanGreet<u32>` for context `App`",
        ),
        (
            consumer("Person", false),
            "[CGP-E101] consumer trait impl `CanGreet<u32>` for `Person`",
        ),
        (
            DepNode::Consumer {
                trait_ref: "CanGreet<u32>".to_owned(),
                subject: Subject::Partial(builder("Page")),
                is_context: false,
            },
            "[CGP-E101] consumer trait impl `CanGreet<u32>` for the builder of `Page` with `host` set",
        ),
        (
            DepNode::Provider {
                trait_ref: "Greeter<u32>".to_owned(),
                subject: Subject::Type("App".to_owned()),
                provider: "GreetHello".to_owned(),
            },
            "[CGP-E102] provider trait impl `Greeter<u32>` with context `App` for provider `GreetHello`",
        ),
        (
            DepNode::Provider {
                trait_ref: "Greeter<u32>".to_owned(),
                subject: Subject::Partial(builder("Page")),
                provider: "GreetHello".to_owned(),
            },
            "[CGP-E102] provider trait impl `Greeter<u32>` for provider `GreetHello` on the builder of `Page` with `host` set",
        ),
        (
            DepNode::ProviderRequired {
                trait_ref: "Greeter<u32>".to_owned(),
                context: "App".to_owned(),
                provider: "GreetHello".to_owned(),
            },
            "[CGP-E102] provider trait `Greeter<u32>` required of provider `GreetHello` with context `App`",
        ),
        (
            DepNode::Redirect {
                path: "@GreeterComponent".to_owned(),
                table: "App".to_owned(),
                key: "<u32>".to_owned(),
            },
            "[CGP-E103] redirect lookup to `@GreeterComponent` in `App`",
        ),
        (
            DepNode::Trait {
                trait_ref: "HasName".to_owned(),
                subject: Subject::Type("App".to_owned()),
            },
            "[CGP-E104] trait impl `HasName` for `App`",
        ),
        (
            DepNode::Trait {
                trait_ref: "HasName".to_owned(),
                subject: Subject::Partial(builder("Page")),
            },
            "[CGP-E104] trait impl `HasName` for the builder of `Page` with `host` set",
        ),
        (
            DepNode::Dispatch {
                method: "greet".to_owned(),
                variant: "Hello".to_owned(),
            },
            "[CGP-E105] the dispatch of `greet` to the variant `Hello`",
        ),
    ];
    for (node, label) in labels {
        assert_eq!(node.render(), label);
    }
}

// Property: below a dispatch step to a fieldless variant, a hop writes each empty list as `Nil` in
//   its trait, in a subject that is a type, and in a redirect's key (the doc of
//   `DepNode::write_empty_lists_as_nil`). A provider, a partial value, and a dispatch hop are left
//   as they are (assumed from the code).
#[test]
fn a_hop_below_a_fieldless_variant_writes_nil_in_its_trait_its_type_and_its_key() {
    let list = || "Encode<Product![]>".to_owned();
    let nil = || "Encode<Nil>".to_owned();
    let provider = || "EncodeWith<Product![]>".to_owned();
    let dispatch = || DepNode::Dispatch {
        method: "encode".to_owned(),
        variant: "Empty".to_owned(),
    };
    let redirect = |key: String| DepNode::Redirect {
        path: "@EncoderComponent".to_owned(),
        table: "App".to_owned(),
        key,
    };
    let nodes = [
        (dispatch(), dispatch()),
        (redirect(list()), redirect(nil())),
        (
            DepNode::Consumer {
                trait_ref: list(),
                subject: Subject::Type(list()),
                is_context: true,
            },
            DepNode::Consumer {
                trait_ref: nil(),
                subject: Subject::Type(nil()),
                is_context: true,
            },
        ),
        (
            DepNode::Provider {
                trait_ref: list(),
                subject: Subject::Type(list()),
                provider: provider(),
            },
            DepNode::Provider {
                trait_ref: nil(),
                subject: Subject::Type(nil()),
                provider: provider(),
            },
        ),
        (
            DepNode::ProviderRequired {
                trait_ref: list(),
                context: list(),
                provider: provider(),
            },
            DepNode::ProviderRequired {
                trait_ref: nil(),
                context: nil(),
                provider: provider(),
            },
        ),
        (
            DepNode::Trait {
                trait_ref: list(),
                subject: Subject::Type(list()),
            },
            DepNode::Trait {
                trait_ref: nil(),
                subject: Subject::Type(nil()),
            },
        ),
        (
            DepNode::Consumer {
                trait_ref: list(),
                subject: Subject::Partial(builder("Page<Product![]>")),
                is_context: false,
            },
            DepNode::Consumer {
                trait_ref: nil(),
                subject: Subject::Partial(builder("Page<Product![]>")),
                is_context: false,
            },
        ),
        (
            DepNode::Provider {
                trait_ref: list(),
                subject: Subject::Partial(builder("Page<Product![]>")),
                provider: provider(),
            },
            DepNode::Provider {
                trait_ref: nil(),
                subject: Subject::Partial(builder("Page<Product![]>")),
                provider: provider(),
            },
        ),
        (
            DepNode::Trait {
                trait_ref: list(),
                subject: Subject::Partial(builder("Page<Product![]>")),
            },
            DepNode::Trait {
                trait_ref: nil(),
                subject: Subject::Partial(builder("Page<Product![]>")),
            },
        ),
    ];
    for (mut node, below) in nodes {
        node.write_empty_lists_as_nil();
        assert_eq!(node, below);
    }
}
