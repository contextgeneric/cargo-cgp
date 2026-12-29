//! A method called where the module does not import a second trait that has it too.
//!
//! `ShowName` serves three types, and reads the field `name` for a `u8` alone. The compiler
//! therefore finds the method `show` before it looks at the argument, and reports the bound that
//! fails for a `u8`. The module `reports` has a component with a method `show` as well. Nothing
//! here imports its trait, so the call cannot mean it, and the block names the missing field rather
//! than wiring for that component.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

pub mod reports {
    use cgp::prelude::*;

    #[cgp_component(ReportShower)]
    pub trait CanShowReport<Report> {
        fn show(&self, report: &Report) -> String;
    }
}

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowName)]
impl Shower<u8> {
    fn show(&self, _value: &u8, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[cgp_impl(ShowName)]
impl Shower<bool> {
    fn show(&self, value: &bool) -> String {
        value.to_string()
    }
}

#[cgp_impl(ShowName)]
impl Shower<char> {
    fn show(&self, value: &char) -> String {
        value.to_string()
    }
}

#[derive(HasField)]
pub struct App {
    pub port: u16,
}

delegate_components! {
    App {
        ShowerComponent: ShowName,
    }
}

pub fn run(app: &App) -> String {
    app.show(&1_u8)
}

fn main() {}
