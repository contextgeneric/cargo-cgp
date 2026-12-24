//! The adapters that make a wired type a provider, over a program given as lists.

use cargo_cgp_providers::{Adapter, CanFindWrappingAdapters as _};

use crate::providers::fact_cx::TestTy::{self, Applied, Named, Param};
use crate::providers::fact_cx::{APP, PRELUDE_ADAPTER, TestBound, TestComponent, TestFactCx};

/// The obligation that `ty` provides `Greeter` for `App`.
fn greeter(ty: TestTy) -> TestBound {
    TestBound {
        ty,
        trait_name: "Greeter",
        args: &[APP],
    }
}

/// A program with the component of `Greeter`, the adapters `adapters` to it, and an impl of it for
/// `App` for each of `serving` over `Ada`.
fn program(adapters: &[&'static str], serving: &[&'static str]) -> TestFactCx {
    let component = TestComponent {
        provider_trait: "Greeter",
        consumer_trait: None,
        params: &["Context"],
    };
    TestFactCx {
        components: vec![component],
        adapters: adapters.iter().map(|&name| ("Greeter", name)).collect(),
        impls: serving
            .iter()
            .map(|&name| (name, greeter(Applied(name, "Ada"))))
            .collect(),
        ..TestFactCx::default()
    }
}

/// The names of the adapters that `cx` finds for `Ada`.
fn named(cx: &TestFactCx) -> Vec<String> {
    let found = cx.wrapping_adapters(greeter(Named("Ada")));
    found.into_iter().map(|adapter| adapter.ty).collect()
}

// Property: an adapter is named exactly when it serves the place over the wired type, with the path
//   that imports it, which one of the prelude does not need.
#[test]
fn a_serving_adapter_is_named_with_its_import() {
    let cx = program(
        &["Strict", "Wrap", PRELUDE_ADAPTER],
        &["Wrap", PRELUDE_ADAPTER],
    );
    let expected = [
        Adapter {
            ty: "Wrap<Ada>".to_owned(),
            import: Some("crate::Wrap".to_owned()),
        },
        Adapter {
            ty: format!("{PRELUDE_ADAPTER}<Ada>"),
            import: None,
        },
    ];
    assert_eq!(cx.wrapping_adapters(greeter(Named("Ada"))), expected);
}

// Property: an adapter serves the place alone, so one for another context is not named.
#[test]
fn an_adapter_for_another_context_is_not_named() {
    let cx = program(&["Wrap"], &["Wrap"]);
    let elsewhere = TestBound {
        args: &[Named("Other")],
        ..greeter(Named("Ada"))
    };
    assert_eq!(cx.wrapping_adapters(elsewhere), []);
}

// Property: at most three adapters are named, the first that serve. One that does not serve, and a
//   second impl of one that is named, take no place among them.
#[test]
fn the_first_three_distinct_adapters_are_named() {
    let serving = ["A", "B", "C", "D"];
    let first = ["A<Ada>", "B<Ada>", "C<Ada>"];
    assert_eq!(named(&program(&serving, &serving)), first);
    let others_between = ["Strict", "A", "A", "Strict", "B", "A", "C", "D"];
    assert_eq!(named(&program(&others_between, &serving)), first);
}

// Concern: an adapter over its own struct, such as `Wrap<Wrap<Ada>>`, can serve the place too.
// Handled: the struct of the wired type is passed over, whatever its arguments are.
#[test]
fn a_type_is_not_wrapped_in_its_own_struct() {
    let mut cx = program(&["Wrap", "Nest"], &[]);
    cx.impls = vec![("all", greeter(Param))];
    let found = cx.wrapping_adapters(greeter(Named("Wrap")));
    let names: Vec<_> = found.iter().map(|adapter| adapter.ty.as_str()).collect();
    assert_eq!(names, ["Nest<Wrap>"]);
}

// Property: no adapter is named for an ordinary trait, or where a type is not known.
#[test]
fn an_ordinary_trait_or_an_unknown_type_has_no_adapter() {
    let mut cx = program(&["Wrap"], &["Wrap"]);
    cx.impls.push((
        "all",
        TestBound {
            args: &[Param],
            ..greeter(Param)
        },
    ));
    assert_eq!(named(&cx), ["Wrap<Ada>"]);
    let unknown = TestBound {
        args: &[Param],
        ..greeter(Named("Ada"))
    };
    assert_eq!(cx.wrapping_adapters(unknown), []);
    cx.components.clear();
    assert_eq!(named(&cx), [""; 0]);
}
