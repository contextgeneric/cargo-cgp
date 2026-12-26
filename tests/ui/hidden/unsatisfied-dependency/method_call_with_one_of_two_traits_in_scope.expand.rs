#![feature(prelude_import)]
//! A method that two traits have, called where one of the traits is imported.
//!
//! The call can only mean `Greet`, which reads the field `nick` that `App` lacks. The tool keeps
//! rustc's error, which finds no method and lists both traits. The output should name the field
//! `nick`, and not the field `name` that `CanGreet` leads to.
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
            __Context__::greet(self)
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
            <__Provider__ as DelegateComponent<
                GreeterComponent,
            >>::Delegate::greet(__context__)
        }
    }
    ///Component marker for [`CanGreet`].
    pub struct GreeterComponent;
    impl<__Context__> Greeter<__Context__> for UseContext
    where
        __Context__: CanGreet,
    {
        fn greet(__context__: &__Context__) {
            __Context__::greet(__context__)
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
            <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
    impl<__Context__> Greeter<__Context__> for GreetName
    where
        __Context__: HasField<
            Symbol!("name"),
            Value: ::core::convert::AsRef<str> + 'static,
        >,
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
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetName
    where
        __Context__: HasField<
            Symbol!("name"),
            Value: ::core::convert::AsRef<str> + 'static,
        >,
    {}
    ///Provider `GreetName` for [`Greeter`].
    pub struct GreetName;
}
pub mod nicknames {
    use cgp::prelude::*;
    ///The trait for the `greet` operation.
    pub trait Greet {
        ///The `greet` operation.
        fn greet(&self);
    }
    impl<__Context__> Greet for __Context__
    where
        Self: HasField<Symbol!("nick"), Value: ::core::convert::AsRef<str> + 'static>,
    {
        fn greet(&self) {
            let nick: &str = ::core::convert::AsRef::as_ref(
                HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("nick")>),
            );
            {
                ::std::io::_print(format_args!("Hi, {0}!\n", nick));
            };
        }
    }
}
use cgp::prelude::*;
use crate::greeting::{GreetName, GreeterComponent};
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
    type Delegate = GreetName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
fn main() {
    use nicknames::Greet;
    App { age: 1 }.greet();
}
