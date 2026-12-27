//! Finding the component that a key means which names nothing in scope.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{CanNameItem, HasDefIdType};
use cargo_cgp_item_names::COMPONENT_MARKER_SUFFIX;
use cargo_cgp_similar::similar_name;
use cgp::prelude::*;

use crate::{
    CanFindNamedDefinitions, CanListComponents, CanNameComponentOfConsumer, Component,
    HasComponentType, HasNamesPlannerType, IsNameDeclared, NamesPlanner,
};

/// The component that a key means which names nothing in scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeantComponent {
    /// One of the key's own name, which the module lacks.
    Named(String),
    /// The component of the one consumer trait whose name the key is with `Component` appended.
    OfConsumer {
        /// The consumer trait.
        consumer: String,
        /// Its component.
        component: String,
    },
    /// The one with the closest name.
    Similar(String),
}

impl MeantComponent {
    /// The name of the component.
    pub fn name(&self) -> &str {
        match self {
            Self::Named(component)
            | Self::OfConsumer { component, .. }
            | Self::Similar(component) => component,
        }
    }
}

/// The component that the key `name` means: one of that name, or else the one of the consumer trait
/// that the name was guessed from, or else the one with the closest name.
///
/// `None` when several consumer traits explain the name, and when no component is close to it. A
/// name close to a component's is also passed when a type of that name is declared where the crate
/// could import it, since the key then lacks an import.
#[cgp_fn]
#[uses(
    CanListComponents,
    CanNameItem,
    CanFindNamedDefinitions,
    CanNameComponentOfConsumer,
    IsNameDeclared
)]
#[use_type(
    HasDefIdType.DefId,
    HasComponentType.{open Component},
    HasNamesPlannerType.{open NamesPlanner},
)]
pub fn component_meant(&self, planner: &mut NamesPlanner, name: &str) -> Option<MeantComponent> {
    let components = planner.components.get_or_insert_with(|| self.components());
    let names: Vec<String> = components
        .iter()
        .map(|component| self.item_name(component.marker))
        .collect();
    if names.iter().any(|known| known == name) {
        return Some(MeantComponent::Named(name.to_owned()));
    }
    if let Some(consumer) = name.strip_suffix(COMPONENT_MARKER_SUFFIX) {
        match self.consumer_traits_named(consumer)[..] {
            [] => {}
            [consumer_did] => {
                return Some(MeantComponent::OfConsumer {
                    consumer: consumer.to_owned(),
                    component: self.component_of_consumer(consumer_did)?,
                });
            }
            _ => return None,
        }
    }
    let similar = similar_name(name, names.iter().map(String::as_str))?;
    (!self.is_name_declared(planner, name)).then(|| MeantComponent::Similar(similar.to_owned()))
}
