#![feature(prelude_import)]
//! `#[cgp_impl]` headers that name the consumer trait, for arguments that differ in a name, an
//! index, or behind an alias.
//!
//! `Symbol!("name")` and `Symbol!("nama")` are one type over other constants, and so are `Index<0>`
//! and `Index<1>`. `Number` stands for `u32`. The checks for `Symbol!("nama")`, `Index<1>`, and
//! `u16` fail with the right header too, so each keeps a report beside those on the headers.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::types::Index;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self) {
        <__Context__ as Shower<__Context__, T>>::show(self)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__);
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__) {
        <__Context__ as CanShow<T>>::show(__context__)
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
    fn show(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show(__context__)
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
pub type Number = u32;
impl<__Context__> CanShow<__Context__, Symbol!("name")> for ShowName {
    fn show(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (Symbol!("name"))>
for ShowName {}
///Provider `ShowName` for [`CanShow`].
pub struct ShowName;
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowName: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, Symbol!("name")> for App {}
impl __CheckApp<ShowerComponent, Symbol!("nama")> for App {}
impl<__Context__> CanShow<__Context__, Index<0>> for ShowFirst {
    fn show(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (Index<0>)>
for ShowFirst {}
///Provider `ShowFirst` for [`CanShow`].
pub struct ShowFirst;
pub struct Shop;
impl DelegateComponent<ShowerComponent> for Shop {
    type Delegate = ShowFirst;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
where
    ShowFirst: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<ShowerComponent, Index<0>> for Shop {}
impl __CheckShop<ShowerComponent, Index<1>> for Shop {}
impl<__Context__> CanShow<__Context__, Number> for ShowNumber {
    fn show(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (Number)> for ShowNumber {}
///Provider `ShowNumber` for [`CanShow`].
pub struct ShowNumber;
pub struct Robot;
impl DelegateComponent<ShowerComponent> for Robot {
    type Delegate = ShowNumber;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Robot
where
    ShowNumber: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckRobot<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRobot<ShowerComponent, u32> for Robot {}
impl __CheckRobot<ShowerComponent, u16> for Robot {}
fn main() {}
