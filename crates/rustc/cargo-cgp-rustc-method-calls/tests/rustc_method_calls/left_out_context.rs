//! Which method calls leave out the context that a provider's function takes.

use cargo_cgp_rustc_method_calls::{
    CanFindLeftOutContext as _, CountArguments, LeftOutContextFinderComponent,
};
use cargo_cgp_rustc_testing::{definition_of, last_place_of, with_resolved_tcx};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

/// A context over the compiler alone.
#[derive(HasField)]
struct ReaderCx<'tcx> {
    tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        LeftOutContextFinderComponent: CountArguments,
    }
}

/// Two components, one of a method without a receiver, a trait of the program's own that has the
/// name of a provider trait, and a call of each kind.
const SHOP: &str = "use cgp::prelude::*;
    pub mod parts {
        use cgp::prelude::*;
        #[cgp_component(Adder)]
        pub trait CanAdd { fn add_to(&self, more: u32) -> u32; }
        #[cgp_component(Namer)]
        pub trait CanName { fn label() -> u32; }
        pub struct AddOne;
        pub struct App;
    }
    pub mod own { pub trait Adder { fn add_to() -> u32; } }
    use parts::{AddOne, App};
    pub fn of_context(app: &App) -> u32 { app.add_to(1) }
    pub fn of_provider(app: &App) -> u32 { AddOne.add_to(app, 2) }
    pub fn in_a_chain(text: &str) -> u32 { text.trim().add_to(3).max(4) }
    pub fn without_receiver(app: &App) -> u32 { app.label() }
    #[cgp_impl(new AddTwice)]
    impl parts::Adder {
        fn add_to(&self, more: u32) -> u32 { self.more().add_to(7) + more }
    }";

// Property: `leaves_out_context` holds for a function of a provider trait and a call that gives
//   fewer arguments than it takes, by the method's name, also in a chain and on the context of a
//   `#[cgp_impl]`. It holds for no other trait, and at no other place.
// Concern: the consumer trait's method has the same place as the provider trait's function, and a
//   trait of the program can have the provider trait's name.
// Handled: the name and the place together tell the trait, and it has to be a provider trait.
#[test]
fn a_call_leaves_the_context_out_by_its_arguments() {
    with_resolved_tcx(SHOP, |tcx| {
        let cx = ReaderCx { tcx };
        let place = |function| tcx.def_span(definition_of(tcx, function));
        let of_adder = place("parts::Adder::add_to");
        let of_namer = place("parts::Namer::label");
        for (call, trait_path, function, expected) in [
            ("add_to(1)", "Adder", of_adder, true),
            ("add_to(1)", "parts::Adder", of_adder, true),
            ("add_to(app, 2)", "Adder", of_adder, false),
            ("add_to(3)", "Adder", of_adder, true),
            ("add_to(7)", "Adder", of_adder, true),
            // The function takes no context, so nothing is left out.
            ("label()", "Namer", of_namer, false),
            // The consumer trait, another trait of the name, and the function of another trait.
            ("add_to(1)", "CanAdd", of_adder, false),
            (
                "add_to(1)",
                "own::Adder",
                place("own::Adder::add_to"),
                false,
            ),
            ("add_to(1)", "Adder", of_namer, false),
        ] {
            let name = call.split('(').next().expect("a name");
            let start = last_place_of(tcx, SHOP, call);
            let end = u32::try_from(name.len()).expect("a short name");
            let caret = start.with_hi(start.lo() + rustc_span::BytePos(end));
            let found = cx.leaves_out_context(caret, trait_path, function);
            assert_eq!(found, expected, "`{call}` by `{trait_path}`");
        }
        let no_call = last_place_of(tcx, SHOP, "of_provider");
        assert!(!cx.leaves_out_context(no_call, "Adder", of_adder));
    });
}
