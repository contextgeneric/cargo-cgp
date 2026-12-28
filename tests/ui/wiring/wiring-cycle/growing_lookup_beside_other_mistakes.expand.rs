#![feature(prelude_import)]
//! A lookup that grows in two branches, before two mistakes that have nothing to do with it.
//!
//! A pair is shown by showing both of its types. `Grow` leads to a lookup that grows. After it,
//! `u8` has no entry in the wiring of `App`, and the provider of `Loud` reads a field that `App`
//! lacks. The tool reports both, though the lookup that grows comes first and doubles at every
//! step. A note says that the lookup grows as well.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Grow;
pub struct Loud;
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
impl<__Context__, T> Shower<__Context__, T> for ShowNested
where
    __Context__: CanShow<Vec<T>> + CanShow<Option<T>>,
{
    fn show(__context__: &__Context__, _value: T) {}
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNested
where
    __Context__: CanShow<Vec<T>> + CanShow<Option<T>>,
{}
///Provider `ShowNested` for [`Shower`].
pub struct ShowNested;
impl<__Context__, A, B> Shower<__Context__, (A, B)> for ShowBoth
where
    __Context__: CanShow<A> + CanShow<B>,
{
    fn show(__context__: &__Context__, _value: (A, B)) {}
}
impl<__Context__, A, B> IsProviderFor<ShowerComponent, __Context__, ((A, B))>
for ShowBoth
where
    __Context__: CanShow<A> + CanShow<B>,
{}
///Provider `ShowBoth` for [`Shower`].
pub struct ShowBoth;
impl<__Context__> Shower<__Context__, Loud> for ShowLoud
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
{
    fn show(__context__: &__Context__, _value: Loud) {
        let volume: u8 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("volume"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        {
            ::std::io::_print(format_args!("at {0}\n", volume));
        };
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (Loud)> for ShowLoud
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
{}
///Provider `ShowLoud` for [`Shower`].
pub struct ShowLoud;
pub struct App {
    pub name: String,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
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
    A,
    B,
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<(A, B), __Wildcard__>>> for App {
    type Delegate = ShowBoth;
}
impl<
    A,
    B,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<(A, B), __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowBoth: IsProviderFor<
        PathCons<ShowerComponent, PathCons<(A, B), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Loud, __Wildcard__>>> for App {
    type Delegate = ShowLoud;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Loud, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowLoud: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Loud, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Grow, __Wildcard__>>> for App {
    type Delegate = ShowNested;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Grow, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowNested: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Grow, __Wildcard__>>,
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
impl<
    T,
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<Option<T>, __Wildcard__>>>
for App {
    type Delegate = ShowNested;
}
impl<
    T,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<Option<T>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowNested: IsProviderFor<
        PathCons<ShowerComponent, PathCons<Option<T>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, (Grow, (u8, Loud))> for App {}
fn main() {}
