//! The names that a program imports with a `*`, and those that need their module.

use cargo_cgp_rustc_ambiguous_names::ambiguous_type_names;
use cargo_cgp_rustc_testing::with_tcx;

/// Three types named `Coin`, one of which the program imports with a `*`, beside the variants of an
/// enum.
const SHOP: &str = "
    pub mod shop { pub mod till { pub struct Coin; } }
    pub mod bank { pub struct Coin; pub struct Note; }
    pub enum Shape { Circle }
    use shop::till::*;
    use Shape::*;
    pub fn pay(_coin: Coin, _note: bank::Note) -> Shape { Circle }";

/// Check which of the printed `paths` keep their module.
fn check_kept(read_glob_items: bool, paths: &[(&str, bool)]) {
    with_tcx(SHOP, |tcx| {
        let names = ambiguous_type_names(tcx, read_glob_items).expect("the names are resolved");
        for &(path, kept) in paths {
            let name = path.rsplit("::").next().expect("a name");
            assert_eq!(names.keeps_qualifier(path, name), kept, "`{path}`");
        }
    });
}

// Property: a type that a `*` brings in needs no module, from whichever of its modules on its path
//   is printed. Another type of the name keeps its own, and so does each name that no `*` brings
//   in.
#[test]
fn only_the_imported_type_stands_alone() {
    check_kept(
        true,
        &[
            ("shop::till::Coin", false),
            ("bank::Coin", true),
            ("bank::Note", true),
            ("std::fmt::Error", true),
            ("Shape::Circle", false),
        ],
    );
}

// Property: without the items behind each `*`, a name that one brings in stands alone whichever
//   type it is, and the others keep their module.
#[test]
fn an_imported_name_stands_alone_without_its_item() {
    check_kept(
        false,
        &[
            ("shop::till::Coin", false),
            ("bank::Coin", false),
            ("bank::Note", true),
        ],
    );
}
