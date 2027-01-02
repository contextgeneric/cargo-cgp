#![feature(prelude_import)]
//! A lookup that grows, in a component that shares its name with another one.
//!
//! `ShowNested` provides `text::Shower<T>` by requiring `text::CanShow<Vec<T>>` of the same
//! context. The headline, the larger requirement in it, and the `help` name the traits with their
//! module.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod text {
    use cgp::prelude::*;
    pub trait CanShow<T> {
        fn show(&self, value: T);
    }
    impl<__Context__, T> CanShow<T> for __Context__
    where
        __Context__: Shower<__Context__, T>,
    {
        fn show(&self, value: T) {
            <__Context__ as Shower<__Context__, T>>::show(self, value)
        }
    }
    ///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
    pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
        fn show(__context__: &__Context__, value: T);
    }
    impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
    where
        __Provider__: DelegateComponent<ShowerComponent>
            + IsProviderFor<ShowerComponent, __Context__, (T)>,
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate: Shower<__Context__, T>,
    {
        fn show(__context__: &__Context__, value: T) {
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
        fn show(__context__: &__Context__, value: T) {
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
        fn show(__context__: &__Context__, value: T) {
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
        fn show(&self, value: T);
    }
    impl<__Context__, T> CanShow<T> for __Context__
    where
        __Context__: Shower<__Context__, T>,
    {
        fn show(&self, value: T) {
            <__Context__ as Shower<__Context__, T>>::show(self, value)
        }
    }
    ///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
    pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
        fn show(__context__: &__Context__, value: T);
    }
    impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
    where
        __Provider__: DelegateComponent<ShowerComponent>
            + IsProviderFor<ShowerComponent, __Context__, (T)>,
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate: Shower<__Context__, T>,
    {
        fn show(__context__: &__Context__, value: T) {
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
        fn show(__context__: &__Context__, value: T) {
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
        fn show(__context__: &__Context__, value: T) {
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
impl<__Context__, T> text::Shower<__Context__, T> for ShowNested
where
    __Context__: text::CanShow<Vec<T>>,
{
    fn show(__context__: &__Context__, value: T) {
        text::CanShow::show(
            __context__,
            ::alloc::boxed::box_assume_init_into_vec_unsafe(
                ::alloc::intrinsics::write_box_via_move(
                    ::alloc::boxed::Box::new_uninit(),
                    [value],
                ),
            ),
        );
    }
}
impl<__Context__, T> IsProviderFor<text::ShowerComponent, __Context__, (T)>
for ShowNested
where
    __Context__: text::CanShow<Vec<T>>,
{}
///Provider `ShowNested` for [`Shower`](text::Shower).
pub struct ShowNested;
pub struct App;
impl DelegateComponent<text::ShowerComponent> for App {
    type Delegate = ShowNested;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<text::ShowerComponent, __Context__, __Params__> for App
where
    ShowNested: IsProviderFor<text::ShowerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<text::ShowerComponent, u8> for App {}
fn main() {}
