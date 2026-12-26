//! A provider that looks an ordinary type up in a namespace, which has no entry for it.
//!
//! `u8` has an entry neither in `TypeTable`, whose entries are for types alone, nor in
//! `MixedTable`. The tool words each as wiring that `App` lacks for `u8`, and its help asks for an
//! entry in the wiring of `App`. That does not fix the program, since the provider asks for the
//! entry in the namespace.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E113

use cgp::prelude::*;

#[cgp_component(ShowImpl)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

pub struct First;

cgp_namespace! {
    new TypeTable {
        String: First,
    }
}

cgp_namespace! {
    new MixedTable {
        ShowImplComponent: First,
        String: First,
    }
}

#[cgp_impl(new ShowByType)]
impl<T> ShowImpl<T>
where
    T: TypeTable<Self>,
{
    fn show(&self, _value: &T) -> String {
        "a type of the table".to_owned()
    }
}

#[cgp_impl(new ShowByMixed)]
impl<T> ShowImpl<T>
where
    T: MixedTable<Self>,
{
    fn show(&self, _value: &T) -> String {
        "a type of the table".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        ShowImplComponent: ShowByType,
    }
}

// MISTAKE: `TypeTable` has no entry for `u8`.
check_components! {
    App {
        ShowImplComponent: [String, u8],
    }
}

pub struct Shop;

delegate_components! {
    Shop {
        ShowImplComponent: ShowByMixed,
    }
}

// MISTAKE: `MixedTable` has no entry for `u8`.
check_components! {
    Shop {
        ShowImplComponent: [String, u8],
    }
}

fn main() {}
