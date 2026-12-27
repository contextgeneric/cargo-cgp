//! A provider for a context with a lifetime, which requires a field that borrows for it.
//!
//! The tool names the missing field `note`. It has no help that adds the field, since the tool
//! knows the type without its lifetime, as `&str`, and a struct has to name it: `note: &'a str`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreetWithNote;

#[cgp_provider]
impl<'a> Greeter<View<'a>> for GreetWithNote
where
    View<'a>: HasField<Symbol!("note"), Value = &'a str>,
{
    fn greet(_context: &View<'a>) {}
}

#[derive(HasField)]
pub struct View<'a> {
    pub text: &'a str,
}

delegate_components! { <'a> View<'a> { GreeterComponent: GreetWithNote } }

check_components! { <'a> View<'a> { GreeterComponent } }

fn main() {}
