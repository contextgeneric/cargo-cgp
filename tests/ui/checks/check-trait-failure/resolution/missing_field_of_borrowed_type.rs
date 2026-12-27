//! A provider for a context with a lifetime, which requires a field that borrows for it.
//!
//! The tool names the missing field `note`. Its help writes the type as `&str`, without the
//! lifetime, which a struct cannot do. The field to add is `note: &'a str`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
