//! `CanRecognizeNamespace` on the compiler's context, over the namespaces of a program.

use cargo_cgp_facts::CanRecognizeNamespace as _;

use crate::rustc_namespaces::support::{trait_named, with_subject};

/// Namespaces with an entry for a component, with one for a path, with a parent alone, with
/// neither, with a parent of CGP's, with an entry for another type alone, and with an empty parent,
/// and two ordinary traits: one of the same form, and one with a method too.
const SHOP: &str = "#[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    pub struct Any;\n\
                    cgp_namespace! { new KeyedNs { GreeterComponent: Any } }\n\
                    cgp_namespace! { new PathNs { @shop.GreeterComponent: Any } }\n\
                    cgp_namespace! { new ChildNs: KeyedNs {} }\n\
                    cgp_namespace! { new EmptyNs {} }\n\
                    cgp_namespace! { new PresetNs: DefaultNamespace {} }\n\
                    cgp_namespace! { new TypeNs { String: Any } }\n\
                    cgp_namespace! { new OrphanNs: EmptyNs {} }\n\
                    pub trait Agent { type Delegate; }\n\
                    impl Agent for u8 { type Delegate = Any; }\n\
                    pub trait Office { type Delegate; fn open(&self); }";

/// Check which of `traits` the compiler's context takes for a namespace.
fn check_namespaces(traits: &[&str], expected: bool) {
    with_subject(SHOP, "Subject = u8", |cx, _, _| {
        for name in traits {
            let trait_did = trait_named(cx.tcx, name);
            assert_eq!(cx.is_namespace(trait_did), expected, "`{name}`");
        }
    });
}

// Property: a namespace of CGP's counts, and one of the program's with an entry for a component or
//   a path, or with a parent that counts.
#[test]
fn a_namespace_is_known_by_its_entries_or_its_parent() {
    let namespaces = [
        "DefaultNamespace",
        "DefaultImpls1",
        "KeyedNs",
        "PathNs",
        "ChildNs",
        "PresetNs",
    ];
    check_namespaces(&namespaces, true);
}

// Property: a trait without that evidence does not count, also where `cgp_namespace!` wrote it: an
//   empty namespace, one whose only entry is for an ordinary type, and one with an empty parent.
#[test]
fn a_trait_without_evidence_is_no_namespace() {
    check_namespaces(
        &[
            "Agent", "Office", "EmptyNs", "TypeNs", "OrphanNs", "CanGreet",
        ],
        false,
    );
}
