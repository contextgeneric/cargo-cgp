//! `with_tcx`: what its check sees, and when a call fails.

use cargo_cgp_rustc_testing::with_tcx;
use rustc_data_structures::sync::set_dyn_thread_safe_mode;
use rustc_hir::def::DefKind;
use rustc_middle::ty::TyCtxt;

/// The names of the source's own traits.
fn local_traits(tcx: TyCtxt<'_>) -> Vec<String> {
    tcx.hir_free_items()
        .map(|item| item.owner_id.to_def_id())
        .filter(|&item| tcx.def_kind(item) == DefKind::Trait)
        .map(|item| tcx.item_name(item).to_string())
        .collect()
}

// Property: the check sees the source after `cgp`'s macros expanded it, so the source finds the
// library, its macros, and their dependencies.
#[test]
fn the_check_sees_what_a_macro_of_cgp_generates() {
    with_tcx(
        "use cgp::prelude::*;\n\
         #[cgp_component(Greeter)] pub trait CanGreet { fn greet(&self); }\n",
        |tcx| assert_eq!(local_traits(tcx), ["CanGreet", "Greeter"]),
    );
}

// Property: one process compiles several sources, and each check sees its own alone.
#[test]
fn each_check_sees_its_own_source() {
    with_tcx("pub trait First {}", |tcx| {
        assert_eq!(local_traits(tcx), ["First"]);
    });
    with_tcx("pub trait Second {}", |tcx| {
        assert_eq!(local_traits(tcx), ["Second"]);
    });
}

// Concern: rustc panics when a process asks for another thread mode than it has set, and a test of
// the emitter's registry sets the thread-safe one.
// Handled: a compilation runs on threads, which asks for that mode too.
#[test]
fn a_test_in_the_thread_safe_mode_can_compile() {
    set_dyn_thread_safe_mode(true);
    with_tcx("pub trait First {}", |tcx| {
        assert_eq!(local_traits(tcx), ["First"]);
    });
}

// Concern: a check does not run on a source that has an error, and a test whose check never ran
// would pass.
// Handled: the call panics unless the check ran.
#[test]
#[should_panic(expected = "the source does not compile")]
fn a_source_with_a_type_error_fails_the_test() {
    with_tcx("pub fn size() -> u8 { \"two\" }", |_| {});
}

// Concern: the compiler reaches the end of the analysis in spite of a privacy error, so a check
// could run on a source that does not compile.
// Handled: the check runs only when no error was reported.
#[test]
#[should_panic(expected = "the source does not compile")]
fn a_check_does_not_run_on_a_source_with_a_privacy_error() {
    with_tcx(
        "mod shapes { pub struct Square { side: u8 } }\n\
         pub fn square() -> shapes::Square { shapes::Square { side: 1 } }\n",
        |_| panic!("the check ran"),
    );
}

// Concern: the compiler ends on an error by a panic of its own, which the call catches, so a failed
// assertion of the check could be lost with it.
// Handled: the call catches the panic of a fatal error alone.
#[test]
#[should_panic(expected = "the check failed")]
fn a_failed_check_fails_the_test() {
    with_tcx("pub trait First {}", |_| panic!("the check failed"));
}
