#![feature(prelude_import)]
//! Several entries that are each listed twice, whose check impls share a place.
//!
//! Each error reads as the check that the compiler's message names. The table of `App` lists a list
//! of parameters twice, so four checks are repeated, and each is reported. One macro writes the
//! tables of `Shop` and `Mall`, and another those of `Wrap<Shop<T>>` and `Wrap<Mall<T>>`. The
//! message leaves the parameter open, as in `Mall<_>`, and the tool finds the table by its check
//! trait. The last macro writes the tables of `east::Stall` and `west::Stall`, whose check traits
//! share a name, so the context's path tells them apart.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
impl<__Context__, T> Shower<__Context__, T> for ShowNothing {
    fn show(__context__: &__Context__, _value: T) -> String {
        String::new()
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for ShowNothing {}
///Provider `ShowNothing` for [`Shower`].
pub struct ShowNothing;
pub trait CanPrice<T> {
    fn price(&self, value: T) -> u64;
}
impl<__Context__, T> CanPrice<T> for __Context__
where
    __Context__: Pricer<__Context__, T>,
{
    fn price(&self, value: T) -> u64 {
        <__Context__ as Pricer<__Context__, T>>::price(self, value)
    }
}
///Provider trait for [`CanPrice`]. A provider imports this trait's component key, [`PricerComponent`], beside it.
pub trait Pricer<__Context__, T>: IsProviderFor<PricerComponent, __Context__, (T)> {
    fn price(__context__: &__Context__, value: T) -> u64;
}
impl<__Provider__, __Context__, T> Pricer<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<PricerComponent>
        + IsProviderFor<PricerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        PricerComponent,
    >>::Delegate: Pricer<__Context__, T>,
{
    fn price(__context__: &__Context__, value: T) -> u64 {
        <<__Provider__ as DelegateComponent<
            PricerComponent,
        >>::Delegate as Pricer<__Context__, T>>::price(__context__, value)
    }
}
///Component marker for [`CanPrice`].
pub struct PricerComponent;
impl<__Context__, T> Pricer<__Context__, T> for UseContext
where
    __Context__: CanPrice<T>,
{
    fn price(__context__: &__Context__, value: T) -> u64 {
        <__Context__ as CanPrice<T>>::price(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<PricerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanPrice<T>,
{}
impl<__Context__, T, __Components__, __Path__> Pricer<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Pricer<__Context__, T>,
{
    fn price(__context__: &__Context__, value: T) -> u64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Pricer<__Context__, T>>::price(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<PricerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<PricerComponent, __Context__, (T)>
        + Pricer<__Context__, T>,
{}
impl<__Context__, T> Pricer<__Context__, T> for PriceNothing {
    fn price(__context__: &__Context__, _value: T) -> u64 {
        0
    }
}
impl<__Context__, T> IsProviderFor<PricerComponent, __Context__, (T)> for PriceNothing {}
///Provider `PriceNothing` for [`Pricer`].
pub struct PriceNothing;
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<PricerComponent> for App {
    type Delegate = PriceNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PricerComponent, __Context__, __Params__> for App
where
    PriceNothing: IsProviderFor<PricerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, String> for App {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<PricerComponent, String> for App {}
impl __CheckApp<PricerComponent, u8> for App {}
impl __CheckApp<ShowerComponent, String> for App {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<PricerComponent, String> for App {}
impl __CheckApp<PricerComponent, u8> for App {}
macro_rules! show_and_check {
    ($($context:ident),*) => {
        $(pub struct $context < T > (pub T); delegate_components! { < T > $context < T >
        { ShowerComponent : ShowNothing, } } check_components! { < T > $context < T > {
        ShowerComponent : u8, ShowerComponent : u8, } })*
    };
}
pub struct Shop<T>(pub T);
impl<T> DelegateComponent<ShowerComponent> for Shop<T> {
    type Delegate = ShowNothing;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop<T>
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> __CheckShop<ShowerComponent, u8> for Shop<T> {}
impl<T> __CheckShop<ShowerComponent, u8> for Shop<T> {}
pub struct Mall<T>(pub T);
impl<T> DelegateComponent<ShowerComponent> for Mall<T> {
    type Delegate = ShowNothing;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Mall<T>
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> __CheckMall<ShowerComponent, u8> for Mall<T> {}
impl<T> __CheckMall<ShowerComponent, u8> for Mall<T> {}
pub struct Wrap<T>(pub T);
macro_rules! show_wrapped {
    ($($check:ident : $context:ident),*) => {
        $(delegate_components! { < T > Wrap <$context < T >> { ShowerComponent :
        ShowNothing, } } check_components! { #[check_trait($check)] < T > Wrap <$context
        < T >> { ShowerComponent : u8, ShowerComponent : u8, } })*
    };
}
impl<T> DelegateComponent<ShowerComponent> for Wrap<Shop<T>> {
    type Delegate = ShowNothing;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Wrap<Shop<T>>
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait CheckShops<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> CheckShops<ShowerComponent, u8> for Wrap<Shop<T>> {}
impl<T> CheckShops<ShowerComponent, u8> for Wrap<Shop<T>> {}
impl<T> DelegateComponent<ShowerComponent> for Wrap<Mall<T>> {
    type Delegate = ShowNothing;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Wrap<Mall<T>>
where
    ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait CheckMalls<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> CheckMalls<ShowerComponent, u8> for Wrap<Mall<T>> {}
impl<T> CheckMalls<ShowerComponent, u8> for Wrap<Mall<T>> {}
macro_rules! open_stalls {
    ($($side:ident),*) => {
        $(pub mod $side { use super::*; pub struct Stall; delegate_components! { Stall {
        ShowerComponent : ShowNothing, } } check_components! { Stall { ShowerComponent :
        u8, ShowerComponent : u8, } } })*
    };
}
pub mod east {
    use super::*;
    pub struct Stall;
    impl DelegateComponent<ShowerComponent> for Stall {
        type Delegate = ShowNothing;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ShowerComponent, __Context__, __Params__> for Stall
    where
        ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
    {}
    trait __CheckStall<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckStall<ShowerComponent, u8> for Stall {}
    impl __CheckStall<ShowerComponent, u8> for Stall {}
}
pub mod west {
    use super::*;
    pub struct Stall;
    impl DelegateComponent<ShowerComponent> for Stall {
        type Delegate = ShowNothing;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ShowerComponent, __Context__, __Params__> for Stall
    where
        ShowNothing: IsProviderFor<ShowerComponent, __Context__, __Params__>,
    {}
    trait __CheckStall<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckStall<ShowerComponent, u8> for Stall {}
    impl __CheckStall<ShowerComponent, u8> for Stall {}
}
fn main() {}
