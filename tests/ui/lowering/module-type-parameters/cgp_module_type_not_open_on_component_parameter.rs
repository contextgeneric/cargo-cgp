//! A provider for the concrete context `App` passes on a `Label` of its type parameter `Item`, an
//! argument of the component. A plain `open Label` in its `#[use_type]` would open the type of
//! `App`, so the `help` of `[CGP-E073]` must open it with an `in Item`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E073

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
