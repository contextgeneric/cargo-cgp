#![feature(prelude_import)]
//! Names in the value of an entry that are declared elsewhere, on contexts that are then used.
//!
//! `GreetHello` and `Square` are not imported, so each keeps the `E0425` with rustc's import, and
//! `FarewellComponent` is `[CGP-E041]`. The entry of each context leaves the component unusable all
//! the same. The tool expects the overflow (`E0275`) that rustc then reports on a call or a check
//! whatever it does with the name, and drops the three.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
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
    impl<__Context__> Greeter<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
    ///Provider `GreetHello` for [`Greeter`].
    pub struct GreetHello;
    pub struct Square;
}
use parts::{CanGreet, GreeterComponent};
pub struct ByProvider;
impl DelegateComponent<GreeterComponent> for ByProvider {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for ByProvider
where
    GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct ByComponent;
impl DelegateComponent<GreeterComponent> for ByComponent {
    type Delegate = RedirectLookup<ByComponent, Path!(@app.FarewellComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for ByComponent
where
    RedirectLookup<
        ByComponent,
        Path!(@app.FarewellComponent),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<FarewellComponent, __Wildcard__>>>
for ByComponent {
    type Delegate = parts::GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<FarewellComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for ByComponent
where
    parts::GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<FarewellComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct ByType;
impl DelegateComponent<GreeterComponent> for ByType {
    type Delegate = RedirectLookup<ByType, Path!(@app.Square)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for ByType
where
    RedirectLookup<
        ByType,
        Path!(@app.Square),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Square, __Wildcard__>>>
for ByType {
    type Delegate = parts::GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Square, __Wildcard__>>,
    __Context__,
    __Params__,
> for ByType
where
    parts::GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Square, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckByComponent<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckByComponent<GreeterComponent, ()> for ByComponent {}
trait __CheckByType<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckByType<GreeterComponent, ()> for ByType {}
fn main() {
    ByProvider.greet();
}
