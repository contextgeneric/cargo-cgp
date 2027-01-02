//! What the compiler's context answers about a bound over a lifetime.

use cargo_cgp_facts::{
    CanReadBoundParts as _, CanReadImplObligations as _, CanReadProviderContext as _,
    CanReadTraitRef as _,
};
use rustc_middle::ty::TypeVisitableExt as _;

use crate::rustc_solver::support::{clause, trait_named, with_subject};

// Property: the postcondition of `trait_ref_of`, for the type that a requirement is on and for the
//   context that it asks a provider to serve. Both equal those of a requirement for one lifetime.
#[test]
fn a_bound_over_every_lifetime_leaves_the_lifetime_out() {
    let items = "pub struct View<'a>(pub &'a str);\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 pub struct Plain;\n\
                 pub trait IsShown {}\n\
                 impl<P> IsShown for (P,)\n\
                 where P: for<'a> Greeter<View<'a>>, for<'a> View<'a>: CanGreet {}\n\
                 pub trait IsOnce {}\n\
                 impl<'a, P> IsOnce for (P,)\n\
                 where P: Greeter<View<'a>>, View<'a>: CanGreet {}";
    with_subject(items, "Subject = (Plain,)", |cx, tuple, _| {
        let [every, once] = ["IsShown", "IsOnce"].map(|shown| {
            let bounds = cx.impl_obligations(clause(cx, shown, &[tuple]));
            let bounds = bounds.expect("an impl");
            let bound_of = |name| {
                let named = trait_named(cx.tcx, name);
                let bound = bounds.iter().find(|bound| bound.def_id() == named);
                cx.trait_ref_of(*bound.expect("a bound of the trait"))
            };
            let context = cx.provider_context(bound_of("Greeter")).expect("a context");
            assert!(!context.has_escaping_bound_vars(), "`{shown}`: {context}");
            let owner = cx.bound_parts(bound_of("CanGreet")).owner;
            assert!(!owner.has_escaping_bound_vars(), "`{shown}`: {owner}");
            (context, owner)
        });
        assert_eq!(every, once);
    });
}
