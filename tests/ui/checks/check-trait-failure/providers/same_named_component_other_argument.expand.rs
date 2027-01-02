#![feature(prelude_import)]
//! A provider for another argument of a component that shares its name with a second one.
//!
//! `ShowNumber` provides `text::Shower<u8>`, and `App` checks `text::ShowerComponent` with a `u16`.
//! The cause names the provider trait `text::Shower`, as the step above it does.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod text {
    use cgp::prelude::*;
    pub trait CanShow<T> {
        fn show(&self, value: T) -> String;
    }
    impl<__Context__, T> CanShow<T> for __Context__
    where
        __Context__: Shower<__Context__, T>,
    {
        fn show(&self, value: T) -> String {
            <__Context__ as Shower<__Context__, T>>::show(self, value)
        }
    }
    ///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
    pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
        fn show(__context__: &__Context__, value: T) -> String;
    }
    impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
    where
        __Provider__: DelegateComponent<ShowerComponent>
            + IsProviderFor<ShowerComponent, __Context__, (T)>,
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate: Shower<__Context__, T>,
    {
        fn show(__context__: &__Context__, value: T) -> String {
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
        fn show(__context__: &__Context__, value: T) -> String {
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
        fn show(__context__: &__Context__, value: T) -> String {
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
}
pub mod html {
    use cgp::prelude::*;
    pub trait CanShow<T> {
        fn show(&self, value: T) -> String;
    }
    impl<__Context__, T> CanShow<T> for __Context__
    where
        __Context__: Shower<__Context__, T>,
    {
        fn show(&self, value: T) -> String {
            <__Context__ as Shower<__Context__, T>>::show(self, value)
        }
    }
    ///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
    pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
        fn show(__context__: &__Context__, value: T) -> String;
    }
    impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
    where
        __Provider__: DelegateComponent<ShowerComponent>
            + IsProviderFor<ShowerComponent, __Context__, (T)>,
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate: Shower<__Context__, T>,
    {
        fn show(__context__: &__Context__, value: T) -> String {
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
        fn show(__context__: &__Context__, value: T) -> String {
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
        fn show(__context__: &__Context__, value: T) -> String {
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
}
impl<__Context__> text::Shower<__Context__, u8> for ShowNumber {
    fn show(__context__: &__Context__, value: u8) -> String {
        value.to_string()
    }
}
impl<__Context__> IsProviderFor<text::ShowerComponent, __Context__, (u8)>
for ShowNumber {}
///Provider `ShowNumber` for [`Shower`](text::Shower).
pub struct ShowNumber;
pub struct App;
impl DelegateComponent<text::ShowerComponent> for App {
    type Delegate = ShowNumber;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<text::ShowerComponent, __Context__, __Params__> for App
where
    ShowNumber: IsProviderFor<text::ShowerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<text::ShowerComponent, u16> for App {}
fn main() {}
