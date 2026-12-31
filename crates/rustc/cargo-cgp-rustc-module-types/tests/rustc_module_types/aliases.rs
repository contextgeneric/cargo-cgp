//! The question of whether an item is the alias of a module's type, answered by the compiler's
//! context.

use cargo_cgp_module_types::{CanReadModuleAlias as _, ModuleAlias};
use cargo_cgp_rustc_testing::definition_of;

use crate::rustc_module_types::support::with_items;

/// Check what each item, given by its path, is the alias of: a name with the number of parameters
/// after the context, or nothing.
fn check(items: &str, expected: &[(&str, Option<(&str, usize)>)]) {
    with_items(items, |cx| {
        for &(path, alias) in expected {
            let alias = alias.map(|(name, params_after_context)| ModuleAlias {
                name: name.to_owned(),
                params_after_context,
            });
            let found = cx.module_alias(definition_of(cx.tcx, path));
            assert_eq!(found, alias, "{path}");
        }
    });
}

// Property: the alias of a module's type is recognized, for a public type, a private one, and a
//   type alias of the module. No other item of the module is one: the inner item, the trait, and a
//   type that holds no abstract type.
#[test]
fn each_type_that_takes_the_context_has_an_alias() {
    let items = "
        #[cgp_module(HasSlotTypes)]
        #[use_type(HasUnitType.Unit)]
        pub mod slot_types {
            use super::HasUnitType;
            pub enum Slot { Inside { unit: Unit }, Outside }
            pub type Units = Vec<Unit>;
            pub struct Marker;
            struct Hidden { unit: Unit }
            pub fn first(unit: Unit) -> Unit { let hidden = Hidden { unit }; hidden.unit }
        }";
    check(
        items,
        &[
            ("slot_types::Slot", Some(("Slot", 0))),
            ("slot_types::Units", Some(("Units", 0))),
            ("slot_types::Hidden", Some(("Hidden", 0))),
            ("slot_types::Marker", None),
            ("slot_types::slot_types_types::Slot", None),
            ("slot_types::HasSlotTypes", None),
        ],
    );
}

// Property: the parameters after the context are the module's type and const parameters and the
//   type's own. A lifetime is none, and one with a default is.
#[test]
fn the_parameters_after_the_context_are_counted() {
    let items = "
        #[cgp_module]
        #[generics('a, T: 'a = u8, const N: usize = 3)]
        #[use_type(HasUnitType.Unit)]
        pub mod tags {
            use super::HasUnitType;
            pub struct Tag { pub unit: Unit, pub all: &'a [T; N] }
            pub struct Tagged<V> { pub unit: Unit, pub all: &'a [T; N], pub value: V }
        }
        #[cgp_module]
        #[generics('a)]
        #[use_type(HasUnitType.Unit)]
        #[uses(HasUnitType<Unit: 'a>)]
        pub mod views {
            use super::HasUnitType;
            pub struct View { pub unit: &'a Unit }
        }";
    check(
        items,
        &[
            ("tags::Tag", Some(("Tag", 2))),
            ("tags::Tagged", Some(("Tagged", 3))),
            ("views::View", Some(("View", 0))),
        ],
    );
}

// Concern: an alias that the program writes itself can have the very form of a module's, with a
//   parameter `Context` and the inner item behind it.
// Handled: the macro did not write it.
#[test]
fn an_alias_of_the_programs_own_is_no_module_type() {
    let items = "
        #[cgp_module(HasSlotTypes)]
        #[use_type(HasUnitType.Unit)]
        pub mod slot_types {
            use super::HasUnitType;
            pub struct Slot { pub unit: Unit }
        }
        pub type Place<Context> = slot_types::slot_types_types::Slot<<Context as HasUnitType>::Unit>;
        pub type Renamed<Context> = slot_types::Slot<Context>;
        pub type Units<Context> = Vec<<Context as HasUnitType>::Unit>;
        macro_rules! aliased { ($name:ident) => {
            pub type $name<Context> = Vec<<Context as HasUnitType>::Unit>;
        } }
        aliased!(ByMacro);";
    check(
        items,
        &[
            ("slot_types::Slot", Some(("Slot", 0))),
            ("Place", None),
            ("Renamed", None),
            ("Units", None),
            ("ByMacro", None),
        ],
    );
}
