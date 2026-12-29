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

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110 CGP-E113

use cgp::prelude::*;

#[cgp_component(WideFormatter)]
pub trait CanFormatWide<Value> {
    fn format(&self, value: Value, width: usize) -> String;
}

#[cgp_component(PlainFormatter)]
pub trait CanFormatPlain<Value> {
    fn format(&self, value: Value) -> String;
}

#[cgp_component(PlainPrinter)]
pub trait CanPrintPlain<Value> {
    fn print(&self, value: Value) -> String;
}

#[cgp_component(WidePrinter)]
pub trait CanPrintWide<Value> {
    fn print(&self, value: Value, width: usize) -> String;
}

#[cgp_impl(new WithSeparator)]
impl PlainFormatter<u32> {
    fn format(&self, _value: u32, #[implicit] separator: &str) -> String {
        separator.to_owned()
    }
}

#[cgp_impl(WithSeparator)]
impl PlainPrinter<u32> {
    fn print(&self, _value: u32, #[implicit] separator: &str) -> String {
        separator.to_owned()
    }
}

#[cgp_component(BellGreeter)]
pub trait CanGreetByBell {
    fn greet(&self) -> String;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self) -> String;
}

#[cgp_component(FlagWaver)]
pub trait CanWaveFlag {
    fn wave(&self) -> String;
}

#[cgp_impl(new WithName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[cgp_impl(WithName)]
impl Waver {
    fn wave(&self, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[derive(HasField)]
pub struct App {
    pub port: u16,
}

delegate_components! {
    App {
        PlainFormatterComponent: WithSeparator,
        PlainPrinterComponent: WithSeparator,
        GreeterComponent: WithName,
        WaverComponent: WithName,
    }
}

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
