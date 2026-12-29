#![feature(prelude_import)]
//! A component whose module the wiring cannot see, so its declaration has no path that a `use`
//! there could name.
//!
//! The parent of the private module re-exports `Greeter` with its key, so `rustc` knows a path that
//! works. It re-exports the traits of `Waver` without the key, which nothing can import then. The
//! body of a function holds the third component. The two headers name `Welcomer` under another name
//! and through a module without its key. `inside` can see the private module, so the path of the
//! declaration is right there.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod parts {
    mod private {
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
        pub trait Greeter<
            __Context__,
        >: IsProviderFor<GreeterComponent, __Context__, ()> {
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
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: Greeter<__Context__>,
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
        impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()>
        for GreetHello {}
        ///Provider `GreetHello` for [`Greeter`].
        pub struct GreetHello;
        pub trait CanWelcome {
            fn welcome(&self);
        }
        impl<__Context__> CanWelcome for __Context__
        where
            __Context__: Welcomer<__Context__>,
        {
            fn welcome(&self) {
                <__Context__ as Welcomer<__Context__>>::welcome(self)
            }
        }
        ///Provider trait for [`CanWelcome`]. A provider imports this trait's component key, [`WelcomerComponent`], beside it.
        pub trait Welcomer<
            __Context__,
        >: IsProviderFor<WelcomerComponent, __Context__, ()> {
            fn welcome(__context__: &__Context__);
        }
        impl<__Provider__, __Context__> Welcomer<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<WelcomerComponent>
                + IsProviderFor<WelcomerComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                WelcomerComponent,
            >>::Delegate: Welcomer<__Context__>,
        {
            fn welcome(__context__: &__Context__) {
                <<__Provider__ as DelegateComponent<
                    WelcomerComponent,
                >>::Delegate as Welcomer<__Context__>>::welcome(__context__)
            }
        }
        ///Component marker for [`CanWelcome`].
        pub struct WelcomerComponent;
        impl<__Context__> Welcomer<__Context__> for UseContext
        where
            __Context__: CanWelcome,
        {
            fn welcome(__context__: &__Context__) {
                <__Context__ as CanWelcome>::welcome(__context__)
            }
        }
        impl<__Context__> IsProviderFor<WelcomerComponent, __Context__, ()>
        for UseContext
        where
            __Context__: CanWelcome,
        {}
        impl<__Context__, __Components__, __Path__> Welcomer<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: Welcomer<__Context__>,
        {
            fn welcome(__context__: &__Context__) {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as Welcomer<__Context__>>::welcome(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<WelcomerComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<WelcomerComponent, __Context__, ()>
                + Welcomer<__Context__>,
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
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: Waver<__Context__>,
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
        impl<__Context__> Waver<__Context__> for WaveHand {
            fn wave(__context__: &__Context__) {}
        }
        impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WaveHand {}
        ///Provider `WaveHand` for [`Waver`].
        pub struct WaveHand;
    }
    pub use private::{CanGreet, GreetHello, Greeter, GreeterComponent};
    pub use private::{CanWave, WaveHand, Waver};
    pub use private::{CanWelcome, Welcomer, WelcomerComponent};
    pub mod inside {
        use cgp::prelude::*;
        pub struct Insider;
        impl DelegateComponent<WaverComponent> for Insider {
            type Delegate = super::WaveHand;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<WaverComponent, __Context__, __Params__> for Insider
        where
            super::WaveHand: IsProviderFor<WaverComponent, __Context__, __Params__>,
        {}
    }
}
pub fn in_a_body() {
    pub trait CanJump {
        fn jump(&self);
    }
    impl<__Context__> CanJump for __Context__
    where
        __Context__: Jumper<__Context__>,
    {
        fn jump(&self) {
            <__Context__ as Jumper<__Context__>>::jump(self)
        }
    }
    ///Provider trait for [`CanJump`]. A provider imports this trait's component key, [`JumperComponent`], beside it.
    pub trait Jumper<__Context__>: IsProviderFor<JumperComponent, __Context__, ()> {
        fn jump(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Jumper<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<JumperComponent>
            + IsProviderFor<JumperComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            JumperComponent,
        >>::Delegate: Jumper<__Context__>,
    {
        fn jump(__context__: &__Context__) {
            <<__Provider__ as DelegateComponent<
                JumperComponent,
            >>::Delegate as Jumper<__Context__>>::jump(__context__)
        }
    }
    ///Component marker for [`CanJump`].
    pub struct JumperComponent;
    impl<__Context__> Jumper<__Context__> for UseContext
    where
        __Context__: CanJump,
    {
        fn jump(__context__: &__Context__) {
            <__Context__ as CanJump>::jump(__context__)
        }
    }
    impl<__Context__> IsProviderFor<JumperComponent, __Context__, ()> for UseContext
    where
        __Context__: CanJump,
    {}
    impl<__Context__, __Components__, __Path__> Jumper<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Jumper<__Context__>,
    {
        fn jump(__context__: &__Context__) {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Jumper<__Context__>>::jump(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<JumperComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<JumperComponent, __Context__, ()>
            + Jumper<__Context__>,
    {}
}
pub mod facade {
    pub use crate::parts::Welcomer;
}
pub mod keys {
    use cgp::prelude::*;
    use crate::parts::{GreetHello, WaveHand};
    pub struct App;
    impl DelegateComponent<GreeterComponent> for App {
        type Delegate = GreetHello;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for App
    where
        GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
    {}
    impl DelegateComponent<WaverComponent> for App {
        type Delegate = WaveHand;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<WaverComponent, __Context__, __Params__> for App
    where
        WaveHand: IsProviderFor<WaverComponent, __Context__, __Params__>,
    {}
    impl DelegateComponent<JumperComponent> for App {
        type Delegate = GreetHello;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<JumperComponent, __Context__, __Params__> for App
    where
        GreetHello: IsProviderFor<JumperComponent, __Context__, __Params__>,
    {}
}
pub mod headers {
    use cgp::prelude::*;
    use crate::parts::Welcomer as W;
    impl<__Context__> W<__Context__> for WelcomeByAnotherName {
        fn welcome(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<WComponent, __Context__, ()>
    for WelcomeByAnotherName {}
    ///Provider `WelcomeByAnotherName` for [`W`].
    pub struct WelcomeByAnotherName;
    impl<__Context__> crate::facade::Welcomer<__Context__> for WelcomeThroughFacade {
        fn welcome(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<crate::facade::WelcomerComponent, __Context__, ()>
    for WelcomeThroughFacade {}
    ///Provider `WelcomeThroughFacade` for [`Welcomer`](crate::facade::Welcomer).
    pub struct WelcomeThroughFacade;
}
fn main() {}
