//! A provider for a component with two requirements, of which `#[uses]` declares one.
//!
//! The component requires `HasName` and `HasAge` of every context. `GreetHello` declares `HasName`,
//! so only `HasAge` is missing. rustc reports `E0277` on `__Context__: HasAge` at the `#[cgp_impl]`
//! attribute. The tool rewords it as `[CGP-E036]`, which names `HasAge` alone.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

#[cgp_component(Greeter)]
#[extend(HasName, HasAge)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) {}
}

fn main() {}
