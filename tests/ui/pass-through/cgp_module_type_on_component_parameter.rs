//! A provider for the concrete context `App` passes on a `Label` of its type parameter `Item`, an
//! argument of the component. Both sides of the `E0308` are the module type `Label` on `Item`,
//! which is no context of the provider, so `open Label` in its `#[use_type]` would open the type of
//! `App`. The tool must leave the error as it is.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

#[cgp_module(HasShapeTypes)]
#[use_type(HasNameType.Name)]
pub mod shape_types {
    use super::HasNameType;

    pub enum Label {
        Named(Name),
        Blank,
    }

    pub struct Shape {
        pub label: Label,
    }
}

#[cgp_fn]
#[use_type(HasShapeTypes.{open Label})]
pub fn is_blank(&self, label: Label) -> bool {
    match label {
        Label::Blank => true,
        Label::Named(_) => false,
    }
}

pub struct App;

#[cgp_component(ItemChecker)]
pub trait CanCheckItem<Item: HasNameType> {
    fn check_item(&self, item: &Item, shape: Shape<Item>) -> bool;
}

#[cgp_impl(new CheckForApp)]
impl<Item: HasNameType + IsBlank> ItemChecker<Item> for App {
    fn check_item(&self, item: &Item, shape: Shape<Item>) -> bool {
        item.is_blank(shape.label)
    }
}

fn main() {}
