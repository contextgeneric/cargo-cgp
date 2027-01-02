//! The context that a call is made on, and the contexts at a place.

use cargo_cgp_rustc_call_seeds::{contexts_at_spans, receiver_context};

use crate::rustc_call_seeds::support::{call_of, shown, with_program};

/// A context, a generic one, and calls on them and on other values.
const CALLS: &str = "
    pub struct App;
    pub struct Held<T>(pub T);
    pub trait Runs { fn run_a(&self) {} fn run_b(&self) {} fn run_c(&self) {} fn run_d(&self) {}
        fn run_e(&self) {} fn run_f(&self) {} }
    impl<T> Runs for T {}
    pub fn make() -> App { App }
    impl<T> Held<T> { pub fn own(&self) { self.run_f() } }
    pub fn all<T>(app: &App, held: &&Held<u8>, count: u8, given: impl Fn() -> App, open: Held<T>) {
        app.run_a();
        held.run_b();
        count.run_c();
        given().run_d();
        open.run_e();
    }
";

// Property: the context is the struct below the references. A value of no struct has none, and
//   neither has one whose type only type checking knows, or holds a type parameter, also the one
//   of a generic impl around the call.
#[test]
fn a_context_is_the_struct_that_a_method_is_called_on() {
    with_program(CALLS, |tcx| {
        for (method, expected) in [
            ("run_a", Some("App")),
            ("run_b", Some("Held<u8>")),
            ("run_c", None),
            ("run_d", None),
            ("run_e", None),
            ("run_f", None),
        ] {
            let (receiver, _) = call_of(tcx, method);
            let found = receiver_context(tcx, receiver).map(shown);
            assert_eq!(found.as_deref(), expected, "`{method}`");
        }
    });
}

// Property: the contexts at a place are those of every expression there, the innermost first.
#[test]
fn the_innermost_context_at_a_place_comes_first() {
    let items = "
        pub struct App;
        pub struct Held<T>(pub T);
        pub fn show(_held: Held<App>) {}
        pub fn all(app: App) { show(Held(app)) }
    ";
    with_program(items, |tcx| {
        let place = crate::rustc_call_seeds::support::argument_of(tcx, "show");
        let found: Vec<_> = contexts_at_spans(tcx, &[place])
            .into_iter()
            .map(shown)
            .collect();
        assert_eq!(found, ["App", "Held<App>"]);
    });
}
