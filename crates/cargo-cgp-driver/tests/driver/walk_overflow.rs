//! The step that a cut walk names as the one to change.

use cargo_cgp_driver::resolve::walk::{growing_lookup, provider_step};
use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::with_subject;
use crate::driver::walked::{clause, tuple_of};

/// `ShowAll` and `Wrap` are providers of `Shower`, whose trait takes a lifetime ahead of its
/// context.
const SHOP: &str = "\
    use cgp::core::component::RedirectLookup;\n\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<'a, T> { fn show(&self, value: &'a T); }\n\
    #[cgp_component(Greeter)]\n\
    pub trait CanGreet { fn greet(&self); }\n\
    pub struct ShowAll;\n\
    pub struct Wrap;\n\
    pub struct App;\n\
    pub type Route = Path!(@shop.ShowerComponent);";

/// An obligation: its trait, and its types.
type Bound<'a> = (&'a str, &'a str);

/// The step of `ShowAll`, which shows a `u8` on `App` by requiring what the arguments say.
fn step(requires: &str, required_of: &str) -> OverflowStep {
    OverflowStep {
        provider: "ShowAll".to_owned(),
        provider_trait: "Shower<'_, u8>".to_owned(),
        context: "App".to_owned(),
        requires: requires.to_owned(),
        required_of: required_of.to_owned(),
    }
}

/// Check the step that `chain`, an obligation with the one below it and the one below that, names.
/// The first can be missing.
fn check_step(chain: [Bound<'_>; 3], expected: Option<OverflowStep>) {
    let types = chain.map(|(_, types)| tuple_of(types)).join(", ");
    with_subject(SHOP, &format!("Subject = ({types})"), |cx, tuple, _| {
        let nodes: Vec<_> = std::iter::zip(chain, tuple.tuple_fields())
            .map(|((name, _), types)| {
                (!name.is_empty()).then(|| clause(cx, name, types.tuple_fields()))
            })
            .collect();
        let parent = nodes[1].expect("a parent").skip_binder().trait_ref;
        let required = nodes[2].expect("a requirement");
        let found = with_forced_trimmed_paths!(provider_step(cx.tcx, nodes[0], parent, required));
        assert_eq!(found, expected, "{chain:?}");
    });
}

// Property: the step is that of a provider which an entry chose, on the context or along a path.
#[test]
fn the_step_is_of_a_provider_that_an_entry_chose() {
    let parent = ("Shower", "ShowAll, App, u8");
    let required = ("CanShow", "App, u16");
    let on_app = Some(step("CanShow<'_, u16>", "App"));
    let routing = ("Shower", "App, App, u8");
    check_step([routing, parent, required], on_app.clone());
    let redirect = ("Shower", "RedirectLookup<App, Route>, App, u8");
    check_step([redirect, parent, required], on_app);
    let on_other = Some(step("CanGreet", "Vec<App>"));
    check_step([routing, parent, ("CanGreet", "Vec<App>")], on_other);
}

// Property: no step is named for a provider inside another one, for the context's own routing,
//   below another trait, without an obligation above, or for a trait that no provider implements.
#[test]
fn a_provider_that_no_entry_chose_is_not_named() {
    let parent = ("Shower", "ShowAll, App, u8");
    let required = ("CanShow", "App, u16");
    let routing = ("Shower", "App, App, u8");
    check_step([("Shower", "Wrap, App, u8"), parent, required], None);
    check_step([("Greeter", "App, App"), parent, required], None);
    check_step([("", ""), parent, required], None);
    check_step([routing, routing, required], None);
    check_step([routing, ("CanShow", "App, u8"), required], None);
}

/// Check the lookup that grows along `chain`.
fn check_growing(chain: &[Bound<'_>], larger: Option<&str>, growing: Option<OverflowStep>) {
    let types: Vec<_> = chain.iter().map(|(_, types)| tuple_of(types)).collect();
    let subject = format!("Subject = {}", tuple_of(&types.join(", ")));
    with_subject(SHOP, &subject, |cx, tuple, _| {
        let nodes: Vec<_> = std::iter::zip(chain, tuple.tuple_fields())
            .map(|((name, _), types)| clause(cx, name, types.tuple_fields()))
            .collect();
        let found = with_forced_trimmed_paths!(growing_lookup(cx.tcx, &nodes));
        let expected = WiringOverflow::Growing {
            larger: larger.map(str::to_owned),
            growing,
        };
        assert_eq!(found, expected, "{chain:?}");
    });
}

// Property: a lookup that grows is named by the first obligation that a later one repeats for the
//   same trait with other types, in the words of that later one: the trait with its arguments, or
//   the type when that is what differs. Of several later ones, the first counts. The step is that
//   of the provider just above it.
#[test]
fn a_growing_lookup_is_named_by_its_first_repeat() {
    let shown = ("CanShow", "App, u8");
    let routing = ("Shower", "App, App, u8");
    let provider = ("Shower", "ShowAll, App, u8");
    let next = ("CanShow", "App, u16");
    let larger = Some("CanShow<'_, u16>");
    let named = Some(step("CanShow<'_, u16>", "App"));
    check_growing(&[shown, routing, provider, next], larger, named);
    let on_vec = ("CanShow", "Vec<App>, u8");
    let named = Some(step("CanShow<'_, u8>", "Vec<App>"));
    check_growing(&[shown, routing, provider, on_vec], Some("Vec<App>"), named);
    check_growing(&[shown, next], larger, None);
    let greeted = ("CanGreet", "App");
    let on_other = ("CanGreet", "Vec<App>");
    check_growing(&[shown, greeted, on_other, next], larger, None);
    check_growing(&[shown, next, ("CanShow", "App, u32")], larger, None);
    check_growing(&[shown, ("CanGreet", "App"), shown], None, None);
    check_growing(&[], None, None);
}
