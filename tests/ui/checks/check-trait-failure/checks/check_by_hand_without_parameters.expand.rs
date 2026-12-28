#![feature(prelude_import)]
//! Checks that the program writes by hand, without parameters for a component that takes one.
//!
//! The impls are one of the program's own check trait, one of the trait that a table generates, and
//! one by a macro of the program that has the name of CGP's. None is an entry of a table, so no
//! `[CGP-E060]` asks for parameters at an entry. The tool names the cause instead: the provider
//! implements the component for `String`, and the checks ask for `()`. The three share it, so one
//! report has them all.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::CanUseComponent;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T);
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: &T) {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T, __Components__, __Path__> Shower<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (T)>
        + Shower<__Context__, T>,
{}
impl<__Context__> Shower<__Context__, String> for ShowText {
    fn show(__context__: &__Context__, _value: &String) {}
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (String)> for ShowText {}
///Provider `ShowText` for [`Shower`].
pub struct ShowText;
pub struct App;
pub struct Mall;
pub struct Shop;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowText;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowText: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for Mall {
    type Delegate = ShowText;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Mall
where
    ShowText: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for Shop {
    type Delegate = ShowText;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
where
    ShowText: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
pub trait CheckShower: CanUseComponent<ShowerComponent> {}
impl CheckShower for App {}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMall<ShowerComponent, String> for Mall {}
impl __CheckMall<ShowerComponent, ()> for Mall {}
pub mod own {
    use cgp::core::component::CanUseComponent;
    use super::{Shop, ShowerComponent};
    macro_rules! check_components {
        ($context:ident) => {
            pub trait CheckByOwnMacro : CanUseComponent < ShowerComponent > {} impl
            CheckByOwnMacro for $context {}
        };
    }
    pub trait CheckByOwnMacro: CanUseComponent<ShowerComponent> {}
    impl CheckByOwnMacro for Shop {}
}
fn main() {}
