//! `CanListWiringEntries` on the compiler's context, over programs that wire several tables.

use cargo_cgp_facts::{CanListWiringEntries as _, CanRecognizeTableLookup as _, WiringEntry};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_wiring_entries::support::{ReaderCx, with_subject};

/// Two components, and the tables `Store<u16>`, `Store<u8>`, `Other`, and one that CGP defines.
/// `Store<u16>` has an entry from the macro and one that the program wrote as an impl, and
/// `Store<u8>` has one for every key. Every entry of this crate delegates to `Any`.
const SHOP: &str = "use std::marker::PhantomData;\n\
                    use cgp::core::component::DelegateComponent;\n\
                    use cgp::extra::handler::PromoteComputer;\n\
                    #[cgp_component(Pricer)]\n\
                    pub trait CanPrice { fn price(&self); }\n\
                    #[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    pub struct Any;\n\
                    pub struct Store<T>(pub PhantomData<T>);\n\
                    pub struct Other;\n\
                    delegate_components! { Store<u16> { PricerComponent: Any } }\n\
                    delegate_components! { Other { GreeterComponent: Any } }\n\
                    impl DelegateComponent<GreeterComponent> for Store<u16> { type Delegate = Any; }\n\
                    impl<Key> DelegateComponent<Key> for Store<u8> { type Delegate = Any; }\n\
                    impl DelegateComponent<GreeterComponent> for PromoteComputer<u8> {\n\
                    type Delegate = Any;\n\
                    }";

/// Tables whose entries the comparison of two types has to judge: over a parameter, with a
/// lifetime, with one type for two places, and with an associated type.
const GENERIC: &str = "use std::marker::PhantomData;\n\
                       #[cgp_component(Pricer)]\n\
                       pub trait CanPrice { fn price(&self); }\n\
                       #[cgp_component(Greeter)]\n\
                       pub trait CanGreet { fn greet(&self); }\n\
                       pub struct Any;\n\
                       pub struct Other;\n\
                       pub struct Boxed<T>(pub PhantomData<T>);\n\
                       pub struct Lent<'a>(pub &'a str);\n\
                       pub struct Pair<A, B>(pub PhantomData<(A, B)>);\n\
                       pub trait HasPart { type Part; }\n\
                       impl HasPart for Other { type Part = u16; }\n\
                       delegate_components! { <T> Boxed<T> { PricerComponent: Any } }\n\
                       delegate_components! { <T> Boxed<Vec<T>> { GreeterComponent: Any } }\n\
                       delegate_components! { Lent<'static> { GreeterComponent: Any } }\n\
                       delegate_components! { <T> Pair<T, T> { GreeterComponent: Any } }\n\
                       delegate_components! {\n\
                           Pair<u8, <Other as HasPart>::Part> { PricerComponent: Any }\n\
                       }";

/// Each of `entries` as its table and its key, by their own names.
fn shown<'tcx>(entries: &[WiringEntry<ReaderCx<'tcx>>]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| with_forced_trimmed_paths!(format!("{}: {}", entry.table, entry.key)))
        .collect()
}

/// Check that the compiler's context lists `expected` for the type `table` of [`SHOP`].
fn check_entries(table: &str, expected: &[&str]) {
    check_entries_in(SHOP, table, expected);
}

/// Check that the compiler's context lists `expected` for the type `table` of `program`.
fn check_entries_in(program: &str, table: &str, expected: &[&str]) {
    with_subject(program, &format!("Subject = {table}"), |cx, table_ty, _| {
        let entries = cx.wiring_entries(table_ty);
        assert_eq!(shown(&entries), expected, "the entries of `{table}`");
    });
}

// Property: for all tables, the list holds the entries of that instance, in written order, with the
//   table and the key of each. It holds none of another instance or of another struct.
#[test]
fn a_table_lists_the_entries_of_its_instance() {
    let store = [
        "Store<u16>: PricerComponent",
        "Store<u16>: GreeterComponent",
    ];
    check_entries("Store<u16>", &store);
    check_entries("Store<u8>", &["Store<u8>: Key"]);
    check_entries("Store<String>", &[]);
    check_entries("Other", &["Other: GreeterComponent"]);
}

