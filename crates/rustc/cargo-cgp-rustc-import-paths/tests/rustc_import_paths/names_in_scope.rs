//! The name by which a module has an item, over the `use` items of a program.

use cargo_cgp_facts::{CanCheckNameInScope as _, CanNameInScope as _};
use cargo_cgp_rustc_import_paths::is_name_taken;
use rustc_span::Symbol;

use crate::rustc_import_paths::support::with_subject;

/// The modules that the tests import from. `shop` declares `Coin`, and each other one has it under
/// a name of its own, or lets no one else see it.
const MODULES: &str = "
    pub mod shop { pub struct Coin; pub struct Bag; mod back { pub struct Inner; } }
    pub mod facade { pub use crate::shop::Coin; }
    pub mod renaming { pub use crate::shop::Coin as Token; }
    pub mod nameless { pub use crate::shop::Coin as _; }
    pub mod guarded { #[allow(unused_imports)] use crate::shop::Coin; }
    pub mod chained { pub use crate::renaming::*; }
    pub mod round { pub use crate::round_trip::*; }
    pub mod round_trip { pub use crate::renaming::*; pub use crate::round::*; }
    pub mod taken { pub use crate::renaming::*; pub struct Token; }
    pub mod hiding { #[allow(unused_imports)] pub use crate::renaming::*; struct Token; }
    pub mod reused { pub use crate::shop::Bag as Coin; pub use crate::shop::*; }";

/// Check the name that a module with the items `user` has for the struct `shop::Coin`.
fn check_name(user: &str, expected: Option<&str>) {
    let items = format!(
        "{MODULES}
        pub mod user {{ #![allow(unused_imports)] {user} pub type Owner = crate::shop::Coin; }}"
    );
    with_subject(&items, "Subject = user::Owner", |cx, subject, _| {
        let coin = subject.ty_adt_def().expect("a struct").did();
        let owner = cargo_cgp_rustc_testing::definition_of(cx.tcx, "user::Owner");
        let found = cx.name_in_scope(coin, owner);
        assert_eq!(found.as_deref(), expected, "`{user}`");
    });
}

// Property: a `use` gives an item the name that it writes, also in a list, for a re-export that has
//   another name, and for a raw name with its `r#`. One without a name gives none, and of several
//   names the first counts.
#[test]
fn an_import_gives_the_name_that_it_writes() {
    for (user, expected) in [
        ("", None),
        ("use crate::shop;", None),
        ("use crate::shop::Bag;", None),
        ("use crate::shop::Bag as Coin;", None),
        ("use crate::shop::Coin;", Some("Coin")),
        ("use crate::shop::Coin as Money;", Some("Money")),
        ("use crate::shop::Coin as r#type;", Some("r#type")),
        ("use crate::shop::Coin as _;", None),
        ("use crate::shop::{Bag, Coin as Money};", Some("Money")),
        ("use crate::{shop::{Bag, Coin}};", Some("Coin")),
        ("use crate::renaming::Token;", Some("Token")),
        (
            "use crate::shop::Coin as One; use crate::shop::Coin as Two;",
            Some("One"),
        ),
        (
            "use crate::shop::Coin as _; use crate::shop::Coin as Two;",
            Some("Two"),
        ),
        ("pub fn run() { use crate::shop::Coin; }", None),
        ("pub mod inside { use crate::shop::Coin; }", None),
    ] {
        check_name(user, expected);
    }
}

// Property: a glob gives an item the name that the imported module has for it, through any number
//   of globs, and only where the importing module may see that name. A name that the module on the
//   way gives to something else hides it, and a `use` that writes a name comes before a glob.
// Concern: globs can lead back to where they started.
// Handled: the search goes through each module once. A name behind two globs is then missed when
//   the first one leads through a module that hides it.
#[test]
fn a_glob_gives_the_name_of_the_other_module() {
    for (user, expected) in [
        ("use crate::shop::*;", Some("Coin")),
        ("use crate::facade::*;", Some("Coin")),
        ("use crate::renaming::*;", Some("Token")),
        ("use crate::nameless::*;", None),
        ("use crate::guarded::*;", None),
        ("use crate::chained::*;", Some("Token")),
        ("use crate::round::*;", Some("Token")),
        ("use crate::taken::*;", None),
        ("use crate::reused::*;", None),
        ("use crate::renaming::*; pub struct Token;", None),
        (
            "use crate::renaming::*; use crate::shop::Bag as Token;",
            None,
        ),
        ("use crate::renaming::*; pub fn Token() {}", Some("Token")),
        ("use crate::taken::*; use crate::shop::*;", Some("Coin")),
        (
            "use crate::renaming::*; use crate::hiding::*;",
            Some("Token"),
        ),
        ("use crate::hiding::*; use crate::renaming::*;", None),
        (
            "use crate::shop::*; use crate::shop::Coin as Money;",
            Some("Money"),
        ),
    ] {
        check_name(user, expected);
    }
}

// Property: a module inside another one sees the private names of the outer one through a glob,
//   and the module that declares an item has it by the name of its declaration.
#[test]
fn a_module_sees_the_names_of_those_around_it() {
    let items = format!(
        "{MODULES}
        #[allow(unused_imports)] use shop::Coin as Money;
        #[allow(unused_imports)] pub mod user {{ use super::*; pub type Owner = crate::shop::Coin; }}"
    );
    with_subject(&items, "Subject = user::Owner", |cx, subject, alias| {
        let coin = subject.ty_adt_def().expect("a struct").did();
        let of = |path| cargo_cgp_rustc_testing::definition_of(cx.tcx, path);
        assert_eq!(
            cx.name_in_scope(coin, of("user::Owner")).as_deref(),
            Some("Money")
        );
        assert_eq!(cx.name_in_scope(coin, alias).as_deref(), Some("Money"));
        assert_eq!(
            cx.name_in_scope(coin, of("shop::Bag")).as_deref(),
            Some("Coin")
        );
        assert_eq!(cx.name_in_scope(coin, of("shop::back::Inner")), None);
    });
}

// Property: a glob of a module of another crate gives an item its public name there.
#[test]
fn a_glob_of_another_crate_gives_the_public_name() {
    for (import, expected) in [
        ("use cgp::prelude::*;", Some("UseType")),
        ("use cgp::core::error::*;", None),
        ("", None),
    ] {
        let items =
            format!("#[allow(unused_imports)] pub mod user {{ {import} pub struct Owner; }}");
        with_subject(
            &items,
            "Subject = cgp::prelude::UseType<u8>",
            |cx, subject, _| {
                let item = subject.ty_adt_def().expect("a struct").did();
                let owner = cargo_cgp_rustc_testing::definition_of(cx.tcx, "user::Owner");
                assert_eq!(
                    cx.name_in_scope(item, owner).as_deref(),
                    expected,
                    "`{import}`"
                );
            },
        );
    }
}

/// Check whether `Coin` stands for the struct `shop::Coin` where `Owner` is declared, in the module
/// with the items `user`.
fn check_own_name(user: &str, owner: &str, expected: bool) {
    let items = format!("{MODULES}\n#[allow(unused)] pub mod user {{ {user} }}");
    with_subject(&items, "Subject = shop::Coin", |cx, subject, _| {
        let coin = subject.ty_adt_def().expect("a struct").did();
        let owner = cargo_cgp_rustc_testing::definition_of(cx.tcx, owner);
        let found = cx.is_in_scope_as(coin, "Coin", owner);
        assert_eq!(found, expected, "`{user}`");
    });
}

// Property: a module has an item by a given name exactly when one of its names for the item is that
//   one, whatever other names it has. A name that stands for another item does not count.
#[test]
fn any_of_the_names_of_a_module_counts() {
    for (user, expected) in [
        ("", false),
        ("use crate::shop::Coin;", true),
        ("use crate::shop::Coin as Money;", false),
        (
            "use crate::shop::Coin as Money; use crate::shop::Coin;",
            true,
        ),
        ("use crate::shop::Coin as _;", false),
        ("use crate::shop::*;", true),
        ("use crate::renaming::*;", false),
        ("use crate::renaming::*; use crate::shop::*;", true),
        ("use crate::shop::Coin as Money; use crate::shop::*;", true),
        ("use crate::shop::Bag as Coin;", false),
        ("use crate::shop::*; use crate::shop::Bag as Coin;", false),
    ] {
        check_own_name(
            &format!("{user} pub struct Owner;"),
            "user::Owner",
            expected,
        );
    }
}

// Property: the innermost block or module that writes the name decides, and what the owner's own
//   body imports does not count, nor does the module around an inner one.
#[test]
fn the_innermost_scope_that_writes_the_name_decides() {
    let own = "use crate::shop::Coin;";
    let other = "use crate::shop::Bag as Coin;";
    let glob = "use crate::shop::*;";
    for (module, block, inner, expected) in [
        ("", own, "", true),
        ("", glob, "", true),
        ("", "", own, false),
        (own, "", "", true),
        (own, other, "", false),
        (other, own, "", true),
        (other, glob, "", true),
        (own, "use crate::shop::Bag;", "", true),
        ("", "use crate::shop::Coin as Money;", "", false),
    ] {
        let user = format!("{module} pub fn run() {{ {block} fn owner() {{ {inner} }} }}");
        check_own_name(&user, "user::run::owner", expected);
    }
    let nested = format!("pub fn run() {{ {own} mod inner {{ pub fn owner() {{}} }} }}");
    check_own_name(&nested, "user::run::inner::owner", false);
}

// Property: a name is taken where the module has a type, a trait, or a module of that name, through
//   a declaration, a `use`, or a glob whose name the module may see. A function takes none, and
//   neither does a name of the prelude that no import writes.
#[test]
fn a_name_is_taken_by_anything_that_has_it() {
    for (user, name, expected) in [
        ("", "Coin", false),
        ("pub struct Coin;", "Coin", true),
        ("pub mod Coin {}", "Coin", true),
        ("pub fn Coin() {}", "Coin", false),
        ("use crate::shop::Coin as Token;", "Coin", false),
        ("use crate::shop::Bag as Coin;", "Coin", true),
        ("use crate::chained::*;", "Token", true),
        ("use crate::guarded::*;", "Coin", false),
        ("use crate::round::*;", "Coin", false),
        ("use cgp::prelude::*;", "UseType", true),
        ("use cgp::prelude::*;", "Coin", false),
        ("pub fn run() { use crate::shop::Coin; }", "Coin", false),
        ("", "String", false),
    ] {
        let items = format!(
            "{MODULES}
            pub mod user {{ #![allow(unused_imports)] {user} pub type Owner = crate::shop::Bag; }}"
        );
        with_subject(&items, "Subject = user::Owner", |cx, _, _| {
            let owner = cargo_cgp_rustc_testing::definition_of(cx.tcx, "user::Owner");
            let module = cx.tcx.parent_module_from_def_id(owner.expect_local());
            let taken = is_name_taken(cx.tcx, Symbol::intern(name), module);
            assert_eq!(taken, expected, "`{name}` in `{user}`");
        });
    }
}
