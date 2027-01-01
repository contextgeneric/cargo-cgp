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

/// Check which of the printed `paths` in `program` keep their module.
fn check_kept(program: &str, read_glob_items: bool, paths: &[(&str, bool)]) {
    with_tcx(program, |tcx| {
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
        SHOP,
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
        SHOP,
        false,
        &[
            ("shop::till::Coin", false),
            ("bank::Coin", false),
            ("bank::Note", true),
        ],
    );
}

// Concern: a `*` can bring a module to the crate's root, as it does with the one that `#[cgp_type]`
//   writes for a key. A path from that module could then pass for a path from the root, which names
//   another item.
// Handled: the compiler prints a path from the root only through what the root declares, so the
//   imported type stands alone, and one in a module that the root declares keeps it.
#[test]
fn a_type_in_an_imported_module_stands_alone() {
    let program = "
        pub mod shop {
            pub mod till { pub struct Coin; pub struct Note; }
            pub use till::{Coin, Note};
        }
        pub mod back { pub mod desk { pub struct Pen; } pub use desk::Pen; }
        pub mod desk { pub struct Pen; }
        use shop::*;
        use back::*;
        pub fn pay(_coin: Coin, _note: Note, _pen: Pen) {}";
    check_kept(
        program,
        true,
        &[
            ("till::Coin", false),
            ("shop::till::Note", false),
            ("back::desk::Pen", false),
            ("desk::Pen", true),
        ],
    );
}
