//! `CanRecognizeContext` on the compiler's context, over types that the compiler built.

use cargo_cgp_walk::CanRecognizeContext as _;

use crate::rustc_wired_types::support::with_subject;

// Property: a struct, an enum, or a union of the program can be a context, with wiring or without,
//   and one of another crate can when some instance has wiring. A type without a definition cannot.
#[test]
fn a_type_can_be_a_context_by_its_definition_or_its_wiring() {
    let items = "pub struct App;\n\
                 pub enum Kind { One }\n\
                 pub union Bits { pub byte: u8 }\n\
                 pub struct KeyComponent;\n\
                 delegate_components! { Vec<u8> { KeyComponent: App } }";
    for (ty, expected) in [
        ("App", true),
        ("Kind", true),
        ("Bits", true),
        ("Vec<u8>", true),
        ("Vec<App>", true),
        ("Box<App>", false),
        ("&'static App", false),
        ("(App,)", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.can_be_context(subject), expected, "`{ty}`");
        });
    }
}
