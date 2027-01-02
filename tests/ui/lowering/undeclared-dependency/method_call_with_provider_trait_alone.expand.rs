#![feature(prelude_import)]
//! A component's method called where only its provider trait is in scope, on a provider and on a
//! context.
//!
//! rustc takes the provider's function for a candidate, and suggests to call it without the value.
//! `AddOne::add_to(app, 1)` compiles, since `AddOne` is a provider and the call gives the context,
//! so that suggestion stays. `App::add_to(1)` would leave the context out, so the tool drops it.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod parts {
    use cgp::prelude::*;
    pub trait CanAdd {
        fn add_to(&self, more: u32) -> u32;
    }
    impl<__Context__> CanAdd for __Context__
    where
        __Context__: Adder<__Context__>,
    {
        fn add_to(&self, more: u32) -> u32 {
            <__Context__ as Adder<__Context__>>::add_to(self, more)
        }
    }
    ///Provider trait for [`CanAdd`]. A provider imports this trait's component key, [`AdderComponent`], beside it.
    pub trait Adder<__Context__>: IsProviderFor<AdderComponent, __Context__, ()> {
        fn add_to(__context__: &__Context__, more: u32) -> u32;
    }
    impl<__Provider__, __Context__> Adder<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<AdderComponent>
            + IsProviderFor<AdderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            AdderComponent,
        >>::Delegate: Adder<__Context__>,
    {
        fn add_to(__context__: &__Context__, more: u32) -> u32 {
            <<__Provider__ as DelegateComponent<
                AdderComponent,
            >>::Delegate as Adder<__Context__>>::add_to(__context__, more)
        }
    }
    ///Component marker for [`CanAdd`].
    pub struct AdderComponent;
    impl<__Context__> Adder<__Context__> for UseContext
    where
        __Context__: CanAdd,
    {
        fn add_to(__context__: &__Context__, more: u32) -> u32 {
            <__Context__ as CanAdd>::add_to(__context__, more)
        }
    }
    impl<__Context__> IsProviderFor<AdderComponent, __Context__, ()> for UseContext
    where
        __Context__: CanAdd,
    {}
    impl<__Context__, __Components__, __Path__> Adder<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Adder<__Context__>,
    {
        fn add_to(__context__: &__Context__, more: u32) -> u32 {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Adder<__Context__>>::add_to(__context__, more)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<AdderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<AdderComponent, __Context__, ()>
            + Adder<__Context__>,
    {}
    impl<__Context__> Adder<__Context__> for AddOne {
        fn add_to(__context__: &__Context__, more: u32) -> u32 {
            more + 1
        }
    }
    impl<__Context__> IsProviderFor<AdderComponent, __Context__, ()> for AddOne {}
    ///Provider `AddOne` for [`Adder`].
    pub struct AddOne;
    pub struct App;
}
pub mod calls {
    use super::parts::{AddOne, Adder, App};
    pub fn of_provider(app: &App) -> u32 {
        AddOne.add_to(app, 1)
    }
    pub fn of_context(app: &App) -> u32 {
        app.add_to(1)
    }
}
///The trait for the `describe` operation.
pub trait Describe {
    ///The `describe` operation.
    fn describe(&self) -> u32;
}
impl<__Context__> Describe for __Context__ {
    fn describe(&self) -> u32 {
        1
    }
}
fn main() {}
