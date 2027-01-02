//! The requirement behind an entry of a check, and behind one that lists a provider.

use cargo_cgp_rustc_check_anchors::{
    CheckEntry, ProviderCheck, check_entry_obligation, provider_entry_obligation,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_check_anchors::support::{entry, starts, with_program};

/// `App` has a check of each component, and one of a provider for two components at one place.
const CHECKS: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Waver)]
    pub trait CanWave { fn wave(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    pub struct Greets;
    pub struct Shows;
    pub struct App;
    check_components! { App { GreeterComponent, ShowerComponent: [u8, (u8, u16)] } }
    check_components! {
        #[check_trait(CheckGreets)]
        #[check_providers(Greets)]
        App { GreeterComponent, WaverComponent }
    }
    check_components! {
        #[check_trait(CheckShows)]
        #[check_providers(Shows)]
        App { ShowerComponent: [u8, u16] }
    }
";

// Property: a check's entry stands for the consumer trait of its component on the context, with the
//   parameters that the entry lists. No other place is an entry.
#[test]
fn an_entry_stands_for_its_consumer_trait() {
    with_program(CHECKS, |program| {
        let tcx = program.cx.tcx;
        for (text, expected) in [
            ("GreeterComponent", "App: CanGreet"),
            ("ShowerComponent, u8", "App: CanShow<u8>"),
            ("ShowerComponent, (u8, u16)", "App: CanShow<(u8, u16)>"),
        ] {
            let caret = entry(tcx, "__CheckApp", text);
            let found = program.read::<CheckEntry>(caret, &[]);
            assert_eq!(starts(&found), [expected], "`{text}`");
            let required = check_entry_obligation(tcx, caret).expect("a requirement");
            assert_eq!(with_forced_trimmed_paths!(required.to_string()), expected);
        }
        let beside = program.place("pub struct App;");
        assert_eq!(program.read::<CheckEntry>(beside, &[]), None);
        assert_eq!(check_entry_obligation(tcx, beside), None);
        // The entry of a provider is the other anchor's.
        let listed = program.place("check_providers(Greets)");
        assert_eq!(program.read::<CheckEntry>(listed, &[]), None);
    });
}

// Property: an entry that lists a provider stands for the provider trait, with that provider. Where
//   two entries share a place, the component that the message names decides. One of them stands in
//   when the message names neither.
#[test]
fn an_entry_of_a_provider_starts_at_the_provider() {
    with_program(CHECKS, |program| {
        let [caret, other] = ["GreeterComponent", "WaverComponent"]
            .map(|component| entry(program.cx.tcx, "CheckGreets", component));
        assert_eq!(caret, other, "both entries are at one place");
        for (component, expected) in [
            ("GreeterComponent", "Greets: Greeter<App>"),
            ("WaverComponent", "Greets: Waver<App>"),
        ] {
            let message = format!(
                "the trait bound `Greets: IsProviderFor<{component}, App>` is not satisfied"
            );
            let found = program.read_message::<ProviderCheck>(&[caret], &[], Some(&message));
            assert_eq!(starts(&found), [expected], "{component}");
        }
        let other =
            "the trait bound `Greets: IsProviderFor<ShowerComponent, App>` is not satisfied";
        for message in [None, Some(other)] {
            let found = program.read_message::<ProviderCheck>(&[caret], &[], message);
            assert_eq!(starts(&found).len(), 1, "one entry stands in: {message:?}");
        }
        let of_context = entry(program.cx.tcx, "__CheckApp", "GreeterComponent");
        assert_eq!(program.read::<ProviderCheck>(of_context, &[]), None);
    });
}

// Property: of the entries of a provider at one place, the one whose whole bound the message names
//   gives the obligation, with the context that it is for. A bound that no entry there has gives
//   nothing (the postcondition of `provider_entry_obligation`).
// Concern: two parameters of one component are two entries at one place, and the name of the
//   component does not tell them apart.
// Handled: the bound holds the parameter.
#[test]
fn the_whole_bound_chooses_the_entry_of_a_provider() {
    with_program(CHECKS, |program| {
        let tcx = program.cx.tcx;
        let greets = entry(tcx, "CheckGreets", "GreeterComponent");
        let [shows, other] = ["u8", "u16"].map(|param| entry(tcx, "CheckShows", param));
        assert_eq!(shows, other, "both entries are at one place");
        let of_context = entry(tcx, "__CheckApp", "GreeterComponent");
        for (caret, provider, key, expected) in [
            (
                greets,
                "Greets",
                "GreeterComponent, App",
                Some("Greeter<App>"),
            ),
            (greets, "Greets", "WaverComponent, App", Some("Waver<App>")),
            (
                shows,
                "Shows",
                "ShowerComponent, App, u8",
                Some("Shower<App, u8>"),
            ),
            (
                shows,
                "Shows",
                "ShowerComponent, App, u16",
                Some("Shower<App, u16>"),
            ),
            (shows, "Shows", "ShowerComponent, App, u32", None),
            (shows, "Shows", "ShowerComponent, App", None),
            (shows, "Greets", "GreeterComponent, App", None),
            (of_context, "Greets", "GreeterComponent, App", None),
        ] {
            let requirement = format!("{provider}: IsProviderFor<{key}>");
            let found = with_forced_trimmed_paths!({
                let found = provider_entry_obligation(tcx, caret, &requirement);
                found.map(|(obligation, context)| (obligation.to_string(), context.to_string()))
            });
            let expected = expected.map(|bound| (format!("{provider}: {bound}"), "App".to_owned()));
            assert_eq!(found, expected, "{requirement}");
        }
    });
}
