//! The traits that a method call means, over the wiring of a program.

use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_method_traits::traits_meant;
use cargo_cgp_rustc_testing::{place_of, with_resolved_tcx};

/// Components with a method `greet` or `show`, one of them without an import where it is called,
/// and three contexts that wire some of them in different ways.
const PROGRAM: &str = "use cgp::prelude::*;
    pub mod apart {
        #[cgp::prelude::cgp_component(FarGreeter)]
        pub trait CanGreetFar { fn greet(&self); }
    }
    #[cgp_component(BellGreeter)]
    pub trait CanGreetByBell { fn greet(&self); }
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(WideShower)]
    pub trait CanShowWide<T> { fn show(&self, value: T, width: u8); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: T); }
    #[cgp_fn(PrintIt)]
    #[uses(CanGreet)]
    pub fn show(&self, value: u16) { let _ = value; }
    pub struct Provides;
    pub struct Direct;
    delegate_components! { Direct { GreeterComponent: Provides, WideShowerComponent: Provides } }
    pub struct Opened;
    delegate_components! { Opened { open ShowerComponent; @ShowerComponent.u8: Provides } }
    cgp_namespace! { new Names { BellGreeterComponent: Provides } }
    pub struct Joined;
    delegate_components! { Joined { namespace Names; } }
    pub fn calls(value: &Direct) {
        value.greet();
        value.show(1);
        value.show(1, 2);
        value.show(1, 2, 3);
    }
    ";

// Property: a call means only traits in scope. Those whose method takes as many arguments come
//   first, and of them those that the context wires: by an entry of its own, by one that opens the
//   component, or by one of a namespace that it joins. A blanket trait needs no wiring. Where none
//   fits or none is wired, that question leaves all.
#[test]
fn a_call_means_the_trait_that_it_fits_and_the_context_wires() {
    with_resolved_tcx(PROGRAM, |tcx| {
        let meant = |call: &str, context: &str| -> Vec<String> {
            let place = place_of(tcx, PROGRAM, call);
            let calls = method_calls_at(tcx, &[place]);
            let [call] = &calls[..] else {
                panic!("one call at `{call}`");
            };
            let mut items = tcx.hir_crate_items(()).definitions();
            let context = items
                .find(|&did| {
                    tcx.opt_item_name(did.to_def_id())
                        .is_some_and(|it| it.as_str() == context)
                })
                .expect("a context of the program");
            let context = tcx.type_of(context).instantiate_identity().skip_norm_wip();
            traits_meant(tcx, call, context)
                .into_iter()
                .map(|(trait_did, _, _)| tcx.item_name(trait_did).to_string())
                .collect()
        };
        for (call, context, expected) in [
            ("value.greet()", "Direct", &["CanGreet"][..]),
            ("value.greet()", "Joined", &["CanGreetByBell"]),
            ("value.greet()", "Opened", &["CanGreetByBell", "CanGreet"]),
            ("value.show(1)", "Opened", &["CanShow", "PrintIt"]),
            ("value.show(1)", "Direct", &["PrintIt"]),
            ("value.show(1, 2)", "Opened", &["CanShowWide"]),
            ("value.show(1, 2, 3)", "Direct", &["CanShowWide", "PrintIt"]),
        ] {
            assert_eq!(meant(call, context), expected, "`{call}` on `{context}`");
        }
    });
}
