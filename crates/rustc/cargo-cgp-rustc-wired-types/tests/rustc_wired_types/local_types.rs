//! `CanRecognizeLocalType` on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::CanRecognizeLocalType as _;

use crate::rustc_wired_types::support::with_subject;

// Property: exactly a struct, enum, or union of this crate is local, whatever its arguments are.
#[test]
fn a_type_is_local_when_its_definition_is() {
    let items = "pub struct Bag<T>(pub T);\n\
                 pub enum Side { Left }\n\
                 pub union Bits { pub byte: u8 }";
    for (ty, expected) in [
        ("Bag<String>", true),
        ("Side", true),
        ("Bits", true),
        ("Vec<Side>", false),
        ("&'static Side", false),
        ("(Side, Side)", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.is_local_type(subject), expected, "`{ty}`");
        });
    }
}
