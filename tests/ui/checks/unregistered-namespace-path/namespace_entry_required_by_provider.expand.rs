#![feature(prelude_import)]
//! Providers that require a namespace to have an entry, on contexts that wire the key themselves.
//!
//! Each provider bounds a key by a namespace: `App` a component's key, `Shop` a path, `Mall` a
//! component's key by a namespace that inherits another one, and `Kiosk` a path for the table
//! `Labels`. An entry in the wiring of a context or of a table does not add one to a namespace, so
//! none of these bounds holds. Each chain ends at the bound as the provider wrote it, and nothing
//! asks for wiring that is there. The headline for `Mall` names the inherited namespace, where the
//! compiler's lookup ends.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
pub trait CanWave {
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WaverComponent>
        + IsProviderFor<WaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaverComponent>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWave`].
pub struct WaverComponent;
impl<__Context__> Waver<__Context__> for UseContext
where
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
pub struct Label;
impl<__Context__> Waver<__Context__> for WaveHello {
    fn wave(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WaveHello {}
///Provider `WaveHello` for [`Waver`].
pub struct WaveHello;
///Wiring table for the `BaseNamespace` namespace.
pub struct __BaseNamespaceComponents;
///The `BaseNamespace` namespace's wiring table.
pub trait BaseNamespace<__Table__> {
    ///The provider table the `BaseNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__> BaseNamespace<__Table__> for GreeterComponent {
    type Delegate = WaveHello;
}
///Wiring table for the `ShopNamespace` namespace.
pub struct __ShopNamespaceComponents;
///The `ShopNamespace` namespace's wiring table.
pub trait ShopNamespace<__Table__> {
    ///The provider table the `ShopNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> ShopNamespace<__Table__> for __Key__
where
    __Key__: BaseNamespace<__ShopNamespaceComponents>,
    __Key__: BaseNamespace<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Context__> Greeter<__Context__> for GreetByComponent
where
    WaverComponent: BaseNamespace<__Context__>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByComponent
where
    WaverComponent: BaseNamespace<__Context__>,
{}
///Provider `GreetByComponent` for [`Greeter`].
pub struct GreetByComponent;
impl<__Context__> Greeter<__Context__> for GreetByPath
where
    Path!(@app.Label): BaseNamespace<__Context__>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByPath
where
    Path!(@app.Label): BaseNamespace<__Context__>,
{}
///Provider `GreetByPath` for [`Greeter`].
pub struct GreetByPath;
impl<__Context__> Greeter<__Context__> for GreetByInherited
where
    WaverComponent: ShopNamespace<__Context__>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByInherited
where
    WaverComponent: ShopNamespace<__Context__>,
{}
///Provider `GreetByInherited` for [`Greeter`].
pub struct GreetByInherited;
impl<__Context__, Table> Greeter<__Context__> for GreetByTable<Table>
where
    Path!(@app.Label): BaseNamespace<Table>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__, Table> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetByTable<Table>
where
    Path!(@app.Label): BaseNamespace<Table>,
{}
///Provider `GreetByTable` for [`Greeter`].
pub struct GreetByTable<Table>(pub ::core::marker::PhantomData<Table>);
pub struct App;
pub struct Shop;
pub struct Mall;
pub struct Kiosk;
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetByComponent;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetByComponent: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for App {
    type Delegate = WaveHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for App
where
    WaveHello: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Shop {
    type Delegate = GreetByPath;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop
where
    GreetByPath: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Label, __Wildcard__>>> for Shop {
    type Delegate = WaveHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Label, __Wildcard__>>,
    __Context__,
    __Params__,
> for Shop
where
    WaveHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Label, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<GreeterComponent> for Mall {
    type Delegate = GreetByInherited;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
where
    GreetByInherited: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for Mall {
    type Delegate = WaveHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Mall
where
    WaveHello: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
///Wiring table `Labels`.
pub struct Labels;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Label, __Wildcard__>>> for Labels {
    type Delegate = WaveHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Label, __Wildcard__>>,
    __Context__,
    __Params__,
> for Labels
where
    WaveHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Label, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<GreeterComponent> for Kiosk {
    type Delegate = GreetByTable<Labels>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Kiosk
where
    GreetByTable<Labels>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<GreeterComponent, ()> for Shop {}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMall<GreeterComponent, ()> for Mall {}
trait __CheckKiosk<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckKiosk<GreeterComponent, ()> for Kiosk {}
fn main() {}
