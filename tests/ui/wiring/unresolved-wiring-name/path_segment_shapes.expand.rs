#![feature(prelude_import)]
//! Names that do not resolve in an `@`-path, in the positions beside a segment of its own.
//!
//! `GreeterComponent` stands in two paths and is reported once, with its import. Two modules
//! declare a `FarewellComponent`, so the tool offers neither. A component inside a segment's
//! arguments, as in `Vec<WaverComponent>`, is a type that exists, so its error keeps rustc's
//! import. A type nested deeper, `Gone`, is `[CGP-E044]`. The tool does not look into a tuple, so
//! `Lost` keeps rustc's `E0425`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod parts {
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
    impl<__Context__> Greeter<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`Greeter`].
    pub struct GreetHello;
    pub trait CanLeave {
        fn leave(&self);
    }
    impl<__Context__> CanLeave for __Context__
    where
        __Context__: Farewell<__Context__>,
    {
        fn leave(&self) {
            <__Context__ as Farewell<__Context__>>::leave(self)
        }
    }
    ///Provider trait for [`CanLeave`]. A provider imports this trait's component key, [`FarewellComponent`], beside it.
    pub trait Farewell<__Context__>: IsProviderFor<FarewellComponent, __Context__, ()> {
        fn leave(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Farewell<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<FarewellComponent>
            + IsProviderFor<FarewellComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            FarewellComponent,
        >>::Delegate: Farewell<__Context__>,
    {
        fn leave(__context__: &__Context__) {
            <<__Provider__ as DelegateComponent<
                FarewellComponent,
            >>::Delegate as Farewell<__Context__>>::leave(__context__)
        }
    }
    ///Component marker for [`CanLeave`].
    pub struct FarewellComponent;
    impl<__Context__> Farewell<__Context__> for UseContext
    where
        __Context__: CanLeave,
    {
        fn leave(__context__: &__Context__) {
            <__Context__ as CanLeave>::leave(__context__)
        }
    }
    impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for UseContext
    where
        __Context__: CanLeave,
    {}
    impl<__Context__, __Components__, __Path__> Farewell<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Farewell<__Context__>,
    {
        fn leave(__context__: &__Context__) {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Farewell<__Context__>>::leave(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<FarewellComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<FarewellComponent, __Context__, ()>
            + Farewell<__Context__>,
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
        <__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate: Waver<__Context__>,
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
        >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()>
            + Waver<__Context__>,
    {}
}
pub mod other {
    use cgp::prelude::*;
    pub trait CanPart {
        fn part(&self);
    }
    impl<__Context__> CanPart for __Context__
    where
        __Context__: Farewell<__Context__>,
    {
        fn part(&self) {
            <__Context__ as Farewell<__Context__>>::part(self)
        }
    }
    ///Provider trait for [`CanPart`]. A provider imports this trait's component key, [`FarewellComponent`], beside it.
    pub trait Farewell<__Context__>: IsProviderFor<FarewellComponent, __Context__, ()> {
        fn part(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Farewell<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<FarewellComponent>
            + IsProviderFor<FarewellComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            FarewellComponent,
        >>::Delegate: Farewell<__Context__>,
    {
        fn part(__context__: &__Context__) {
            <<__Provider__ as DelegateComponent<
                FarewellComponent,
            >>::Delegate as Farewell<__Context__>>::part(__context__)
        }
    }
    ///Component marker for [`CanPart`].
    pub struct FarewellComponent;
    impl<__Context__> Farewell<__Context__> for UseContext
    where
        __Context__: CanPart,
    {
        fn part(__context__: &__Context__) {
            <__Context__ as CanPart>::part(__context__)
        }
    }
    impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for UseContext
    where
        __Context__: CanPart,
    {}
    impl<__Context__, __Components__, __Path__> Farewell<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Farewell<__Context__>,
    {
        fn part(__context__: &__Context__) {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Farewell<__Context__>>::part(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<FarewellComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<FarewellComponent, __Context__, ()>
            + Farewell<__Context__>,
    {}
}
use parts::GreetHello;
pub struct Twice;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<GreeterComponent, __Wildcard__>>>
for Twice {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<GreeterComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Twice
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<GreeterComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("web"), PathCons<GreeterComponent, __Wildcard__>>>
for Twice {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("web"), PathCons<GreeterComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Twice
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("web"), PathCons<GreeterComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Ambiguous;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<FarewellComponent, __Wildcard__>>>
for Ambiguous {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<FarewellComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for Ambiguous
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<FarewellComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Nested;
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<Symbol!("app"), PathCons<Vec<WaverComponent>, __Wildcard__>>,
> for Nested {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Vec<WaverComponent>, __Wildcard__>>,
    __Context__,
    __Params__,
> for Nested
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Vec<WaverComponent>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("web"), PathCons<Vec<Vec<Gone>>, __Wildcard__>>>
for Nested {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("web"), PathCons<Vec<Vec<Gone>>, __Wildcard__>>,
    __Context__,
    __Params__,
> for Nested
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("web"), PathCons<Vec<Vec<Gone>>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("tui"), PathCons<(Lost, u32), __Wildcard__>>>
for Nested {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("tui"), PathCons<(Lost, u32), __Wildcard__>>,
    __Context__,
    __Params__,
> for Nested
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("tui"), PathCons<(Lost, u32), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
