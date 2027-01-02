//! The guards of the walk over a program that the compiler collected. The tests of `cargo-cgp-walk`
//! hold the rules of the walk one by one.

use cargo_cgp_walk::WalkEnd;
use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};

use crate::rustc_context::walked::walk;

/// `App` shows each type by an entry of its own. A `Loop` needs itself again, a `Grow` needs a
/// larger type, a `Named` needs a field that `App` lacks, and a `Lent` needs itself with another
/// lifetime.
const LOOPS: &str = "\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    #[cgp_auto_getter]\n\
    pub trait HasName { fn name(&self) -> &str; }\n\
    pub struct Loop;\n\
    pub struct Grow<T>(pub T);\n\
    pub struct Named;\n\
    pub struct Lent<'a>(pub &'a u8);\n\
    #[cgp_impl(new ShowLoop)]\n\
    #[uses(CanShow<Loop>)]\n\
    impl Shower<Loop> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowGrow)]\n\
    #[uses(CanShow<Grow<Grow<T>>>)]\n\
    impl<T> Shower<Grow<T>> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowNamed)]\n\
    #[uses(HasName)]\n\
    impl Shower<Named> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowLent)]\n\
    #[uses(CanShow<Lent<'static>>)]\n\
    impl<'a> Shower<Lent<'a>> { fn show(&self) {} }\n\
    #[derive(HasField)]\n\
    pub struct App {}\n\
    delegate_components! {\n\
        App {\n\
            open ShowerComponent;\n\
            @ShowerComponent.Loop: ShowLoop,\n\
            @ShowerComponent.<T> Grow<T>: ShowGrow,\n\
            @ShowerComponent.Named: ShowNamed,\n\
            @ShowerComponent.<'a> Lent<'a>: ShowLent,\n\
        }\n\
    }";

/// The step in which `provider` shows `shown` by requiring that `App` shows `required`.
fn step(provider: &str, shown: &str, required: &str) -> OverflowStep {
    OverflowStep {
        provider: provider.to_owned(),
        provider_trait: format!("Shower<{shown}>"),
        context: "App".to_owned(),
        requires: format!("CanShow<{required}>"),
        required_of: "App".to_owned(),
    }
}

/// The cut of a lookup that `provider` closes on `shown`.
fn cycle(provider: &str, shown: &str) -> WiringOverflow {
    WiringOverflow::Cycle {
        closing: Some(step(provider, shown, shown)),
    }
}

/// The cut of a lookup that grows, and whose first other requirement is `CanShow<next>`, which
/// `provider` has for `CanShow<shown>`.
fn growing(provider: &str, shown: &str, next: &str) -> WiringOverflow {
    WiringOverflow::Growing {
        larger: Some(format!("CanShow<{next}>")),
        growing: Some(step(provider, shown, next)),
    }
}

// Property: a walk that either guard cuts finds no cause on that branch, says why it was cut, is
//   marked as cut short, and is not kept.
#[test]
fn a_cut_walk_is_marked_and_not_kept() {
    let cases = [
        ("App, Loop", cycle("ShowLoop", "Loop")),
        (
            "App, Grow<u8>",
            growing("ShowGrow", "Grow<u8>", "Grow<Grow<u8>>"),
        ),
        ("App, Lent<'static>", cycle("ShowLent", "Lent<'_>")),
    ];
    for (types, cut) in cases {
        let walked = walk(LOOPS, "CanShow", types);
        assert_eq!(walked.end, WalkEnd::Cut(cut), "{types}");
        assert_eq!(walked.paths, Vec::<Vec<String>>::new(), "{types}");
        assert!(!walked.cached, "{types}: {walked:?}");
    }
}

// Property: a walk without a cut is complete, and it is kept.
#[test]
fn a_walk_to_its_causes_is_kept() {
    let walked = walk(LOOPS, "CanShow", "App, Named");
    let path = [
        "CanShow<Named> for `App`",
        "PathCons<ShowerComponent, Nil>",
        "ShowNamed",
        "HasName of `App`",
        "missing field `name` on `App`",
    ];
    assert_eq!(walked.paths, [path]);
    assert_eq!(walked.end, WalkEnd::Complete);
    assert!(walked.cached, "{walked:?}");
}
