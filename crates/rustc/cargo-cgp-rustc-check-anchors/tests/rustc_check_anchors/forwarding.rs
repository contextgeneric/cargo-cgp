//! The requirement behind an entry that forwards a component to a table.

use cargo_cgp_rustc_check_anchors::ForwardingEntry;

use crate::rustc_check_anchors::support::{starts, with_program};

/// Entries that forward to a table with one entry, of a context, of a generic one, and of a
/// component with a parameter.
const TABLES: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Waver)]
    pub trait CanWave { fn wave(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_impl(new Greets)]
    impl Greeter { fn greet(&self) {} }
    pub struct App;
    pub struct Held<T>(pub T);
    delegate_components! { new Table { GreeterComponent: Greets } }
    delegate_components! {
        App { GreeterComponent -> Table, WaverComponent-> Table, ShowerComponent ->Table }
    }
    delegate_components! { <T> Held<T> { WaverComponent ->  Table } }
";

// Property: the entry whose table lacks the component stands for the consumer trait of the
//   component on the context. An entry that works gives nothing, and neither does one of a generic
//   context or of a component with a parameter.
#[test]
fn a_forwarding_entry_stands_for_its_consumer_trait() {
    with_program(TABLES, |program| {
        for (text, expected) in [
            ("WaverComponent-> Table", &["App: CanWave"][..]),
            ("GreeterComponent -> Table", &[]),
            ("ShowerComponent ->Table", &[]),
            ("WaverComponent ->  Table", &[]),
            ("new Table", &[]),
        ] {
            let found = program.read::<ForwardingEntry>(program.place(text), &[]);
            assert_eq!(starts(&found), expected, "`{text}`");
        }
    });
}
