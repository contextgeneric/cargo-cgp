//! Requirements over every lifetime, in methods that need them for a lifetime without a name.
//!
//! rustc writes the bound for such a lifetime as `TagFor<&str>` or `CanBorrow<'_>`. The
//! declarations `for<'b> TagFor<&'b str>` and `for<'b> CanBorrow<'b>` hold for it too, so one
//! `[CGP-E036]` for each provider stands for all of its errors.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<T: ?Sized> {}

pub trait CanBorrow<'a> {}

pub struct Tagged<'a, T: TagFor<&'a str>>(pub &'a str, pub T);

pub struct Borrowed<'a, T: CanBorrow<'a>>(pub &'a str, pub T);

#[cgp_component(Greeter)]
#[extend(for<'b> TagFor<&'b str>, for<'b> CanBorrow<'b>)]
pub trait CanGreet {
    fn greet(&self, name: &str);
}

#[cgp_impl(new GreetTagged)]
impl Greeter {
    fn greet(&self, _name: &str) {
        let _tagged: Option<Tagged<'_, Self>> = None;
    }
}

#[cgp_impl(new GreetBorrowed)]
impl Greeter {
    fn greet(&self, _name: &str) {
        let _borrowed: Option<Borrowed<'_, Self>> = None;
    }
}

#[cgp_impl(new GreetByCall)]
impl Greeter {
    fn greet(&self, name: &str) {
        fn tag<'a, T: TagFor<&'a str>>(_context: &T, _name: &'a str) {}
        tag(self, name)
    }
}

fn main() {}
