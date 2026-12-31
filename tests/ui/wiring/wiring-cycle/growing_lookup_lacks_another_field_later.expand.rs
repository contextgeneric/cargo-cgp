#![feature(prelude_import)]
//! A lookup that grows, where the first type and the larger ones each lead to a field of their own
//! that the context lacks.
//!
//! `ShowNested` shows a `T` by showing a `Vec<T>`, and asks for the label of `T`. The label of `u8`
//! reads `volume`, and that of every `Vec` reads `pitch`. `App` declares neither field, and the
//! headline names both. The second one comes back unchanged for every larger type, so it is no
//! repeat of the first, though both are missing fields.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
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
pub trait CanLabel<T> {
    fn label(&self);
}
impl<__Context__, T> CanLabel<T> for __Context__
where
    __Context__: Labeler<__Context__, T>,
{
    fn label(&self) {
        <__Context__ as Labeler<__Context__, T>>::label(self)
    }
}
///Provider trait for [`CanLabel`]. A provider imports this trait's component key, [`LabelerComponent`], beside it.
pub trait Labeler<__Context__, T>: IsProviderFor<LabelerComponent, __Context__, (T)> {
    fn label(__context__: &__Context__);
}
impl<__Provider__, __Context__, T> Labeler<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<LabelerComponent>
        + IsProviderFor<LabelerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        LabelerComponent,
    >>::Delegate: Labeler<__Context__, T>,
{
    fn label(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            LabelerComponent,
        >>::Delegate as Labeler<__Context__, T>>::label(__context__)
    }
}
///Component marker for [`CanLabel`].
pub struct LabelerComponent;
impl<__Context__, T> Labeler<__Context__, T> for UseContext
where
    __Context__: CanLabel<T>,
{
    fn label(__context__: &__Context__) {
        <__Context__ as CanLabel<T>>::label(__context__)
    }
}
impl<__Context__, T> IsProviderFor<LabelerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanLabel<T>,
{}
impl<__Context__, T, __Components__, __Path__> Labeler<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Labeler<__Context__, T>,
{
    fn label(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Labeler<__Context__, T>>::label(__context__)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<LabelerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<LabelerComponent, __Context__, (T)>
        + Labeler<__Context__, T>,
{}
impl<__Context__> Labeler<__Context__, u8> for LabelByte
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
{
    fn label(__context__: &__Context__) {
        let volume: u8 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("volume"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        {
            ::std::io::_print(format_args!("at {0}\n", volume));
        };
    }
}
impl<__Context__> IsProviderFor<LabelerComponent, __Context__, (u8)> for LabelByte
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
{}
///Provider `LabelByte` for [`Labeler`].
pub struct LabelByte;
impl<__Context__, T> Labeler<__Context__, Vec<T>> for LabelList
where
    CopyField: ValueGetter<__Context__, Symbol!("pitch"), Value = u8>,
{
    fn label(__context__: &__Context__) {
        let pitch: u8 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("pitch"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        {
            ::std::io::_print(format_args!("at {0}\n", pitch));
        };
    }
}
impl<__Context__, T> IsProviderFor<LabelerComponent, __Context__, (Vec<T>)> for LabelList
where
    CopyField: ValueGetter<__Context__, Symbol!("pitch"), Value = u8>,
{}
///Provider `LabelList` for [`Labeler`].
pub struct LabelList;
impl<__Context__, T> Shower<__Context__, T> for ShowNested
where
    __Context__: CanShow<Vec<T>> + CanLabel<T>,
{
    fn show(__context__: &__Context__, _value: T) {}
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNested
where
    __Context__: CanShow<Vec<T>> + CanLabel<T>,
{}
///Provider `ShowNested` for [`Shower`].
pub struct ShowNested;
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
impl DelegateComponent<LabelerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@LabelerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@LabelerComponent),
    >: IsProviderFor<LabelerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowNested;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowNested: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<LabelerComponent, PathCons<u8, __Wildcard__>>> for App {
    type Delegate = LabelByte;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<LabelerComponent, PathCons<u8, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    LabelByte: IsProviderFor<
        PathCons<LabelerComponent, PathCons<u8, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    T,
    __Wildcard__,
> DelegateComponent<PathCons<LabelerComponent, PathCons<Vec<T>, __Wildcard__>>> for App {
    type Delegate = LabelList;
}
impl<
    T,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<LabelerComponent, PathCons<Vec<T>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    LabelList: IsProviderFor<
        PathCons<LabelerComponent, PathCons<Vec<T>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, u8> for App {}
fn main() {}
