#![feature(prelude_import)]
//! Methods that two traits in scope have, where the call and the context tell which one is meant.
//!
//! Each function calls a method of a wired component whose provider lacks something, and a second
//! component has a method of the same name. The order in which the program defines the two traits
//! must not matter, so the first two cases come in both orders:
//!
//! - `by_arguments` passes one argument, and the other trait's method takes two.
//! - `by_wiring` calls a method that both traits declare alike, and `App` wires one of them.
//! - `argument_without_a_type` passes a value whose type the tool cannot read. The wired component
//!   depends on that type, so the tool gives no cause, and rustc's error stays. It must not take
//!   the other trait instead.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanFormatWide<Value> {
    fn format(&self, value: Value, width: usize) -> String;
}
impl<__Context__, Value> CanFormatWide<Value> for __Context__
where
    __Context__: WideFormatter<__Context__, Value>,
{
    fn format(&self, value: Value, width: usize) -> String {
        <__Context__ as WideFormatter<__Context__, Value>>::format(self, value, width)
    }
}
///Provider trait for [`CanFormatWide`]. A provider imports this trait's component key, [`WideFormatterComponent`], beside it.
pub trait WideFormatter<
    __Context__,
    Value,
>: IsProviderFor<WideFormatterComponent, __Context__, (Value)> {
    fn format(__context__: &__Context__, value: Value, width: usize) -> String;
}
impl<__Provider__, __Context__, Value> WideFormatter<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<WideFormatterComponent>
        + IsProviderFor<WideFormatterComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        WideFormatterComponent,
    >>::Delegate: WideFormatter<__Context__, Value>,
{
    fn format(__context__: &__Context__, value: Value, width: usize) -> String {
        <<__Provider__ as DelegateComponent<
            WideFormatterComponent,
        >>::Delegate as WideFormatter<
            __Context__,
            Value,
        >>::format(__context__, value, width)
    }
}
///Component marker for [`CanFormatWide`].
pub struct WideFormatterComponent;
impl<__Context__, Value> WideFormatter<__Context__, Value> for UseContext
where
    __Context__: CanFormatWide<Value>,
{
    fn format(__context__: &__Context__, value: Value, width: usize) -> String {
        <__Context__ as CanFormatWide<Value>>::format(__context__, value, width)
    }
}
impl<__Context__, Value> IsProviderFor<WideFormatterComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanFormatWide<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> WideFormatter<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: WideFormatter<__Context__, Value>,
{
    fn format(__context__: &__Context__, value: Value, width: usize) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as WideFormatter<
            __Context__,
            Value,
        >>::format(__context__, value, width)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<WideFormatterComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<WideFormatterComponent, __Context__, (Value)>
        + WideFormatter<__Context__, Value>,
{}
pub trait CanFormatPlain<Value> {
    fn format(&self, value: Value) -> String;
}
impl<__Context__, Value> CanFormatPlain<Value> for __Context__
where
    __Context__: PlainFormatter<__Context__, Value>,
{
    fn format(&self, value: Value) -> String {
        <__Context__ as PlainFormatter<__Context__, Value>>::format(self, value)
    }
}
///Provider trait for [`CanFormatPlain`]. A provider imports this trait's component key, [`PlainFormatterComponent`], beside it.
pub trait PlainFormatter<
    __Context__,
    Value,
>: IsProviderFor<PlainFormatterComponent, __Context__, (Value)> {
    fn format(__context__: &__Context__, value: Value) -> String;
}
impl<__Provider__, __Context__, Value> PlainFormatter<__Context__, Value>
for __Provider__
where
    __Provider__: DelegateComponent<PlainFormatterComponent>
        + IsProviderFor<PlainFormatterComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        PlainFormatterComponent,
    >>::Delegate: PlainFormatter<__Context__, Value>,
{
    fn format(__context__: &__Context__, value: Value) -> String {
        <<__Provider__ as DelegateComponent<
            PlainFormatterComponent,
        >>::Delegate as PlainFormatter<__Context__, Value>>::format(__context__, value)
    }
}
///Component marker for [`CanFormatPlain`].
pub struct PlainFormatterComponent;
impl<__Context__, Value> PlainFormatter<__Context__, Value> for UseContext
where
    __Context__: CanFormatPlain<Value>,
{
    fn format(__context__: &__Context__, value: Value) -> String {
        <__Context__ as CanFormatPlain<Value>>::format(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<PlainFormatterComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanFormatPlain<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> PlainFormatter<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: PlainFormatter<__Context__, Value>,
{
    fn format(__context__: &__Context__, value: Value) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as PlainFormatter<__Context__, Value>>::format(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<PlainFormatterComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<PlainFormatterComponent, __Context__, (Value)>
        + PlainFormatter<__Context__, Value>,
{}
pub trait CanPrintPlain<Value> {
    fn print(&self, value: Value) -> String;
}
impl<__Context__, Value> CanPrintPlain<Value> for __Context__
where
    __Context__: PlainPrinter<__Context__, Value>,
{
    fn print(&self, value: Value) -> String {
        <__Context__ as PlainPrinter<__Context__, Value>>::print(self, value)
    }
}
///Provider trait for [`CanPrintPlain`]. A provider imports this trait's component key, [`PlainPrinterComponent`], beside it.
pub trait PlainPrinter<
    __Context__,
    Value,
>: IsProviderFor<PlainPrinterComponent, __Context__, (Value)> {
    fn print(__context__: &__Context__, value: Value) -> String;
}
impl<__Provider__, __Context__, Value> PlainPrinter<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<PlainPrinterComponent>
        + IsProviderFor<PlainPrinterComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        PlainPrinterComponent,
    >>::Delegate: PlainPrinter<__Context__, Value>,
{
    fn print(__context__: &__Context__, value: Value) -> String {
        <<__Provider__ as DelegateComponent<
            PlainPrinterComponent,
        >>::Delegate as PlainPrinter<__Context__, Value>>::print(__context__, value)
    }
}
///Component marker for [`CanPrintPlain`].
pub struct PlainPrinterComponent;
impl<__Context__, Value> PlainPrinter<__Context__, Value> for UseContext
where
    __Context__: CanPrintPlain<Value>,
{
    fn print(__context__: &__Context__, value: Value) -> String {
        <__Context__ as CanPrintPlain<Value>>::print(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<PlainPrinterComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanPrintPlain<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> PlainPrinter<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: PlainPrinter<__Context__, Value>,
{
    fn print(__context__: &__Context__, value: Value) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as PlainPrinter<__Context__, Value>>::print(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<PlainPrinterComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<PlainPrinterComponent, __Context__, (Value)>
        + PlainPrinter<__Context__, Value>,
{}
pub trait CanPrintWide<Value> {
    fn print(&self, value: Value, width: usize) -> String;
}
impl<__Context__, Value> CanPrintWide<Value> for __Context__
where
    __Context__: WidePrinter<__Context__, Value>,
{
    fn print(&self, value: Value, width: usize) -> String {
        <__Context__ as WidePrinter<__Context__, Value>>::print(self, value, width)
    }
}
///Provider trait for [`CanPrintWide`]. A provider imports this trait's component key, [`WidePrinterComponent`], beside it.
pub trait WidePrinter<
    __Context__,
    Value,
>: IsProviderFor<WidePrinterComponent, __Context__, (Value)> {
    fn print(__context__: &__Context__, value: Value, width: usize) -> String;
}
impl<__Provider__, __Context__, Value> WidePrinter<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<WidePrinterComponent>
        + IsProviderFor<WidePrinterComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        WidePrinterComponent,
    >>::Delegate: WidePrinter<__Context__, Value>,
{
    fn print(__context__: &__Context__, value: Value, width: usize) -> String {
        <<__Provider__ as DelegateComponent<
            WidePrinterComponent,
        >>::Delegate as WidePrinter<
            __Context__,
            Value,
        >>::print(__context__, value, width)
    }
}
///Component marker for [`CanPrintWide`].
pub struct WidePrinterComponent;
impl<__Context__, Value> WidePrinter<__Context__, Value> for UseContext
where
    __Context__: CanPrintWide<Value>,
{
    fn print(__context__: &__Context__, value: Value, width: usize) -> String {
        <__Context__ as CanPrintWide<Value>>::print(__context__, value, width)
    }
}
impl<__Context__, Value> IsProviderFor<WidePrinterComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanPrintWide<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> WidePrinter<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: WidePrinter<__Context__, Value>,
{
    fn print(__context__: &__Context__, value: Value, width: usize) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as WidePrinter<
            __Context__,
            Value,
        >>::print(__context__, value, width)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<WidePrinterComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<WidePrinterComponent, __Context__, (Value)>
        + WidePrinter<__Context__, Value>,
{}
impl<__Context__> PlainFormatter<__Context__, u32> for WithSeparator
where
    __Context__: HasField<Symbol!("separator"), Value: ::core::convert::AsRef<str>>,
{
    fn format(__context__: &__Context__, _value: u32) -> String {
        let separator: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("separator")>,
            ),
        );
        separator.to_owned()
    }
}
impl<__Context__> IsProviderFor<PlainFormatterComponent, __Context__, (u32)>
for WithSeparator
where
    __Context__: HasField<Symbol!("separator"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `WithSeparator` for [`PlainFormatter`].
pub struct WithSeparator;
impl<__Context__> PlainPrinter<__Context__, u32> for WithSeparator
where
    __Context__: HasField<Symbol!("separator"), Value: ::core::convert::AsRef<str>>,
{
    fn print(__context__: &__Context__, _value: u32) -> String {
        let separator: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("separator")>,
            ),
        );
        separator.to_owned()
    }
}
impl<__Context__> IsProviderFor<PlainPrinterComponent, __Context__, (u32)>
for WithSeparator
where
    __Context__: HasField<Symbol!("separator"), Value: ::core::convert::AsRef<str>>,
{}
pub trait CanGreetByBell {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreetByBell for __Context__
where
    __Context__: BellGreeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as BellGreeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreetByBell`]. A provider imports this trait's component key, [`BellGreeterComponent`], beside it.
pub trait BellGreeter<
    __Context__,
>: IsProviderFor<BellGreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> BellGreeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<BellGreeterComponent>
        + IsProviderFor<BellGreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BellGreeterComponent,
    >>::Delegate: BellGreeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            BellGreeterComponent,
        >>::Delegate as BellGreeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreetByBell`].
pub struct BellGreeterComponent;
impl<__Context__> BellGreeter<__Context__> for UseContext
where
    __Context__: CanGreetByBell,
{
    fn greet(__context__: &__Context__) -> String {
        <__Context__ as CanGreetByBell>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<BellGreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreetByBell,
{}
impl<__Context__, __Components__, __Path__> BellGreeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BellGreeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BellGreeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BellGreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BellGreeterComponent, __Context__, ()>
        + BellGreeter<__Context__>,
{}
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
pub trait CanWave {
    fn wave(&self) -> String;
}
impl<__Context__> CanWave for __Context__
where
    __Context__: Waver<__Context__>,
{
    fn wave(&self) -> String {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
    fn wave(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WaverComponent>
        + IsProviderFor<WaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaverComponent>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) -> String {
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
    fn wave(__context__: &__Context__) -> String {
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
    fn wave(__context__: &__Context__) -> String {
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
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
pub trait CanWaveFlag {
    fn wave(&self) -> String;
}
impl<__Context__> CanWaveFlag for __Context__
where
    __Context__: FlagWaver<__Context__>,
{
    fn wave(&self) -> String {
        <__Context__ as FlagWaver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWaveFlag`]. A provider imports this trait's component key, [`FlagWaverComponent`], beside it.
pub trait FlagWaver<__Context__>: IsProviderFor<FlagWaverComponent, __Context__, ()> {
    fn wave(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> FlagWaver<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FlagWaverComponent>
        + IsProviderFor<FlagWaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FlagWaverComponent,
    >>::Delegate: FlagWaver<__Context__>,
{
    fn wave(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            FlagWaverComponent,
        >>::Delegate as FlagWaver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWaveFlag`].
pub struct FlagWaverComponent;
impl<__Context__> FlagWaver<__Context__> for UseContext
where
    __Context__: CanWaveFlag,
{
    fn wave(__context__: &__Context__) -> String {
        <__Context__ as CanWaveFlag>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<FlagWaverComponent, __Context__, ()> for UseContext
where
    __Context__: CanWaveFlag,
{}
impl<__Context__, __Components__, __Path__> FlagWaver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: FlagWaver<__Context__>,
{
    fn wave(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as FlagWaver<__Context__>>::wave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FlagWaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FlagWaverComponent, __Context__, ()>
        + FlagWaver<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for WithName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn greet(__context__: &__Context__) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for WithName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `WithName` for [`Greeter`].
pub struct WithName;
impl<__Context__> Waver<__Context__> for WithName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn wave(__context__: &__Context__) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WithName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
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
impl DelegateComponent<PlainFormatterComponent> for App {
    type Delegate = WithSeparator;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PlainFormatterComponent, __Context__, __Params__> for App
where
    WithSeparator: IsProviderFor<PlainFormatterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<PlainPrinterComponent> for App {
    type Delegate = WithSeparator;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PlainPrinterComponent, __Context__, __Params__> for App
where
    WithSeparator: IsProviderFor<PlainPrinterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = WithName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    WithName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WaverComponent> for App {
    type Delegate = WithName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for App
where
    WithName: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
pub fn by_arguments(app: &App) {
    let _ = app.format(1_u32);
    let _ = app.print(1_u32);
}
pub fn by_wiring(app: &App) {
    let _ = app.greet();
    let _ = app.wave();
}
pub fn argument_without_a_type(app: &App) {
    let values = (1_u32,);
    let value = values.0;
    let _ = app.print(value);
}
fn main() {}
