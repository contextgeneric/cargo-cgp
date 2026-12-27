//! The question of whether the text of a type leaves out a lifetime, answered by the compiler's
//! context.

use cargo_cgp_facts::CanCheckOmittedLifetime as _;

use crate::rustc_handle::support::with_subject;

// Property: `omits_lifetime` is true exactly when a struct would have to name a lifetime for a
//   field of the type, which the text of the type leaves out. Each type stands beside one that has
//   its shape and needs no name.
#[test]
fn only_a_lifetime_that_a_field_has_to_name_is_omitted() {
    for (alias, omits) in [
        ("Subject<'a> = &'a str", true),
        ("Subject = String", false),
        ("Subject = &'static str", true),
        ("Subject<'a> = Vec<Option<&'a u8>>", true),
        ("Subject = Vec<Option<u8>>", false),
        ("Subject<'a> = View<'a>", true),
        ("Subject = Bag<u8>", false),
        ("Subject = fn(&u8) -> &u8", false),
        ("Subject<'a> = fn(&u8, &'a u8)", true),
        ("Subject = Box<dyn Show>", false),
        ("Subject<'a> = Box<dyn Show + 'a>", false),
        ("Subject<'a> = &'a dyn Show", true),
        ("Subject = Box<dyn Fn(&u8)>", false),
        ("Subject<'a> = Box<dyn Reads<'a>>", true),
        ("Subject = Box<dyn for<'b> Reads<'b>>", false),
    ] {
        let items = "pub struct View<'a>(pub &'a u8);\n\
                     pub struct Bag<T>(pub T);\n\
                     pub trait Show {}\n\
                     pub trait Reads<'a> {}";
        with_subject(items, alias, |cx, ty, _| {
            assert_eq!(cx.omits_lifetime(ty), omits, "`{alias}`");
            // The tool erases the lifetimes of most types that it asks about.
            let erased = cx.tcx.erase_and_anonymize_regions(ty);
            assert_eq!(cx.omits_lifetime(erased), omits, "`{alias}`, erased");
        });
    }
}
