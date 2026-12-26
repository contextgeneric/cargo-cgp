//! The question of which alias a place names, answered by the compiler's context.

use cargo_cgp_module_types::{AliasUse, CanFindAliasUse as _};
use cargo_cgp_rustc_testing::{definition_of, last_place_of, with_resolved_tcx};

use crate::rustc_module_types::support::ReaderCx;

/// A module with one enum, and a context.
const MODULE: &str = "
    use cgp::prelude::*;
    #[cgp_type]
    pub trait HasUnitType { type Unit; }
    #[cgp_module(HasSlotTypes)]
    #[use_type(HasUnitType.Unit)]
    pub mod slot_types {
        use super::HasUnitType;
        pub enum Slot { Inside { unit: Unit }, Outside }
        pub struct Row { pub slot: Slot }
    }
    pub struct App;
    impl HasUnitType for App { type Unit = u64; }
";

/// Run `check` on the use that the last `Slot` of `items` is, with the compiler's context. The
/// program need not type-check.
fn with_last_slot(
    items: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, Option<AliasUse<ReaderCx<'tcx>>>) + Send,
) {
    let source = format!("{MODULE}{items}\n");
    with_resolved_tcx(&source, |tcx| {
        let caret = last_place_of(tcx, &source, "Slot");
        let cx = ReaderCx { tcx };
        check(cx, cx.alias_use_at(caret));
    });
}

/// Check the contexts around the last `Slot` of `items`, and the macro whose call holds it. The
/// path names the alias of the module.
fn check(items: &str, contexts: &[&str], macro_call: Option<&str>) {
    with_last_slot(items, |cx, found| {
        let found = found.unwrap_or_else(|| panic!("a use of the alias in {items}"));
        assert_eq!(found.alias, definition_of(cx.tcx, "slot_types::Slot"));
        assert_eq!(found.written, "Slot", "{items}");
        assert_eq!(found.contexts_around, contexts, "{items}");
        assert_eq!(found.macro_call.as_deref(), macro_call, "{items}");
    });
}

// Property: a path that names the alias is found in an expression and in a pattern, also when it
//   goes on to a variant, and in a closure.
#[test]
fn a_path_is_found_wherever_a_body_has_it() {
    for body in [
        "{ let slot = Slot::Outside; }",
        "{ let slot = Slot::Inside { unit: 1u64 }; }",
        "{ if let Slot::Outside = slot {} }",
        "{ let make = || Slot::Outside; }",
    ] {
        check(
            &format!("pub fn run(slot: &Slot<App>) {body}"),
            &["App"],
            None,
        );
    }
}

// Property: the contexts are those that the signature, the type of a constant, or the header of the
//   impl gives an alias of the module, each once, as the program writes them.
#[test]
fn the_contexts_are_read_off_the_signature() {
    for (items, contexts) in [
        ("pub fn run() { let slot = Slot::Outside; }", &[][..]),
        (
            "pub fn run(row: Row<App>, slot: Option<&Slot<App>>) { let slot = Slot::Outside; }",
            &["App"],
        ),
        (
            "pub fn run<A: HasUnitType, B: HasUnitType>(a: Slot<A>) -> Slot<B> { Slot::Outside }",
            &["A", "B"],
        ),
        ("pub static EMPTY: Slot<App> = Slot::Outside;", &["App"]),
        (
            "impl App { pub fn run(&self, slot: &Slot<Self>) { let slot = Slot::Outside; } }",
            &["Self"],
        ),
        (
            "pub trait Holds<T> { fn run(); }
             impl Holds<Slot<App>> for u8 { fn run() { let slot = Slot::Outside; } }",
            &["App"],
        ),
        (
            "pub type Units<C> = Vec<<C as HasUnitType>::Unit>;
             pub fn run(units: Units<App>) { let slot = Slot::Outside; }",
            &[],
        ),
    ] {
        check(items, contexts, None);
    }
}

