//! A wrong `?` inside an argument that fails for a CGP reason.
//!
//! `App` has no `name` field, so it cannot be greeted, and rustc puts that error on the whole
//! argument of `greet_guest`. The `?` inside the argument is a mistake of its own: it is on an
//! `Option` in a function that returns a `Result`, and in a function that returns `()`. rustc puts
//! such an error on the `?` alone. Fixing the field leaves it, so both errors must show in each
//! function. An error that only follows from a failed call stands around that call instead, as in
//! `cascade_after_use_site`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub port: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

#[derive(HasField)]
pub struct Shop {
    pub port: String,
}

delegate_components! {
    Shop {
        GreeterComponent: GreetHello,
    }
}

fn greet_guest<Context: CanGreet>(context: Context) -> String {
    context.greet()
}

fn find_app() -> Option<App> {
    None
}

fn open_shop() -> Result<Shop, String> {
    Err("closed".to_owned())
}

pub fn option_in_result() -> Result<String, String> {
    Ok(greet_guest(find_app()?))
}

pub fn result_in_unit() {
    println!("{}", greet_guest(open_shop()?));
}

fn main() {}
