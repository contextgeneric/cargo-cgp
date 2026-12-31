#![feature(prelude_import)]
//! A method of a component whose own bound fails for an argument, a context beside the receiver.
//!
//! `Host` is wired in full, and `visit` and `visit_any` ask their guest for `CanGreet`. `Guest`
//! lacks the field that its provider of `Greeter` reads, and `Stranger` has no provider at all. So
//! each block is about the guest, and names what it lacks for `CanGreet`. The component of the
//! called method is no cause, since the guest never needs it.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
impl<__Context__> Greeter<__Context__> for GreetByName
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
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetByName` for [`Greeter`].
pub struct GreetByName;
pub trait CanVisit {
    fn visit<Other: CanGreet>(&self, guest: &Other);
    fn visit_any(&self, guest: &impl CanGreet);
}
impl<__Context__> CanVisit for __Context__
where
    __Context__: Visitor<__Context__>,
{
    fn visit<Other: CanGreet>(&self, guest: &Other) {
        <__Context__ as Visitor<__Context__>>::visit::<Other>(self, guest)
    }
    fn visit_any(&self, guest: &impl CanGreet) {
        <__Context__ as Visitor<__Context__>>::visit_any(self, guest)
    }
}
///Provider trait for [`CanVisit`]. A provider imports this trait's component key, [`VisitorComponent`], beside it.
pub trait Visitor<__Context__>: IsProviderFor<VisitorComponent, __Context__, ()> {
    fn visit<Other: CanGreet>(__context__: &__Context__, guest: &Other);
    fn visit_any(__context__: &__Context__, guest: &impl CanGreet);
}
impl<__Provider__, __Context__> Visitor<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<VisitorComponent>
        + IsProviderFor<VisitorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        VisitorComponent,
    >>::Delegate: Visitor<__Context__>,
{
    fn visit<Other: CanGreet>(__context__: &__Context__, guest: &Other) {
        <<__Provider__ as DelegateComponent<
            VisitorComponent,
        >>::Delegate as Visitor<__Context__>>::visit::<Other>(__context__, guest)
    }
    fn visit_any(__context__: &__Context__, guest: &impl CanGreet) {
        <<__Provider__ as DelegateComponent<
            VisitorComponent,
        >>::Delegate as Visitor<__Context__>>::visit_any(__context__, guest)
    }
}
///Component marker for [`CanVisit`].
pub struct VisitorComponent;
impl<__Context__> Visitor<__Context__> for UseContext
where
    __Context__: CanVisit,
{
    fn visit<Other: CanGreet>(__context__: &__Context__, guest: &Other) {
        <__Context__ as CanVisit>::visit::<Other>(__context__, guest)
    }
    fn visit_any(__context__: &__Context__, guest: &impl CanGreet) {
        <__Context__ as CanVisit>::visit_any(__context__, guest)
    }
}
impl<__Context__> IsProviderFor<VisitorComponent, __Context__, ()> for UseContext
where
    __Context__: CanVisit,
{}
impl<__Context__, __Components__, __Path__> Visitor<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Visitor<__Context__>,
{
    fn visit<Other: CanGreet>(__context__: &__Context__, guest: &Other) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Visitor<__Context__>>::visit::<Other>(__context__, guest)
    }
    fn visit_any(__context__: &__Context__, guest: &impl CanGreet) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Visitor<__Context__>>::visit_any(__context__, guest)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<VisitorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<VisitorComponent, __Context__, ()>
        + Visitor<__Context__>,
{}
impl<__Context__> Visitor<__Context__> for GreetGuest {
    fn visit<Other: CanGreet>(__context__: &__Context__, guest: &Other) {
        guest.greet();
    }
    fn visit_any(__context__: &__Context__, guest: &impl CanGreet) {
        guest.greet();
    }
}
impl<__Context__> IsProviderFor<VisitorComponent, __Context__, ()> for GreetGuest {}
///Provider `GreetGuest` for [`Visitor`].
pub struct GreetGuest;
pub struct Host;
impl DelegateComponent<VisitorComponent> for Host {
    type Delegate = GreetGuest;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<VisitorComponent, __Context__, __Params__> for Host
where
    GreetGuest: IsProviderFor<VisitorComponent, __Context__, __Params__>,
{}
pub struct Guest {
    pub age: u8,
}
impl HasField<Symbol!("age")> for Guest {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl HasFieldMut<Symbol!("age")> for Guest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &mut Self::Value {
        &mut self.age
    }
}
impl DelegateComponent<GreeterComponent> for Guest {
    type Delegate = GreetByName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Guest
where
    GreetByName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Stranger;
pub fn run(host: &Host, guest: &Guest, stranger: &Stranger) {
    host.visit(guest);
    host.visit_any(stranger);
}
fn main() {}
