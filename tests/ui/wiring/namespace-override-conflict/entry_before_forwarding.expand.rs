#![feature(prelude_import)]
//! An entry written before the forwarding that already covers it.
//!
//! `App` wires `@app.First` in one block and joins `Base`, which binds that path, in a later one.
//! `NameIt` registers `NamerComponent` into `Child`, whose header, written later, inherits the
//! parent that binds the key. rustc names the forwarding as the conflicting implementation, and
//! each `[CGP-E011]` still names it as the entry that covers the other.
//!
//! CGP error class: namespace override conflict (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-override-conflict.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanName {
    fn name(&self) -> String;
}
impl<__Context__> CanName for __Context__
where
    __Context__: Namer<__Context__>,
{
    fn name(&self) -> String {
        <__Context__ as Namer<__Context__>>::name(self)
    }
}
///Provider trait for [`CanName`]. A provider imports this trait's component key, [`NamerComponent`], beside it.
pub trait Namer<__Context__>: IsProviderFor<NamerComponent, __Context__, ()> {
    fn name(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Namer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NamerComponent>
        + IsProviderFor<NamerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<NamerComponent>>::Delegate: Namer<__Context__>,
{
    fn name(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            NamerComponent,
        >>::Delegate as Namer<__Context__>>::name(__context__)
    }
}
///Component marker for [`CanName`].
pub struct NamerComponent;
impl<__Context__> Namer<__Context__> for UseContext
where
    __Context__: CanName,
{
    fn name(__context__: &__Context__) -> String {
        <__Context__ as CanName>::name(__context__)
    }
}
impl<__Context__> IsProviderFor<NamerComponent, __Context__, ()> for UseContext
where
    __Context__: CanName,
{}
impl<__Context__, __Components__, __Path__> Namer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Namer<__Context__>,
{
    fn name(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Namer<__Context__>>::name(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NamerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NamerComponent, __Context__, ()> + Namer<__Context__>,
{}
pub struct First;
pub struct Second;
///Wiring table for the `Base` namespace.
pub struct __BaseComponents;
///The `Base` namespace's wiring table.
pub trait Base<__Table__> {
    ///The provider table the `Base` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Wildcard__> Base<__Table__>
for PathCons<Symbol!("app"), PathCons<First, __Wildcard__>> {
    type Delegate = First;
}
impl<__Table__> Base<__Table__> for NamerComponent {
    type Delegate = First;
}
pub struct App;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<First, __Wildcard__>>> for App {
    type Delegate = Second;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<First, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    Second: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<First, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: Base<App, Delegate = __Value__>,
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
    __Key__: Base<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<__Context__> Namer<__Context__> for NameIt {
    fn name(__context__: &__Context__) -> String {
        "name".to_owned()
    }
}
impl<__Context__> IsProviderFor<NamerComponent, __Context__, ()> for NameIt {}
///Provider `NameIt` for [`Namer`].
pub struct NameIt;
impl<__Components__> Child<__Components__> for NamerComponent {
    type Delegate = NameIt;
}
///Wiring table for the `Child` namespace.
pub struct __ChildComponents;
///The `Child` namespace's wiring table.
pub trait Child<__Table__> {
    ///The provider table the `Child` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> Child<__Table__> for __Key__
where
    __Key__: Base<__ChildComponents>,
    __Key__: Base<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
fn main() {}
