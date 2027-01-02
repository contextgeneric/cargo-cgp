#![feature(prelude_import)]
//! A method called where the module does not import a second trait that has it too.
//!
//! `ShowName` serves three types, and reads the field `name` for a `u8` alone. The compiler
//! therefore finds the method `show` before it looks at the argument, and reports the bound that
//! fails for a `u8`. The module `reports` has a component with a method `show` as well. Nothing
//! here imports its trait, so the call cannot mean it, and the block names the missing field rather
//! than wiring for that component.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod reports {
    use cgp::prelude::*;
    pub trait CanShowReport<Report> {
        fn show(&self, report: &Report) -> String;
    }
    impl<__Context__, Report> CanShowReport<Report> for __Context__
    where
        __Context__: ReportShower<__Context__, Report>,
    {
        fn show(&self, report: &Report) -> String {
            <__Context__ as ReportShower<__Context__, Report>>::show(self, report)
        }
    }
    ///Provider trait for [`CanShowReport`]. A provider imports this trait's component key, [`ReportShowerComponent`], beside it.
    pub trait ReportShower<
        __Context__,
        Report,
    >: IsProviderFor<ReportShowerComponent, __Context__, (Report)> {
        fn show(__context__: &__Context__, report: &Report) -> String;
    }
    impl<__Provider__, __Context__, Report> ReportShower<__Context__, Report>
    for __Provider__
    where
        __Provider__: DelegateComponent<ReportShowerComponent>
            + IsProviderFor<ReportShowerComponent, __Context__, (Report)>,
        <__Provider__ as DelegateComponent<
            ReportShowerComponent,
        >>::Delegate: ReportShower<__Context__, Report>,
    {
        fn show(__context__: &__Context__, report: &Report) -> String {
            <<__Provider__ as DelegateComponent<
                ReportShowerComponent,
            >>::Delegate as ReportShower<__Context__, Report>>::show(__context__, report)
        }
    }
    ///Component marker for [`CanShowReport`].
    pub struct ReportShowerComponent;
    impl<__Context__, Report> ReportShower<__Context__, Report> for UseContext
    where
        __Context__: CanShowReport<Report>,
    {
        fn show(__context__: &__Context__, report: &Report) -> String {
            <__Context__ as CanShowReport<Report>>::show(__context__, report)
        }
    }
    impl<__Context__, Report> IsProviderFor<ReportShowerComponent, __Context__, (Report)>
    for UseContext
    where
        __Context__: CanShowReport<Report>,
    {}
    impl<__Context__, Report, __Components__, __Path__> ReportShower<__Context__, Report>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Report)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Report)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Report)>>::Output,
        >>::Delegate: ReportShower<__Context__, Report>,
    {
        fn show(__context__: &__Context__, report: &Report) -> String {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@Report)>>::Output,
            >>::Delegate as ReportShower<__Context__, Report>>::show(__context__, report)
        }
    }
    impl<
        __Context__,
        Report,
        __Components__,
        __Path__,
    > IsProviderFor<ReportShowerComponent, __Context__, (Report)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Report)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Report)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Report)>>::Output,
        >>::Delegate: IsProviderFor<ReportShowerComponent, __Context__, (Report)>
            + ReportShower<__Context__, Report>,
    {}
}
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: Shower<__Context__, Value>,
{
    fn show(&self, value: &Value) -> String {
        <__Context__ as Shower<__Context__, Value>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    Value,
>: IsProviderFor<ShowerComponent, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: &Value) -> String;
}
impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, Value> Shower<__Context__, Value> for UseContext
where
    __Context__: CanShow<Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <__Context__ as CanShow<Value>>::show(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanShow<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Shower<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (Value)>
        + Shower<__Context__, Value>,
{}
impl<__Context__> Shower<__Context__, u8> for ShowName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn show(__context__: &__Context__, _value: &u8) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (u8)> for ShowName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `ShowName` for [`Shower`].
pub struct ShowName;
impl<__Context__> Shower<__Context__, bool> for ShowName {
    fn show(__context__: &__Context__, value: &bool) -> String {
        value.to_string()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (bool)> for ShowName {}
impl<__Context__> Shower<__Context__, char> for ShowName {
    fn show(__context__: &__Context__, value: &char) -> String {
        value.to_string()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (char)> for ShowName {}
pub struct App {
    pub port: u16,
}
impl HasField<Symbol!("port")> for App {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowName: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
pub fn run(app: &App) -> String {
    app.show(&1_u8)
}
fn main() {}
