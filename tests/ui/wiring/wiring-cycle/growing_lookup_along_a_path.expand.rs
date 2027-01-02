#![feature(prelude_import)]
//! A lookup that grows, on a context that wires its components by the paths of a namespace.
//!
//! `StartShow` provides `CanStart` by requiring `CanShow<u8>`, and `ShowNested` provides
//! `CanShow<T>` by requiring `CanShow<Vec<T>>`. The tool follows each redirect to its entry, names
//! the first larger requirement, and its help says to replace `ShowNested`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanStart {
    fn start(&self);
}
impl<__Context__> CanStart for __Context__
where
    __Context__: Starter<__Context__>,
{
    fn start(&self) {
        <__Context__ as Starter<__Context__>>::start(self)
    }
}
///Provider trait for [`CanStart`]. A provider imports this trait's component key, [`StarterComponent`], beside it.
pub trait Starter<__Context__>: IsProviderFor<StarterComponent, __Context__, ()> {
    fn start(__context__: &__Context__);
}
impl<__Provider__, __Context__> Starter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<StarterComponent>
        + IsProviderFor<StarterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        StarterComponent,
    >>::Delegate: Starter<__Context__>,
{
    fn start(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            StarterComponent,
        >>::Delegate as Starter<__Context__>>::start(__context__)
    }
}
///Component marker for [`CanStart`].
pub struct StarterComponent;
impl<__Context__> Starter<__Context__> for UseContext
where
    __Context__: CanStart,
{
    fn start(__context__: &__Context__) {
        <__Context__ as CanStart>::start(__context__)
    }
}
impl<__Context__> IsProviderFor<StarterComponent, __Context__, ()> for UseContext
where
    __Context__: CanStart,
{}
impl<__Context__, __Components__, __Path__> Starter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Starter<__Context__>,
{
    fn start(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Starter<__Context__>>::start(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<StarterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<StarterComponent, __Context__, ()>
        + Starter<__Context__>,
{}
impl<__Components__> DefaultNamespace<__Components__> for StarterComponent {
    type Delegate = RedirectLookup<__Components__, Path!(@app.StarterComponent)>;
}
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
impl<__Components__> DefaultNamespace<__Components__> for ShowerComponent {
    type Delegate = RedirectLookup<__Components__, Path!(@app.ShowerComponent)>;
}
impl<__Context__, T> Shower<__Context__, T> for ShowNested
where
    __Context__: CanShow<Vec<T>>,
{
    fn show(__context__: &__Context__, value: T) {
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
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNested
where
    __Context__: CanShow<Vec<T>>,
{}
///Provider `ShowNested` for [`Shower`].
pub struct ShowNested;
impl<__Context__> Starter<__Context__> for StartShow
where
    __Context__: CanShow<u8>,
{
    fn start(__context__: &__Context__) {
        __context__.show(1);
    }
}
impl<__Context__> IsProviderFor<StarterComponent, __Context__, ()> for StartShow
where
    __Context__: CanShow<u8>,
{}
///Provider `StartShow` for [`Starter`].
pub struct StartShow;
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<StarterComponent, __Wildcard__>>>
for App {
    type Delegate = StartShow;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<StarterComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    StartShow: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<StarterComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<ShowerComponent, __Wildcard__>>>
for App {
    type Delegate = ShowNested;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<ShowerComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowNested: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<ShowerComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<StarterComponent, ()> for App {}
fn main() {}
