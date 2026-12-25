//! `CanNameType` on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::CanNameType as _;

use crate::rustc_handle::support::with_subject;

// Property: exactly a struct, enum, or union has a name, whichever crate declares it. The name
//   leaves out the module and the arguments, and a renaming import does not change it.
#[test]
fn a_type_is_named_as_its_declaration_is() {
    let items = "pub mod shop {\n\
                 pub struct Bag<T>(pub T);\n\
                 pub enum Side { Left }\n\
                 pub union Bits { pub byte: u8 }\n\
                 }\n\
                 pub use shop::Side as Edge;";
    for (ty, expected) in [
        ("shop::Bag<String>", Some("Bag")),
        ("Edge", Some("Side")),
        ("shop::Bits", Some("Bits")),
        ("Vec<u8>", Some("Vec")),
        ("&'static Edge", None),
        ("(Edge, Edge)", None),
        ("u8", None),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.type_name(subject).as_deref(), expected, "`{ty}`");
        });
    }
}
