#![feature(prelude_import)]
//! Conflicts that two calls of one macro of the program give, each for its own namespace or key.
//!
//! Every entry of a macro stands at one place, so several pairs of entries there overlap. The type
//! in rustc's message does not tell them apart: for `ShopNamespace` and `MallNamespace` it is the
//! one key of both, and for `Tower` the one table of both paths. The tool takes the pair whose
//! later entry comes from the macro call that the error is at, so each `[CGP-E010]` names its own
//! namespace or path.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
    fn greet(__context__: &__Context__) -> String {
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
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
///Wiring table for the `ShopNamespace` namespace.
pub struct __ShopNamespaceComponents;
///The `ShopNamespace` namespace's wiring table.
pub trait ShopNamespace<__Table__> {
    ///The provider table the `ShopNamespace` namespace delegates to.
    type Delegate;
}
///Wiring table for the `MallNamespace` namespace.
pub struct __MallNamespaceComponents;
///The `MallNamespace` namespace's wiring table.
pub trait MallNamespace<__Table__> {
    ///The provider table the `MallNamespace` namespace delegates to.
    type Delegate;
}
macro_rules! register {
    ($namespace:ident) => {
        cgp_namespace! { $namespace { GreeterComponent : GreetHello, } }
    };
}
impl<__Table__> ShopNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<__Table__> MallNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<__Table__> ShopNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
impl<__Table__> MallNamespace<__Table__> for GreeterComponent {
    type Delegate = GreetHello;
}
macro_rules! wire_path {
    ($context:ident, $name:ident) => {
        delegate_components! { $context { @ app.$name : GreetHello, } }
    };
}
pub struct Tower;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
