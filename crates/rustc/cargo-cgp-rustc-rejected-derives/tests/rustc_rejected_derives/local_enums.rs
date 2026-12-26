//! The question of which enums the program declares, answered by the compiler's context.

use cargo_cgp_facts::CanReadSourceText as _;
use cargo_cgp_rejected_derives::CanListLocalEnums as _;
use rustc_hir::def::DefKind;

use crate::rustc_rejected_derives::support::with_items;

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
                (declared.path, names.collect::<Vec<_>>())
            })
            .collect();
        let expected = [
            ("Shape", vec!["Circle", "Rect", "Unit"]),
            ("inner::Never", vec![]),
            ("run::Local", vec!["Only"]),
            ("Last", vec!["End"]),
        ];
        let expected = expected.map(|(name, variants)| {
            let variants = variants.into_iter().map(str::to_owned);
            (name.to_owned(), variants.collect::<Vec<_>>())
        });
        assert_eq!(found, expected);
    });
}

// Property: the path of an enum is what the compiler prints for its type before the generic
//   arguments, in a module, in a function, and in the methods of an impl. This program has no
//   error, so no path is shortened.
#[test]
fn the_path_of_an_enum_begins_its_printed_type() {
    let items = "
        pub mod shapes { pub enum Shape<T> { Circle(T) } pub enum Color {} }
        pub mod tiles { pub enum Shape<'a, T> { Circle(&'a T) } pub struct Tile; }
        pub enum Tile {}
        pub struct App;
        impl App { pub fn own(&self) { #[allow(dead_code)] enum Form {} } }
        impl Drop for App { fn drop(&mut self) { #[allow(dead_code)] enum Form<T> { One(T) } } }";
    with_items(items, |cx, _| {
        let printed: Vec<(String, String)> = cx
            .tcx
            .hir_crate_items(())
            .definitions()
            .filter(|&local| cx.tcx.def_kind(local) == DefKind::Enum)
            .map(|local| cx.tcx.type_of(local).instantiate_identity().skip_norm_wip())
            .zip(cx.local_enums())
            .map(|(ty, declared)| (declared.path, ty.to_string()))
            .collect();
        let expected = [
            ("shapes::Shape", "shapes::Shape<T>"),
            ("shapes::Color", "shapes::Color"),
            ("tiles::Shape", "tiles::Shape<'a, T>"),
            ("Tile", "Tile"),
            ("App::own::Form", "App::own::Form"),
            (
                "<App as std::ops::Drop>::drop::Form",
                "<App as std::ops::Drop>::drop::Form<T>",
            ),
        ];
        assert_eq!(
            printed,
            expected.map(|(path, ty)| (path.to_owned(), ty.to_owned()))
        );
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

// Property: the place of a variant whose name a macro takes as an argument is the whole variant in
//   the macro, so it is the same for every enum that the macro's calls write, whatever the names
//   are. A name that the macro passes on with the rest of the variant keeps its own place.
// Concern: the error of a derive covers the whole variant there too.
// Handled: a place counts as covered when the two are equal.
#[test]
fn a_name_from_an_argument_has_the_place_of_its_variant() {
    let items = "
        macro_rules! given {
            ($name:ident, $variant:ident) => { pub enum $name { $variant { width: u8 }, Other } };
        }
        given!(Left, Rect);
        given!(Right, Line);
        macro_rules! passed { ($($item:tt)*) => { $($item)* }; }
        passed!(pub enum Whole { Kept { width: u8 } });";
    with_items(items, |cx, _| {
        let enums = cx.local_enums();
        let text = |span| cx.source_text(span).expect("the source");
        let [left, right, whole] = &enums[..] else {
            panic!("the program has three enums");
        };
        for declared in [left, right] {
            let names: Vec<_> = declared
                .variant_names
                .iter()
                .map(|&span| text(span))
                .collect();
            assert_eq!(names, ["$variant { width: u8 }", "Other"]);
        }
        let [of_left, of_right] = [left, right].map(|declared| declared.variant_names[0]);
        assert_eq!((of_left.lo(), of_left.hi()), (of_right.lo(), of_right.hi()));
        assert_eq!(text(whole.variant_names[0]), "Kept");
    });
}
