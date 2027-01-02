#![feature(prelude_import)]
//! A consumer method called on a type that dereferences to a context.
//!
//! `Guard` wires nothing and dereferences to `App`, whose provider needs the field `name` that
//! `App` lacks. The call means the trait of `App`. The tool keeps rustc's error, which finds no
//! method and never names the field. The output must not ask to wire `Guard`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod greeting {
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
    impl<__Context__> Greeter<__Context__> for GreetHello
    where
        __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
    {
        fn greet(__context__: &__Context__) {
            let name: &str = ::core::convert::AsRef::as_ref(
                HasField::get_field(
                    __context__,
                    ::core::marker::PhantomData::<Symbol!("name")>,
                ),
            );
            {
                ::std::io::_print(format_args!("Hello, {0}!\n", name));
            };
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello
    where
        __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
    {}
    ///Provider `GreetHello` for [`Greeter`].
    pub struct GreetHello;
}
use core::ops::Deref;
use cgp::prelude::*;
use crate::greeting::{CanGreet, GreetHello, GreeterComponent};
pub struct App {
    pub age: u8,
}
impl HasField<Symbol!("age")> for App {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl HasFieldMut<Symbol!("age")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &mut Self::Value {
        &mut self.age
    }
}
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
pub struct Guard {
    pub app: App,
}
impl Deref for Guard {
    type Target = App;
    fn deref(&self) -> &App {
        &self.app
    }
}
fn main() {
    let guard = Guard { app: App { age: 1 } };
    guard.greet();
}
