//! The recognizing of a trait that `#[cgp_auto_dispatch]` implements.

use cargo_cgp_rustc_dispatch_walks::is_auto_dispatch_trait;

use crate::rustc_dispatch_walks::support::{trait_named, with_subject};

// Property: a trait is dispatched by `#[cgp_auto_dispatch]` exactly when an impl for a parameter
//   asks for a walk. Neither trait of a component is, although `#[derive_dispatch]` gives it a
//   walk, and neither is a walk or a trait with another impl for every type.
#[test]
fn only_a_trait_with_an_impl_over_a_walk_is_dispatched() {
    let items = "#[cgp_auto_dispatch]\n\
                 pub trait HasArea { fn area(&self) -> f64; }\n\
                 #[cgp_component(Encoder)]\n\
                 #[derive_dispatch]\n\
                 pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T) -> String; }\n\
                 pub trait IsMarked {}\n\
                 impl<T: HasArea> IsMarked for T {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("HasArea", true),
            ("__CgpDispatchWalk__HasArea__area", false),
            ("CanEncode", false),
            ("Encoder", false),
            ("IsMarked", false),
            ("Clone", false),
        ] {
            let found = is_auto_dispatch_trait(cx.tcx, trait_named(cx.tcx, name));
            assert_eq!(found, expected, "`{name}`");
        }
    });
}
