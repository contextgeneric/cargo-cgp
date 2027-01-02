//! A component that a hand-written impl wires, over a program given as lists.

use cargo_cgp_providers::{CanDecideHandWiring as _, WiringWithoutProviderFor};

use crate::providers::fact_cx::TestRequirement::{self, Ordinary, ProviderFor};
use crate::providers::fact_cx::TestTy::{self, Named, Param};
use crate::providers::fact_cx::{APP, MACRO, TestFactCx, entry};

const GREETER: TestTy = Named("GreeterComponent");
const WAVER: TestTy = Named("WaverComponent");
const HELLO: TestTy = Named("Hello");

/// The cause that `App` wires `component` without `IsProviderFor`, with the provider that the entry
/// names.
fn cause(component: &str, delegate: Option<&str>) -> Option<WiringWithoutProviderFor> {
    Some(WiringWithoutProviderFor {
        component: component.to_owned(),
        owner: "App".to_owned(),
        delegate: delegate.map(str::to_owned),
    })
}

// Property: the component is that of the first `IsProviderFor` requirement on the context, past
//   those on another type and those of another trait.
#[test]
fn the_first_requirement_on_the_context_decides() {
    let cx = TestFactCx {
        entries: vec![entry(GREETER, "Hello"), entry(WAVER, "Wave")],
        ..TestFactCx::default()
    };
    let decide = |failing: &[TestRequirement]| cx.wiring_without_provider_for(failing, APP);
    let elsewhere = ProviderFor(HELLO, WAVER);
    let on_greeter = ProviderFor(APP, GREETER);
    let on_waver = ProviderFor(APP, WAVER);
    let greeter = cause("GreeterComponent", Some("Hello"));
    assert_eq!(decide(&[on_greeter, on_waver]), greeter);
    assert_eq!(decide(&[elsewhere, Ordinary, on_greeter]), greeter);
    assert_eq!(
        decide(&[on_waver, on_greeter]),
        cause("WaverComponent", Some("Wave"))
    );
    assert_eq!(decide(&[elsewhere, Ordinary]), None);
    assert_eq!(decide(&[]), None);
}

// Property: an `IsProviderFor` impl of the context for the component, or for every key, leaves no
//   cause. One for another component or of another type changes nothing.
#[test]
fn an_impl_for_the_component_leaves_no_cause() {
    let decide = |provider_for: (TestTy, TestTy)| {
        let cx = TestFactCx {
            entries: vec![entry(GREETER, "Hello")],
            provider_for: vec![provider_for],
            ..TestFactCx::default()
        };
        cx.wiring_without_provider_for(&[ProviderFor(APP, GREETER)], APP)
    };
    assert_eq!(decide((APP, GREETER)), None);
    assert_eq!(decide((APP, Param)), None);
    let greeter = cause("GreeterComponent", Some("Hello"));
    assert_eq!(decide((APP, WAVER)), greeter);
    assert_eq!(decide((HELLO, GREETER)), greeter);
}

// Property: the provider is that of the first entry that covers the component. It is left out where
//   a macro wrote that entry, also when a later one is written by hand, and where none covers it.
#[test]
fn the_first_covering_entry_names_the_provider() {
    let decide = |entries: &[(TestTy, &'static str)]| {
        let cx = TestFactCx {
            entries: entries
                .iter()
                .map(|&(key, name)| entry(key, name))
                .collect(),
            ..TestFactCx::default()
        };
        cx.wiring_without_provider_for(&[ProviderFor(APP, GREETER)], APP)
    };
    let named = |delegate| cause("GreeterComponent", delegate);
    assert_eq!(
        decide(&[(WAVER, "Wave"), (GREETER, "Hello"), (Param, "All")]),
        named(Some("Hello"))
    );
    assert_eq!(
        decide(&[(Param, "All"), (GREETER, "Hello")]),
        named(Some("All"))
    );
    assert_eq!(decide(&[(GREETER, MACRO), (Param, "All")]), named(None));
    assert_eq!(decide(&[(WAVER, "Wave")]), named(None));
}
