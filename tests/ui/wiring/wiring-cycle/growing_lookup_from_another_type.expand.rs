#![feature(prelude_import)]
//! A check of a consumer trait for a type whose own provider is sound, but requires the trait for a
//! type whose lookup grows.
//!
//! `ShowPair` provides `CanShow<Pair>` by requiring `CanShow<Vec<u8>>`, which `ShowNested` provides
//! by requiring `CanShow<Vec<Vec<u8>>>`, and so on. The tool names `CanShow<Vec<u8>>` as the first
//! larger requirement, and its help says to replace `ShowPair`. The provider whose requirement
//! grows is `ShowNested`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: T);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: T) {
        __Context__::show(self, value)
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
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: T) {
        __Context__::show(__context__, value)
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
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate::show(__context__, value)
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
pub struct Pair;
impl<__Context__, T> Shower<__Context__, Vec<T>> for ShowNested
where
    __Context__: CanShow<Vec<Vec<T>>>,
{
    fn show(__context__: &__Context__, value: Vec<T>) {
        __context__
            .show(
                ::alloc::boxed::box_assume_init_into_vec_unsafe(
                    ::alloc::intrinsics::write_box_via_move(
                        ::alloc::boxed::Box::new_uninit(),
                        [value],
                    ),
                ),
            );
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (Vec<T>)> for ShowNested
where
    __Context__: CanShow<Vec<Vec<T>>>,
{}
///Provider `ShowNested` for [`Shower`].
pub struct ShowNested;
impl<__Context__> Shower<__Context__, Pair> for ShowPair
where
    __Context__: CanShow<Vec<u8>>,
{
    fn show(__context__: &__Context__, _value: Pair) {
        __context__
            .show(
                ::alloc::boxed::box_assume_init_into_vec_unsafe(
                    ::alloc::intrinsics::write_box_via_move(
                        ::alloc::boxed::Box::new_uninit(),
                        [1u8],
                    ),
                ),
            );
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (Pair)> for ShowPair
where
    __Context__: CanShow<Vec<u8>>,
{}
///Provider `ShowPair` for [`Shower`].
pub struct ShowPair;
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Pair, __Wildcard__>>> for App {
    type Delegate = ShowPair;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Pair, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowPair: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Pair, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    T,
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Vec<T>, __Wildcard__>>> for App {
    type Delegate = ShowNested;
}
impl<
    T,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Vec<T>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowNested: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Vec<T>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, Pair> for App {}
fn main() {}
