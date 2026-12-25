//! The question of which enums the program declares, answered by the compiler's context.

use cargo_cgp_facts::{CanNameItem as _, CanReadSourceText as _};
use cargo_cgp_rejected_derives::CanListLocalEnums as _;

use crate::driver::undeclared_traits::with_items;

// Property: every enum of the program is listed in the order of the source, one inside a function
//   or a module included, with the name of each variant in the declared order. A struct and a union
//   are none, and neither is an enum that the program only uses.
#[test]
fn the_enums_of_the_program_are_listed_with_their_variants() {
    let items = "
        #[derive(Debug)]
        pub enum Shape { Circle(u8), #[doc(hidden)] Rect { width: u8 }, Unit }
        pub struct Holder(pub Option<u8>);
        pub union Bits { pub byte: u8 }
        pub mod inner { pub enum Never {} }
        pub fn run() { #[allow(dead_code)] enum Local { Only } }
        pub enum Last { End }";
    with_items(items, |cx, _| {
        let found: Vec<_> = cx
            .local_enums()
            .into_iter()
            .map(|declared| {
                let names = declared.variant_names.into_iter();
                let names = names.map(|span| cx.source_text(span).expect("the source"));
                (cx.item_name(declared.enum_did), names.collect::<Vec<_>>())
            })
            .collect();
        let expected = [
            ("Shape", vec!["Circle", "Rect", "Unit"]),
            ("Never", vec![]),
            ("Local", vec!["Only"]),
            ("Last", vec!["End"]),
        ];
        let expected = expected.map(|(name, variants)| {
            let variants = variants.into_iter().map(str::to_owned);
            (name.to_owned(), variants.collect::<Vec<_>>())
        });
        assert_eq!(found, expected);
    });
}

// Property: the variants that a macro writes itself stand at one place for every enum that its
//   calls write, which is in the macro's definition.
#[test]
fn the_variants_of_one_macro_share_a_place() {
    let items = "
        macro_rules! shared { ($name:ident) => { pub enum $name { Shared(u8) } }; }
        shared!(Left);
        shared!(Right);";
    with_items(items, |cx, _| {
        let enums = cx.local_enums();
        assert_eq!(enums.len(), 2);
        let [left, right] = [&enums[0], &enums[1]].map(|declared| declared.variant_names[0]);
        assert_eq!(cx.source_text(left).as_deref(), Some("Shared"));
        assert_eq!((left.lo(), left.hi()), (right.lo(), right.hi()));
    });
}
