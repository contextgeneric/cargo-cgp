//! Which components a program has, and the names that each gets.

use std::collections::HashMap;

use cargo_cgp_rewrite::ComponentTraitNames;
use cargo_cgp_rustc_name_map::{build_component_name_map, build_name_map_from_tls};
use cargo_cgp_rustc_testing::with_tcx;

/// The names that the program `items` gives the keys in its own modules, by the end of their paths.
fn names_of(items: &str, keys: &[&str]) -> Vec<Option<(String, String, usize)>> {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    let mut found = Vec::new();
    with_tcx(&source, |tcx| {
        let names: HashMap<String, ComponentTraitNames> = build_component_name_map(tcx);
        found = keys
            .iter()
            .map(|&key| {
                let names = names.get(key)?;
                Some((names.consumer.clone(), names.provider.clone(), names.params))
            })
            .collect();
    });
    found
}

/// The names of one component.
fn names(consumer: &str, provider: &str, params: usize) -> Option<(String, String, usize)> {
    Some((consumer.to_owned(), provider.to_owned(), params))
}

// Property: a key is listed under its path with its consumer trait, its provider trait, and the
//   number of its type parameters, among which no lifetime counts.
#[test]
fn a_component_is_listed_by_the_path_of_its_key() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }
        #[cgp_component(Reader)]
        pub trait CanRead<'a, Source, Target> { fn read(&self, from: &'a Source) -> Target; }
        #[cgp_type]
        pub trait HasColorType { type Color; }
    ";
    assert_eq!(
        names_of(
            items,
            &[
                "GreeterComponent",
                "ReaderComponent",
                "ColorTypeProviderComponent"
            ]
        ),
        [
            names("CanGreet", "Greeter", 0),
            names("CanRead", "Reader", 2),
            names("HasColorType", "ColorTypeProvider", 0),
        ]
    );
}

// Concern: two modules can each have a component of one name, and a list by the bare names would
//   give both the traits of one.
// Handled: a key stands under its whole path.
#[test]
fn two_components_of_one_name_are_kept_apart() {
    let items = "
        pub mod shop {
            use cgp::prelude::*;
            #[cgp_component(Greeter)]
            pub trait CanSell { fn sell(&self); }
        }
        pub mod home {
            use cgp::prelude::*;
            #[cgp_component(Greeter)]
            pub trait CanVisit { fn visit(&self); }
        }
    ";
    assert_eq!(
        names_of(
            items,
            &[
                "shop::GreeterComponent",
                "home::GreeterComponent",
                "GreeterComponent"
            ]
        ),
        [
            names("CanSell", "Greeter", 0),
            names("CanVisit", "Greeter", 0),
            None
        ]
    );
}

// Property: a provider trait without a consumer trait stands for both, and a trait that only shares
//   its name with CGP's `IsProviderFor` makes no component.
#[test]
fn a_trait_counts_by_the_supertrait_of_cgp() {
    let items = "
        pub struct LoneComponent;
        pub trait Lone<Context>: cgp::core::component::IsProviderFor<LoneComponent, Context> {}
        pub mod own {
            pub trait IsProviderFor<Component, Context> {}
            pub struct OtherComponent;
            pub trait Other<Context>: IsProviderFor<OtherComponent, Context> {}
        }
    ";
    assert_eq!(
        names_of(items, &["LoneComponent", "own::OtherComponent"]),
        [names("Lone", "Lone", 0), None]
    );
}

// Property: on a thread where no compiler runs, the list is empty.
#[test]
fn no_compiler_gives_no_names() {
    assert!(build_name_map_from_tls().is_empty());
}
