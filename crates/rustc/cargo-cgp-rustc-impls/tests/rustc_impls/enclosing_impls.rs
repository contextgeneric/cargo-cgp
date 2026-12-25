//! The finding of the impl around a definition.

use cargo_cgp_rustc_impls::enclosing_trait_impl;

use crate::rustc_impls::support::{impl_of, with_subject};

// Property: a body has the trait impl around it, through a function, a closure, and an `async` body
//   inside. A body in an inherent impl or outside of any impl has none.
#[test]
fn a_body_has_the_trait_impl_around_it() {
    let items = "
        pub trait Go { fn go(&self); fn wait(&self) -> impl Future<Output = u8>; }
        impl Go for App {
            fn go(&self) { fn inner() { let _closure = || 1_u8; } inner() }
            async fn wait(&self) -> u8 { 1 }
        }
        pub struct App;
        impl App { pub fn own(&self) {} }
        pub fn free() {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let of_go = impl_of(cx, "Go", "App");
        let mut inside = 0;
        for owner in cx.tcx.hir_body_owners() {
            let owner = owner.to_def_id();
            let path = cx.tcx.def_path_str(owner);
            let outside = path.ends_with("own") || path.ends_with("free");
            let expected = (!outside).then_some(of_go);
            assert_eq!(enclosing_trait_impl(cx.tcx, owner), expected, "`{path}`");
            inside += usize::from(!outside);
        }
        // `go`, `inner`, its closure, `wait`, and the body of `wait`.
        assert_eq!(inside, 5);
    });
}
