//! `CanRecognizeNamespace` on the compiler's context, over the namespaces of a program.

use cargo_cgp_facts::CanRecognizeNamespace as _;

use crate::rustc_namespaces::support::{trait_named, with_subject};

/// Namespaces that `cgp_namespace!` writes: with an entry for a component, with one for another
/// type alone, with none, with an empty parent, and one that a macro of the program writes. Then
/// those that the program writes by hand: with an entry for a component, with one for a path, with
/// a parent that has one, and with an entry for another type alone. The rest are ordinary traits,
/// one of them from a macro of the program with the name of CGP's.
const SHOP: &str = "#[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    pub struct Any;\n\
                    cgp_namespace! { new KeyedNs { GreeterComponent: Any } }\n\
                    cgp_namespace! { new TypeNs { String: Any } }\n\
                    cgp_namespace! { new EmptyNs {} }\n\
                    cgp_namespace! { new ChildNs: EmptyNs {} }\n\
                    macro_rules! make { ($name:ident) => { cgp_namespace! { new $name {} } } }\n\
                    make!(MadeNs);\n\
                    pub trait HandKeyed<T> { type Delegate; }\n\
                    impl<T> HandKeyed<T> for GreeterComponent { type Delegate = Any; }\n\
                    pub trait HandPath<T> { type Delegate; }\n\
                    impl<T> HandPath<T> for Path!(@shop.GreeterComponent) { type Delegate = Any; }\n\
                    pub trait HandChild<T> { type Delegate; }\n\
                    impl<K: HandKeyed<T>, T> HandChild<T> for K { type Delegate = K::Delegate; }\n\
                    pub trait HandType<T> { type Delegate; }\n\
                    impl<T> HandType<T> for u8 { type Delegate = Any; }\n\
                    pub mod own {\n\
                        macro_rules! cgp_namespace {\n\
                            ($name:ident) => { pub trait $name { type Delegate; } };\n\
                        }\n\
                        cgp_namespace!(Impostor);\n\
                    }\n\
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

// Property: a namespace that `cgp_namespace!` wrote counts, whatever its entries and its parent,
//   and so does one that CGP's crates define.
#[test]
fn a_namespace_is_known_by_the_macro_or_the_crate() {
    let namespaces = [
        "DefaultNamespace",
        "DefaultImpls1",
        "KeyedNs",
        "TypeNs",
        "EmptyNs",
        "ChildNs",
        "MadeNs",
    ];
    check_namespaces(&namespaces, true);
}

// Property: a trait that the program writes by hand counts with an entry for a component or a path,
//   or with a parent that counts.
#[test]
fn a_hand_written_namespace_is_known_by_its_entries_or_its_parent() {
    check_namespaces(&["HandKeyed", "HandPath", "HandChild"], true);
}

// Property: a trait without that evidence does not count: one written by hand whose only entry is
//   for an ordinary type, one from a program's own macro of the name, and one with a method too.
#[test]
fn a_trait_without_evidence_is_no_namespace() {
    check_namespaces(&["HandType", "Impostor", "Office", "CanGreet"], false);
}