// Property: a parameter of an entry stands for any type, at the place where the entry has it.
#[test]
fn an_entry_over_a_parameter_is_one_of_each_instance() {
    let [any, list] = [
        "Boxed<T>: PricerComponent",
        "Boxed<Vec<T>>: GreeterComponent",
    ];
    check_entries_in(GENERIC, "Boxed<u8>", &[any]);
    check_entries_in(GENERIC, "Boxed<Vec<u8>>", &[any, list]);
}

// Property: an entry that differs only in a lifetime, in an associated type, or in one type for two
//   places is listed, as the contract says.
#[test]
fn an_entry_that_the_comparison_cannot_rule_out_is_listed() {
    check_entries_in(
        GENERIC,
        "Lent<'static>",
        &["Lent<'static>: GreeterComponent"],
    );
    let twice = "Pair<T, T>: GreeterComponent";
    let part = "Pair<u8, <Other as HasPart>::Part>: PricerComponent";
    check_entries_in(GENERIC, "Pair<u8, u16>", &[twice, part]);
    check_entries_in(GENERIC, "Pair<u8, String>", &[twice, part]);
    check_entries_in(GENERIC, "Pair<u16, String>", &[twice]);
}

// Property: a type without wiring, or one that can have none of its own, has no entries.
#[test]
fn a_type_without_wiring_lists_nothing() {
    for ty in ["Any", "u8", "(Other, Other)", "&'static Other"] {
        check_entries(ty, &[]);
    }
}

// Property: the entries that another crate wrote on a table come before this crate's.
#[test]
fn entries_of_another_crate_come_first() {
    with_subject(SHOP, "Subject = PromoteComputer<u8>", |cx, table, _| {
        let entries = cx.wiring_entries(table);
        let local: Vec<bool> = entries
            .iter()
            .map(|entry| entry.impl_did.is_local())
            .collect();
        assert!(local.len() > 1, "CGP wires its own table");
        assert_eq!(local.iter().filter(|&&local| local).count(), 1);
        assert_eq!(local.last(), Some(&true), "this crate's entry is the last");
    });
}

// Property: the local entries are those of every table that this crate wrote, a foreign table's
//   included, with those of one table together.
#[test]
fn the_local_entries_leave_out_other_crates() {
    with_subject(SHOP, "Subject = Other", |cx, _, _| {
        let mut listed = shown(&cx.local_wiring_entries());
        let stores = |entry: &String| entry.starts_with("Store<");
        let first = listed.iter().position(stores).expect("`Store` is wired");
        assert_eq!(
            listed[first..first + 3],
            [
                "Store<u16>: PricerComponent",
                "Store<u16>: GreeterComponent",
                "Store<u8>: Key",
            ],
        );
        listed.retain(|entry| !stores(entry));
        listed.sort();
        assert_eq!(
            listed,
            [
                "Other: GreeterComponent",
                "PromoteComputer<u8>: GreeterComponent",
            ],
        );
    });
}

// Property: the trait of the entries is known by its definition, so a trait of the same name that
//   the program declares is not taken for it, and neither is another trait of CGP.
#[test]
fn the_trait_of_the_entries_is_known_by_its_definition() {
    let items = "pub mod own { pub trait DelegateComponent {} }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, count) in [("DelegateComponent", 2), ("IsProviderFor", 1)] {
            let traits: Vec<_> = cx
                .tcx
                .all_traits_including_private()
                .filter(|&trait_did| cx.tcx.item_name(trait_did).as_str() == name)
                .collect();
            assert_eq!(traits.len(), count, "`{name}`");
            for trait_did in traits {
                let expected = name == "DelegateComponent" && !trait_did.is_local();
                assert_eq!(cx.is_table_lookup(trait_did), expected, "{trait_did:?}");
            }
        }
    });
}