// Property: in the impl that a macro of CGP writes, the context of an open type is `Self`, also
//   where the macro names it `__Context__`. The path has the impl, and the macro whose call holds
//   it.
#[test]
fn a_definition_gives_its_own_context() {
    let provider = "
        #[cgp_component(Checker)]
        #[use_type(HasSlotTypes.Slot)]
        pub trait CanCheck { fn check(&self, slot: &Slot) -> bool; }
        #[cgp_impl(new CheckSlot)]
        #[use_type(HasSlotTypes.{open Slot})]
        impl Checker { fn check(&self, slot: &Slot) -> bool { matches!(slot, Slot::Outside) } }";
    let function = "
        #[cgp_fn]
        #[use_type(HasSlotTypes.{open Slot})]
        pub fn check(&self, slot: &Slot) -> bool { assert!(matches!(slot, Slot::Outside)); true }";
    for items in [provider, function] {
        check(items, &["Self"], Some("matches"));
        with_last_slot(items, |_, found| {
            assert!(found.is_some_and(|found| found.impl_did.is_some()));
        });
    }
}

// Concern: a macro of the program can write the name itself, so no call holds the place.
// Handled: the macro whose text has the place is named.
#[test]
fn a_name_in_a_macros_text_has_that_macro() {
    check(
        "pub fn run() { macro_rules! outside { () => { Slot::Outside } } let slot = outside!(); }",
        &[],
        Some("outside"),
    );
}

// Concern: a macro of the program can take the name as an argument, and the compiler's caret is
//   then on the macro's text, away from the name.
// Handled: the place of the path counts too, and that is where the caret is.
#[test]
fn a_name_that_a_macro_takes_is_found_at_its_path() {
    let items = "macro_rules! outside { ($name:ident) => { $name::Outside } }
        pub fn run(slot: &Slot<App>) { let slot = outside!(Slot); }";
    let source = format!("{MODULE}{items}\n");
    with_resolved_tcx(&source, |tcx| {
        let caret = last_place_of(tcx, &source, "$name");
        let found = ReaderCx { tcx }.alias_use_at(caret);
        let found = found.expect("a use of the alias");
        assert_eq!(found.alias, definition_of(tcx, "slot_types::Slot"));
        assert_eq!(found.written, "Slot");
        assert_eq!(found.contexts_around, ["App"]);
        assert_eq!(found.macro_call.as_deref(), Some("outside"));
    });
}

// Property: a name is found also when the body writes it by a path with several parts, or under the
//   name of an import, and the use has the path as written.
#[test]
fn a_use_has_the_path_that_the_body_writes() {
    for path in [
        "super::Slot",
        "crate::slot_types::Slot",
        "Place",
        "::core_slots::Slot",
    ] {
        let items = format!(
            "extern crate self as core_slots;
            pub mod inner {{ use super::Slot as Place; pub fn run() {{ let slot = {path}::Outside; }} }}"
        );
        let source = format!("{MODULE}{items}\n");
        with_resolved_tcx(&source, |tcx| {
            let caret = last_place_of(tcx, &source, path);
            let found = ReaderCx { tcx }.alias_use_at(caret);
            assert_eq!(found.expect(path).written, path);
        });
    }
}

// Concern: a macro of the program can write a whole definition, whose body CGP's macros still
//   rewrite, so its call did not keep the context away.
// Handled: only a call inside the body counts, also in a body that a macro writes.
#[test]
fn a_macro_that_writes_the_function_is_not_named() {
    for (body, macro_call) in [
        ("{ let slot = Slot::Outside; }", None),
        (
            "{ assert!(matches!(slot, Slot::Outside)); }",
            Some("matches"),
        ),
    ] {
        check(
            &format!(
                "macro_rules! running {{ ($run:ident) => {{
                    #[cgp_fn]
                    pub fn $run(&self, slot: &Slot<Self>) {body}
                }} }}
                running!(run);"
            ),
            &["Self"],
            macro_call,
        );
    }
}

// Property: a name with arguments of its own, one in a signature, and one that is no alias are no
//   use.
#[test]
fn any_other_name_is_no_use() {
    for items in [
        "pub fn run() { let slot = Slot::<App>::Outside; }",
        "pub fn run(slot: Slot<App>) {}",
        "pub mod own { pub enum Slot { Outside } } pub fn run() { let slot = own::Slot::Outside; }",
    ] {
        with_last_slot(items, |_, found| assert!(found.is_none(), "{items}"));
    }
}
