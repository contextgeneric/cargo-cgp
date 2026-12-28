#![feature(prelude_import)]
//! Conflicts of an entry that shares its place with entries of other tables or for other keys.
//!
//! A macro of the program writes its entries at one place, so the caret does not tell which of them
//! collides. The tool takes the one that overlaps the entry at rustc's other label. It therefore
//! tells apart two instances of a generic context, two contexts of one name, the paths that two
//! contexts redirect a key to, and two keys of one table.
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
impl<__Context__> Greeter<__Context__> for GreetBye {
    fn greet(__context__: &__Context__) -> String {
        "bye".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetBye {}
///Provider `GreetBye` for [`Greeter`].
pub struct GreetBye;
macro_rules! wire {
    ($($context:tt)*) => {
        delegate_components! { $($context)* { GreeterComponent : GreetHello, } }
    };
}
pub struct App<T>(pub T);
pub struct Shop;
impl DelegateComponent<GreeterComponent> for Shop {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App<u8> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<u8>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App<u16> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<u16>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App<u16> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<u16>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub mod upstairs {
    pub struct Desk;
}
pub mod downstairs {
    pub struct Desk;
}
impl DelegateComponent<GreeterComponent> for upstairs::Desk {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for upstairs::Desk
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for downstairs::Desk {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for downstairs::Desk
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for downstairs::Desk {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for downstairs::Desk
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Generic<T>(pub T);
impl<T> DelegateComponent<GreeterComponent> for Generic<T> {
    type Delegate = GreetHello;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Generic<T>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Generic<bool> {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Generic<bool>
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
macro_rules! redirect {
    ($context:ident, $path:ident) => {
        delegate_components! { $context { GreeterComponent => @ app.$path, } }
    };
}
pub struct Mall;
pub struct Park;
impl DelegateComponent<GreeterComponent> for Park {
    type Delegate = RedirectLookup<Park, Path!(@app.first)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Park
where
    RedirectLookup<
        Park,
        Path!(@app.first),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Mall {
    type Delegate = RedirectLookup<Mall, Path!(@app.second)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
where
    RedirectLookup<
        Mall,
        Path!(@app.second),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Mall {
    type Delegate = RedirectLookup<Mall, Path!(@app.third)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
where
    RedirectLookup<
        Mall,
        Path!(@app.third),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
macro_rules! wire_paths {
    ($context:ident, $($key:ident)*) => {
        delegate_components! { $context { $(@ app.$key : GreetHello,)* } }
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
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>>
for Tower {
    type Delegate = GreetBye;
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
    GreetBye: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
