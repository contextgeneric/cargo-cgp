//! The statement that a table's wiring lacks for a component, over tables that the compiler built.

use cargo_cgp_wiring::{CanDecideMissingRoute as _, RoutingHint};

use crate::rustc_wiring::support::with_subject;

/// `Logger` registers a path in `DefaultNamespace`, and `Encoder` registers none. `ShopNs` routes
/// neither, and `ChildNs` inherits `DefaultNamespace`. The tables differ in what they join.
const SHOP: &str = "use cgp::core::component::DefaultImpls1;\n\
                    use std::marker::PhantomData;\n\
                    #[cgp_component(Logger)]\n\
                    #[prefix(@app.log in DefaultNamespace)]\n\
                    pub trait CanLogText { fn log_text(&self); }\n\
                    #[cgp_component(Encoder)]\n\
                    pub trait CanEncode<T> { fn encode(&self, value: &T); }\n\
                    pub struct Any;\n\
                    cgp_namespace! { new ShopNs {} }\n\
                    cgp_namespace! { new ChildNs: DefaultNamespace {} }\n\
                    #[cgp_component { name: TagComponent<Tag>, provider: Tagger }]\n\
                    pub trait CanTag<Tag, T> { fn tag(&self, tag: &Tag, value: &T); }\n\
                    pub struct Keyed;\n\
                    delegate_components! { Keyed {\n\
                        @TagComponent<String>.u16: Any,\n\
                    } }\n\
                    pub struct Empty;\n\
                    pub struct Paths;\n\
                    delegate_components! { Paths {\n\
                        @app.log.LoggerComponent: Any,\n\
                        @EncoderComponent.String: Any,\n\
                    } }\n\
                    #[cgp_component(LogFilter)]\n\
                    #[prefix(@app.filter in DefaultNamespace)]\n\
                    pub trait CanFilterText { fn filter_text(&self); }\n\
                    pub struct ByKey;\n\
                    delegate_components! { ByKey {\n\
                        LogFilterComponent: Any,\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    #[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    #[cgp_impl(new GreetHello)]\n\
                    #[default_impl(GreeterComponent in DefaultNamespace)]\n\
                    impl Greeter { fn greet(&self) {} }\n\
                    pub struct Defaulted;\n\
                    delegate_components! { Defaulted {\n\
                        GreeterComponent: Any,\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    pub struct Opened;\n\
                    delegate_components! { Opened {\n\
                        open LogFilterComponent;\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    pub struct Elsewhere;\n\
                    delegate_components! { Elsewhere {\n\
                        EncoderComponent: Any,\n\
                        @app.other: Any,\n\
                    } }\n\
                    pub struct InShop;\n\
                    delegate_components! { InShop {\n\
                        namespace ShopNs;\n\
                        @app.log.LoggerComponent: Any,\n\
                        @EncoderComponent.String: Any,\n\
                    } }\n\
                    pub struct InDefault;\n\
                    delegate_components! { InDefault {\n\
                        namespace DefaultNamespace;\n\
                        @app.log.LoggerComponent: Any,\n\
                        @EncoderComponent.String: Any,\n\
                    } }\n\
                    pub struct InChild;\n\
                    delegate_components! { InChild {\n\
                        namespace ChildNs;\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    pub struct Looped;\n\
                    delegate_components! { Looped {\n\
                        for <Key, Value> in DefaultImpls1<EncoderComponent> { Key: Value }\n\
                        @app.log.LoggerComponent: Any,\n\
                        @EncoderComponent.String: Any,\n\
                    } }\n\
                    pub struct JoinFirst<T>(pub PhantomData<T>);\n\
                    delegate_components! { JoinFirst<u8> {\n\
                        namespace ShopNs;\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    delegate_components! { JoinFirst<u16> {\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    pub struct JoinLast<T>(pub PhantomData<T>);\n\
                    delegate_components! { JoinLast<u16> {\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }\n\
                    delegate_components! { JoinLast<u8> {\n\
                        for <Key, Value> in DefaultImpls1<EncoderComponent> { Key: Value }\n\
                        @app.log.LoggerComponent: Any,\n\
                    } }";

/// Check the statement that the wiring of `table` lacks for `component`.
fn check_route(table: &str, component: &str, expected: Option<RoutingHint>) {
    let alias = format!("Subject = ({table}, {component})");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        assert_eq!(
            cx.missing_route(types[0], types[1]),
            expected,
            "`{component}` on `{table}`"
        );
    });
}

// Property: entries under the path that a component registers need the join, unless the table joins
//   another namespace already, since it can join only one.
#[test]
fn entries_under_the_registered_path_lack_the_namespace() {
    check_route("Paths", "LoggerComponent", Some(RoutingHint::JoinNamespace));
    check_route("InShop", "LoggerComponent", None);
}

// Property: the entry of a registered component by its key, or its `open` statement, leaves out the
//   join, which would conflict with it. A component with a default provider in the namespace counts
//   as registered.
#[test]
fn a_registered_component_wired_by_key_leaves_out_the_join() {
    check_route("ByKey", "LoggerComponent", None);
    check_route("Defaulted", "LoggerComponent", None);
    check_route("Opened", "LoggerComponent", None);
}

// Property: a namespace that routes the component leaves nothing to add, whether it is
//   `DefaultNamespace` or inherits it.
#[test]
fn a_namespace_that_routes_the_component_needs_no_statement() {
    check_route("InDefault", "LoggerComponent", None);
    check_route("InChild", "LoggerComponent", None);
}

// Property: entries under a component's own key lack `open`, where the table joins nothing.
#[test]
fn entries_under_the_key_lack_open_beside_no_join() {
    check_route("Paths", "EncoderComponent", Some(RoutingHint::Open));
    for joined in ["InShop", "InDefault", "Looped"] {
        check_route(joined, "EncoderComponent", None);
    }
}

// Property: entries under a key with arguments lack `open` for exactly that key. The same component
//   with other arguments gets no statement.
#[test]
fn the_arguments_of_a_key_decide() {
    check_route("Keyed", "TagComponent<String>", Some(RoutingHint::Open));
    check_route("Keyed", "TagComponent<u8>", None);
}

// Property: a blanket entry that is no join leaves out the statement on a namespace too.
#[test]
fn a_loop_over_other_defaults_needs_no_statement() {
    check_route("Looped", "LoggerComponent", None);
}

// Property: a table without entries for the component gets no statement.
#[test]
fn a_table_without_entries_for_the_component_needs_no_statement() {
    for component in ["LoggerComponent", "EncoderComponent"] {
        check_route("Empty", component, None);
        check_route("Elsewhere", component, None);
    }
}

// Property: only the entries of the instance decide. A join or a loop on another instance of the
//   struct changes nothing, whichever of the two the program writes first. The instance without
//   either shows it, since a join on it would leave out its statement.
#[test]
fn the_blanket_entry_of_the_instance_decides() {
    for joined in ["JoinFirst<u8>", "JoinLast<u8>"] {
        check_route(joined, "LoggerComponent", None);
    }
    for beside_joined in ["JoinFirst<u16>", "JoinLast<u16>"] {
        let expected = Some(RoutingHint::JoinNamespace);
        check_route(beside_joined, "LoggerComponent", expected);
    }
}
