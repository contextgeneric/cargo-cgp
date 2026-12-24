//! `CanListWiringEntries` on the compiler's context, over programs that wire several tables.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::{CanListWiringEntries as _, WiringEntry};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::with_subject;

/// Two components, and four tables: `Store<u16>`, `Store<u8>`, `Other`, and one that CGP defines.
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

/// Each of `entries` as its table and its key, by their own names.
fn shown<'tcx>(entries: &[WiringEntry<RustcCx<'_, 'tcx>>]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| with_forced_trimmed_paths!(format!("{}: {}", entry.table, entry.key)))
        .collect()
}

/// Check that the compiler's context lists `expected` for the type `table`.
fn check_entries(table: &str, expected: &[&str]) {
    with_subject(SHOP, &format!("Subject = {table}"), |cx, table_ty, _| {
        let entries = cx.wiring_entries(table_ty);
        assert_eq!(shown(&entries), expected, "the entries of `{table}`");
    });
}

// Property: for all tables, the list holds the entries of its struct, in written order, with the
//   table and the key of each. It holds those of every instance, and none of another struct.
#[test]
fn a_table_lists_the_entries_of_its_struct() {
    let store = [
        "Store<u16>: PricerComponent",
        "Store<u16>: GreeterComponent",
        "Store<u8>: Key",
    ];
    for instance in ["Store<u8>", "Store<u16>", "Store<String>"] {
        check_entries(instance, &store);
    }
    check_entries("Other", &["Other: GreeterComponent"]);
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
