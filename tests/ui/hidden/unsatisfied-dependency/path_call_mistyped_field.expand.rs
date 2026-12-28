#![feature(prelude_import)]
//! A call of a consumer trait by its path, whose provider reads a field of another type.
//!
//! `ShowVolume` reads `volume` as a `u8`, which `App` declares as an `f32`. rustc reports the call
//! as a type mismatch, on the type `App` in the path. The tool starts from no such call, so rustc's
//! text stays. It names the getter `CopyField` and the two types, and not the field of `App` in a
//! sentence of its own.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
impl<__Context__, T> Shower<__Context__, T> for ShowVolume
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
{
    fn show(__context__: &__Context__, _value: T) {
        let volume: u8 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("volume"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        {
            ::std::io::_print(format_args!("at {0}\n", volume));
        };
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowVolume
where
    CopyField: ValueGetter<__Context__, Symbol!("volume"), Value = u8>,
{}
///Provider `ShowVolume` for [`Shower`].
pub struct ShowVolume;
pub struct App {
    pub volume: f32,
}
impl HasField<Symbol!("volume")> for App {
    type Value = f32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("volume")>,
    ) -> &Self::Value {
        &self.volume
    }
}
impl HasFieldMut<Symbol!("volume")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("volume")>,
    ) -> &mut Self::Value {
        &mut self.volume
    }
}
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowVolume;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowVolume: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
fn main() {
    <App as CanShow<u8>>::show(&App { volume: 1.0 }, 1);
}
