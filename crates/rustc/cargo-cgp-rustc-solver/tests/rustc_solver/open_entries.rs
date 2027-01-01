//! The provider that a table gives for a key, where an entry with an unresolved key answers every
//! lookup too.

use cargo_cgp_rustc_solver::{delegate_beside_error, projected_type};
use cargo_cgp_rustc_testing::{bound_on, definition_of, with_expanded_tcx};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{Ty, TyCtxt};

use crate::rustc_solver::support::orders;

/// `Shared` and `Full` have an entry for `Key`, and `Bare` and `Empty` have none. Nothing declares
/// `Missing`, which the entries of a test name.
const ITEMS: &str = "use cgp::prelude::*;
    use cgp::core::component::DelegateComponent;
    pub struct Key;
    pub struct Other;
    pub struct First;
    pub struct Second;
    pub struct App;
    pub struct Wrap<T>(pub T);
    cgp_namespace! { new Shared { Key: First } }
    cgp_namespace! { new Bare { Other: First } }
    delegate_components! { new Full { Key: First } }
    delegate_components! { new Empty { Other: First } }
";

/// Run `check` on the program with each of `tables`, written in this order, with the table and the
/// key of the lookup `<table as DelegateComponent<key>>`, and the provider that the compiler itself
/// gives for it.
fn with_lookup(
    tables: &[&str],
    (table, key): (&str, &str),
    check: impl for<'tcx> FnOnce(TyCtxt<'tcx>, [Ty<'tcx>; 2], Option<String>) + Send,
) {
    let wired = tables
        .iter()
        .map(|table| format!("delegate_components! {{ {table} }}\n"));
    let program = format!(
        "{ITEMS}{}pub type Lookup = ({table}, {key});\n\
         pub type Given = <{table} as DelegateComponent<{key}>>::Delegate;\n",
        wired.collect::<String>()
    );
    with_expanded_tcx(&program, |tcx| {
        let alias = |name: &str| tcx.type_of(definition_of(tcx, name));
        let alias = |name: &str| alias(name).instantiate_identity().skip_norm_wip();
        let given = projected_type(tcx, alias("Given"));
        let lookup = alias("Lookup").tuple_fields();
        check(tcx, [lookup[0], lookup[1]], given.map(shown));
    });
}

/// The text of `ty`, without the modules of its names.
fn shown(ty: Ty<'_>) -> String {
    with_forced_trimmed_paths!(ty.to_string())
}

/// Check the provider of the lookup `(table, key)` in each order of `tables`.
fn check_provider(tables: &[&str], lookup: (&str, &str), expected: Option<&str>) {
    for order in orders(tables.len()) {
        let written: Vec<&str> = order.iter().map(|&index| tables[index]).collect();
        with_lookup(&written, lookup, |tcx, types, _| {
            let found = delegate_beside_error(tcx, bound_on(tcx, "DelegateComponent", types));
            let found = found.map(shown);
            assert_eq!(found.as_deref(), expected, "{lookup:?} in {written:?}");
        });
    }
}

/// The lookup of `Key` on `App`.
const OF_APP: (&str, &str) = ("App", "Key");

// Property: without an unresolved entry that matches the lookup, nothing is given, also where the
//   table has no entry for the key at all.
#[test]
fn a_lookup_without_an_unresolved_entry_is_left_alone() {
    check_provider(&["App { Key: First }"], OF_APP, None);
    check_provider(&["App { Other: First }"], OF_APP, None);
    check_provider(&["App { namespace Shared; }"], OF_APP, None);
    // The entry is of another table, or of another instance of the same one.
    let other_table = ["App { Key: First }", "Wrap<u8> { Missing: Second }"];
    check_provider(&other_table, OF_APP, None);
    let other_instance = [
        "<T> Wrap<T> { Key: First }",
        "Wrap<u16> { Missing: Second }",
    ];
    check_provider(&other_instance, ("Wrap<u8>", "Key"), None);
}

/// Tables that answer a lookup, an unresolved entry to write beside them, and the lookup.
type Answered = (
    &'static [&'static str],
    &'static str,
    (&'static str, &'static str),
);

/// Each way in which a table gives the provider `First` for the key of a lookup. The last table
/// also joins a namespace that lacks the key.
const ANSWERED: &[Answered] = &[
    (&["App { Key: First }"], "App { Missing: Second }", OF_APP),
    (
        &["App { namespace Shared; }"],
        "App { Missing: Second }",
        OF_APP,
    ),
    (&["App { Key -> Full }"], "App { Missing: Second }", OF_APP),
    (
        &["App { @app.Key: First }"],
        "App { @app.Missing: Second }",
        ("App", "Path!(@app.Key)"),
    ),
    (
        &["<T> Wrap<T> { Key: First }"],
        "<T> Wrap<T> { Missing: Second }",
        ("Wrap<u8>", "Key"),
    ),
    (
        &["App { namespace Bare; }", "App { Key: First }"],
        "App { Missing: Second }",
        OF_APP,
    ),
];

// Property: beside an unresolved entry, the provider is that of the entry that resolves, in any
//   order of the entries.
#[test]
fn an_entry_that_resolves_gives_its_provider() {
    for (tables, unresolved, lookup) in ANSWERED {
        check_provider(&[*tables, &[*unresolved]].concat(), *lookup, Some("First"));
    }
}

// Property: the provider is the one that the compiler gives once the unresolved entry is gone.
#[test]
fn the_provider_is_that_of_the_repaired_program() {
    for (tables, unresolved, lookup) in ANSWERED {
        let repaired = std::sync::Mutex::new(None);
        with_lookup(tables, *lookup, |_, _, given| {
            *repaired.lock().unwrap() = given
        });
        let repaired = repaired.into_inner().unwrap().expect("a provider");
        check_provider(
            &[*tables, &[*unresolved]].concat(),
            *lookup,
            Some(&repaired),
        );
    }
}

// Property: where no entry that resolves gives a provider, the type is the error that the compiler
//   has reported.
// Concern: a joined namespace fits every key, and a forwarded key fits also when its table lacks
//   it. Such an entry could leave the provider open.
// Handled: an entry counts only once its bounds and its `Delegate` are settled.
#[test]
fn an_unresolved_entry_alone_gives_the_error() {
    for tables in [
        &["App { Missing: Second }"][..],
        &["App { Missing: Second }", "App { Other: First }"],
        &["App { Missing: Second }", "App { namespace Bare; }"],
        &["App { Missing: Second }", "App { Key -> Empty }"],
    ] {
        check_provider(tables, OF_APP, Some("{type error}"));
    }
    let of_path = ("App", "Path!(@app.Key)");
    check_provider(
        &["App { @app.Missing: Second }"],
        of_path,
        Some("{type error}"),
    );
}

// Property: an entry whose value does not resolve gives the error too, beside an unresolved key.
#[test]
fn an_undeclared_provider_is_the_error() {
    let tables = ["App { Key: Missing }", "App { Lost: Second }"];
    check_provider(&tables, OF_APP, Some("{type error}"));
}
