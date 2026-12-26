//! Tests for the plan over the errors on a path that leaves out its lifetimes.

use cargo_cgp_claim::Claim;
use cargo_cgp_wiring_names::{
    AttributeSource, NameAction, PlanElidedLifetimes as _, ProviderHeader, UnresolvedWiringName,
};

use crate::wiring_names::names_cx::{At, GREETER, NamesCx, program};

// Property: each header is reported once, at its first error and with its impl recorded, and an
//   error that is on no header is left. The header without an attribute that a fix can edit is
//   reported too, with its help.
// Relies on: the test of `classify_key_without_lifetimes`.
#[test]
fn each_header_is_reported_at_its_first_error() {
    let header = |impl_did| ProviderHeader::<NamesCx> {
        impl_did,
        written: "Greeter".to_owned(),
        args: vec![Some("'x".to_owned()), Some("C".to_owned())],
        provider_trait: GREETER.provider_trait,
        marker: GREETER.marker,
    };
    let [first, second, other] = [At(10, "Greeter"), At(30, "Greeter"), At(50, "Tagged")];
    let cx = |before: &str| NamesCx {
        path_headers: vec![(first, header("GreetHello")), (second, header("GreetBye"))],
        marked: vec![("GreetHello", GREETER.marker), ("GreetBye", GREETER.marker)],
        params: vec![
            (GREETER.marker, vec!["'a"]),
            (GREETER.provider_trait, vec!["'a", "Context"]),
        ],
        scope: vec![(GREETER.marker, false)],
        attribute: Some(AttributeSource::AboveImpl {
            before: before.to_owned(),
        }),
        ..program(&[GREETER])
    };
    for (before, has_fix) in [
        ("#[cgp_provider]\n", true),
        ("#[cfg_attr(all(), cgp_provider)]\n", false),
    ] {
        let plan = cx(before).plan_elided_lifetimes(&[first, other, first, second]);
        assert_eq!(plan.reported_headers, ["GreetHello", "GreetBye"]);
        let [reported, left, repeat, next] = &plan.actions[..] else {
            panic!("each error has its action");
        };
        assert_eq!((left, repeat), (&None, &Some(Claim::Drop)));
        for action in [reported, next] {
            match action {
                Some(Claim::Take(NameAction::<NamesCx>::Fix(name, _))) if has_fix => {
                    assert!(matches!(
                        name,
                        UnresolvedWiringName::DerivedComponentName(_)
                    ));
                }
                Some(Claim::Take(NameAction::<NamesCx>::Reword(name))) if !has_fix => {
                    assert!(matches!(
                        name,
                        UnresolvedWiringName::DerivedComponentName(_)
                    ));
                }
                _ => panic!("the header is reported under `{before}`"),
            }
        }
    }
}
