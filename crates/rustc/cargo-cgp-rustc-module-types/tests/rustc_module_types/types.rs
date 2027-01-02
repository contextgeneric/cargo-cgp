//! The question of which types the modules declare, answered by the compiler's context.

use cargo_cgp_module_types::{CanListModuleTypes as _, ModuleType};

use crate::rustc_module_types::support::with_items;

/// The type `name`, by the paths of its trait and of its inner item.
fn module_type(name: &str, trait_path: &str, inner_path: &str) -> ModuleType {
    let module_name = trait_path
        .rsplit("::")
        .nth(1)
        .expect("the module in the path");
    ModuleType {
        name: name.to_owned(),
        module_name: module_name.to_owned(),
        trait_path: trait_path.to_owned(),
        inner_path: inner_path.to_owned(),
    }
}

/// Check that the modules of `items` declare exactly the types `expected`, in any order.
fn check(items: &str, expected: &[ModuleType]) {
    with_items(items, |cx| {
        let found = cx.module_types();
        assert_eq!(found.len(), expected.len(), "{found:?}");
        for ty in expected {
            assert!(found.contains(ty), "{ty:?} is not in {found:?}");
        }
    });
}

// Property: each public struct and enum of a module that holds an abstract type is listed, with the
//   paths of the module's trait and of the inner item. The trait's name can come from the
//   attribute or from the module.
#[test]
fn the_public_structs_and_enums_of_a_module_are_listed() {
    let items = "
        #[cgp_module(HasSlotTypes)]
        #[use_type(HasUnitType.Unit)]
        pub mod slot_types {
            use super::HasUnitType;
            pub enum Slot { Inside { unit: Unit }, Outside }
            pub struct Row { pub slot: Slot }
        }
        #[cgp_module]
        #[use_type(HasUnitType.Unit)]
        pub mod transfers {
            use super::HasUnitType;
            pub struct Amount(pub Unit);
        }";
    check(
        items,
        &[
            module_type(
                "Slot",
                "slot_types::HasSlotTypes",
                "slot_types::slot_types_types::Slot",
            ),
            module_type(
                "Row",
                "slot_types::HasSlotTypes",
                "slot_types::slot_types_types::Row",
            ),
            module_type(
                "Amount",
                "transfers::Transfers",
                "transfers::transfers_types::Amount",
            ),
        ],
    );
}

// Property: a type of a module without an inner item of its own is left out: one that holds no
//   abstract type, a private one, and a type alias.
// Concern: a function that returns `impl Trait`, or an `async` one, gives the trait an associated
//   type of the compiler's own, which has no name.
// Handled: only an associated type with a name is read.
#[test]
fn a_type_without_a_public_inner_item_is_left_out() {
    let items = "
        #[cgp_module(HasSlotTypes)]
        #[use_type(HasUnitType.Unit)]
        pub mod slot_types {
            use super::HasUnitType;
            pub struct Marker;
            pub type Units = Vec<Unit>;
            struct Hidden { unit: Unit }
            pub fn first(unit: Unit) -> Unit { let hidden = Hidden { unit }; hidden.unit }
            pub fn numbers() -> impl Iterator<Item = u8> { 0..3 }
            pub async fn wait() {}
        }";
    check(items, &[]);
}

// Property: a type of a generic module is listed, with paths that have no generic arguments, and so
//   is a type with parameters of its own.
#[test]
fn the_paths_of_a_generic_type_have_no_arguments() {
    let items = "
        #[cgp_module]
        #[generics('a, T: 'a, const N: usize)]
        #[use_type(HasUnitType.Unit)]
        pub mod tags {
            use super::HasUnitType;
            pub struct Tag { pub unit: Unit, pub all: &'a [T; N] }
            pub struct Tagged<V> { pub unit: Unit, pub all: &'a [T; N], pub value: V }
        }";
    check(
        items,
        &[
            module_type("Tag", "tags::Tags", "tags::tags_types::Tag"),
            module_type("Tagged", "tags::Tags", "tags::tags_types::Tagged"),
        ],
    );
}

// Concern: the compiler prints a raw name with its `r#`, which no longer name can hold.
// Handled: the inner module is looked up by the name alone.
#[test]
fn a_module_with_a_raw_name_is_read() {
    let items = "
        #[cgp_module(HasSlotTypes)]
        #[use_type(HasUnitType.Unit)]
        pub mod r#type { use super::HasUnitType; pub struct Slot(pub Unit); }";
    with_items(items, |cx| {
        let paths: Vec<String> = cx
            .module_types()
            .into_iter()
            .map(|ty| ty.inner_path)
            .collect();
        assert_eq!(paths, ["r#type::type_types::Slot"]);
    });
}

// Concern: two modules can declare a type of one name, and even a trait of one name.
// Handled: the paths tell them apart, and each trait gets the inner item of its own module.
#[test]
fn types_that_share_a_name_are_told_apart() {
    let module = |outer: &str| {
        format!(
            "pub mod {outer} {{
                use super::HasUnitType;
                use cgp::prelude::*;
                #[cgp_module(HasSlotTypes)]
                #[use_type(HasUnitType.Unit)]
                pub mod slot_types {{
                    use super::HasUnitType;
                    pub struct Slot {{ pub unit: Unit }}
                }}
            }}"
        )
    };
    let expected = ["shop", "mall"].map(|outer| {
        module_type(
            "Slot",
            &format!("{outer}::slot_types::HasSlotTypes"),
            &format!("{outer}::slot_types::slot_types_types::Slot"),
        )
    });
    check(&(module("shop") + &module("mall")), &expected);
}

// Property: a module is known by the definition of its macro. One under a renaming import counts,
//   and so does one that a macro of the program writes.
// Concern: a trait that the program writes itself can have an associated type beside a struct of
//   its name in a module called as the inner one.
// Handled: no macro of CGP wrote the trait, so its type is left out.
#[test]
fn a_module_is_known_by_its_macro() {
    let items = "
        use cgp::prelude::cgp_module as grouped;
        #[grouped(HasFirst)]
        #[use_type(HasUnitType.Unit)]
        pub mod first_types { use super::HasUnitType; pub struct First(pub Unit); }

        macro_rules! passed { ($($item:tt)*) => { $($item)* }; }
        passed! {
            #[cgp_module(HasSecond)]
            #[use_type(HasUnitType.Unit)]
            pub mod second_types { use super::HasUnitType; pub struct Second(pub Unit); }
        }

        pub mod by_hand {
            pub mod by_hand_types { pub struct Third; }
            pub trait HasThird { type Third; }
        }";
    check(
        items,
        &[
            module_type(
                "First",
                "first_types::HasFirst",
                "first_types::first_types_types::First",
            ),
            module_type(
                "Second",
                "second_types::HasSecond",
                "second_types::second_types_types::Second",
            ),
        ],
    );
}
