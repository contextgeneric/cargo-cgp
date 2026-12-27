//! `#[cgp_fn]` and `#[cgp_impl]` bodies that call an undeclared trait on a value that is not the
//! context, where no annotation or signature gives the type.
//!
//! The values are an `Option` of a parameter, a `String`, what a getter of the context returns, and
//! the context inside another type. `#[uses]` fixes none of them, so the tool leaves rustc's
//! errors, which name the type of each value. It drops only their suggestion of a call without the
//! value, such as `String::greet()`. The provider trait's function is what rustc found, and that
//! call gives it no context.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_fn]
pub fn greet_first<Friend>(&self, friends: &[Friend]) -> u32
where
    Friend: CanGreet,
{
    friends.first().greet()
}

#[cgp_fn]
pub fn greet_text<Friend>(&self, friend: Friend) -> u32
where
    Friend: CanGreet,
{
    String::new().greet() + friend.greet()
}

#[cgp_fn]
#[uses(HasName)]
pub fn greet_name(&self) -> u32 {
    self.name().greet()
}

#[cgp_fn]
pub fn greet_wrapped(&self) -> u32 {
    Some(self).greet()
}

#[cgp_impl(new GreetParts)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) -> u32 {
        self.name().greet() + Some(self).greet()
    }
}

fn main() {}
