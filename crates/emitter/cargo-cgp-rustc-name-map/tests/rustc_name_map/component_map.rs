//! Which components a program has, and the names that each gets.

use std::collections::HashMap;

use cargo_cgp_rewrite::ComponentTraitNames;
use cargo_cgp_rustc_name_map::{build_component_name_map, build_name_map_from_tls};
use cargo_cgp_rustc_testing::with_tcx;

/// The names that the program `items` gives each of `keys`, which are whole paths.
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
//   number of its type parameters, among which no lifetime counts. The key of a `#[cgp_type]`
//   stands in the private module that the macro writes around it.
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
                "__has_color_type::ColorTypeProviderComponent"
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
// Handled: a key stands under its whole path, and its traits are named with their module, so two
//   provider traits of one name differ too.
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
            names("shop::CanSell", "shop::Greeter", 0),
            names("home::CanVisit", "home::Greeter", 0),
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

// Concern: a program's own trait can have `IsProviderFor` of a component's marker as its
//   supertrait, and the two traits come from a hash map, whose order differs between two of them.
// Handled: the provider trait of `#[cgp_component]` names the marker, wherever the other stands.
#[test]
fn a_provider_trait_comes_before_another_trait_over_its_marker() {
    let component = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }
    ";
    let own = "
        pub trait Audited<Context, T>:
            cgp::core::component::IsProviderFor<GreeterComponent, Context, T> {}
    ";
    for items in [format!("{component}{own}"), format!("{own}{component}")] {
        for _ in 0..8 {
            assert_eq!(
                names_of(&items, &["GreeterComponent"]),
                [names("CanGreet", "Greeter", 0)],
                "{items}",
            );
        }
    }
}

// Property: of two traits over a marker without a provider trait, the same one names it each time.
#[test]
fn traits_over_a_marker_alone_give_one_name() {
    let items = "
        pub struct LoneComponent;
        pub trait First<Context>: cgp::core::component::IsProviderFor<LoneComponent, Context> {}
        pub trait Second<Context>: cgp::core::component::IsProviderFor<LoneComponent, Context> {}
    ";
    let first = names_of(items, &["LoneComponent"]);
    assert!(first[0].is_some());
    for _ in 0..8 {
        assert_eq!(names_of(items, &["LoneComponent"]), first);
    }
}

// Property: on a thread where no compiler runs, the list is empty.
#[test]
fn no_compiler_gives_no_names() {
    assert!(build_name_map_from_tls().is_empty());
}
