//! The list of the types with a table.

use cargo_cgp_rustc_wired_types::wired_types;

use crate::rustc_wired_types::support::with_subject;

// Property: `wired_types` gives each type with a table once, with any number of entries. An
//   instance of a generic type counts, and the table of the whole type does not. A type without a
//   table is left out.
#[test]
fn each_type_with_a_table_comes_once() {
    let items = "pub struct KeyA; pub struct KeyB; pub struct Value;\n\
                 pub struct App;\n\
                 delegate_components! { App { KeyA: Value } }\n\
                 delegate_components! { App { KeyB: Value } }\n\
                 pub struct Shop<T>(pub T);\n\
                 delegate_components! { Shop<u8> { [KeyA, KeyB]: Value } }\n\
                 pub struct View<'a>(pub &'a str);\n\
                 delegate_components! { <'a> View<'a> { [KeyA, KeyB]: Value } }\n\
                 pub struct Open<T>(pub T);\n\
                 delegate_components! { <T> Open<T> { KeyA: Value } }\n\
                 pub struct Plain;";
    with_subject(
        items,
        "Subject = (App, Shop<u8>, Open<u8>)",
        |cx, _, subject| {
            // `cgp` has tables of its own.
            let mut tables: Vec<String> = wired_types(cx.tcx)
                .filter(|table| {
                    table
                        .ty_adt_def()
                        .is_some_and(|def| def.did().krate == subject.krate)
                })
                .map(|table| table.to_string())
                .collect();
            tables.sort();
            assert_eq!(tables, ["App", "Shop<u8>", "View<'_>"]);
        },
    );
}
