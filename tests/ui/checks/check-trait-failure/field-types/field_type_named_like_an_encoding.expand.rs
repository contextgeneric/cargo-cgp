#![feature(prelude_import)]
//! Fields of another type than a provider requires, where the required types are structs of the
//! program whose names end in the names of CGP's encodings.
//!
//! `MyPathCons` ends in `PathCons`, the cell of a type-level path, and `MySymbol` in `Symbol`, a
//! type-level string. The tool writes the encodings back in their readable form over the text of a
//! message, and only where the name stands alone. The messages therefore show each struct as the
//! program writes it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::marker::PhantomData;
use cgp::core::field::types::Nil;
use cgp::prelude::*;
pub struct MyPathCons<A, B>(pub PhantomData<(A, B)>);
pub struct MySymbol<const N: usize, T>(pub PhantomData<T>);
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
    __Context__: HasField<Symbol!("name"), Value = MyPathCons<u8, Nil>>,
{
    fn greet(__context__: &__Context__) {
        let name: &MyPathCons<u8, Nil> = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("name")>,
        );
        let _ = name;
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello
where
    __Context__: HasField<Symbol!("name"), Value = MyPathCons<u8, Nil>>,
{}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub trait CanLabel {
    fn label(&self);
}
impl<__Context__> CanLabel for __Context__
where
    __Context__: Labeler<__Context__>,
{
    fn label(&self) {
        <__Context__ as Labeler<__Context__>>::label(self)
    }
}
///Provider trait for [`CanLabel`]. A provider imports this trait's component key, [`LabelerComponent`], beside it.
pub trait Labeler<__Context__>: IsProviderFor<LabelerComponent, __Context__, ()> {
    fn label(__context__: &__Context__);
}
impl<__Provider__, __Context__> Labeler<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LabelerComponent>
        + IsProviderFor<LabelerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LabelerComponent,
    >>::Delegate: Labeler<__Context__>,
{
    fn label(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            LabelerComponent,
        >>::Delegate as Labeler<__Context__>>::label(__context__)
    }
}
///Component marker for [`CanLabel`].
pub struct LabelerComponent;
impl<__Context__> Labeler<__Context__> for UseContext
where
    __Context__: CanLabel,
{
    fn label(__context__: &__Context__) {
        <__Context__ as CanLabel>::label(__context__)
    }
}
impl<__Context__> IsProviderFor<LabelerComponent, __Context__, ()> for UseContext
where
    __Context__: CanLabel,
{}
impl<__Context__, __Components__, __Path__> Labeler<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Labeler<__Context__>,
{
    fn label(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Labeler<__Context__>>::label(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LabelerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LabelerComponent, __Context__, ()>
        + Labeler<__Context__>,
{}
impl<__Context__> Labeler<__Context__> for PrintLabel
where
    __Context__: HasField<Symbol!("label"), Value = MySymbol<0, Nil>>,
{
    fn label(__context__: &__Context__) {
        let label: &MySymbol<0, Nil> = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("label")>,
        );
        let _ = label;
    }
}
impl<__Context__> IsProviderFor<LabelerComponent, __Context__, ()> for PrintLabel
where
    __Context__: HasField<Symbol!("label"), Value = MySymbol<0, Nil>>,
{}
///Provider `PrintLabel` for [`Labeler`].
pub struct PrintLabel;
pub struct App {
    pub name: u32,
    pub label: u32,
}
impl HasField<Symbol!("name")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl HasField<Symbol!("label")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &Self::Value {
        &self.label
    }
}
impl HasFieldMut<Symbol!("label")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &mut Self::Value {
        &mut self.label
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
impl DelegateComponent<LabelerComponent> for App {
    type Delegate = PrintLabel;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelerComponent, __Context__, __Params__> for App
where
    PrintLabel: IsProviderFor<LabelerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
impl __CheckApp<LabelerComponent, ()> for App {}
fn main() {}
