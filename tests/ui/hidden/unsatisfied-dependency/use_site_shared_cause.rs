//! Every consumer a use-site failure names gets its chain, sharing one root cause.
//!
//! `App` wires two independent components (`CanGreet` and `CanBidFarewell`), whose providers each
//! read the same `name` field through `HasName`, and `App` does not have that field. Calling either
//! method fails as a use-site `E0599`. The call sits on a field access, which the call-site anchor
//! does not type. The use-site anchor reads it instead and walks *every* component the context
//! wires, so both fail and both are named in the `[CGP-E001]` header.
//!
//! Pins that both then appear in the note. The anchor unions the two walks' causes, which name one
//! shared leaf, and `Causes::union` folds them into a single cause holding *both* routes, where
//! de-duplicating by leaf and discarding the duplicate's paths would leave the header promising two
//! failing consumers and the note accounting for one. The two chains converge on the shared
//! `HasName` hop, so the second `(*)`-truncates there. The note draws the two chains as the
//! branches of one root branch. The check-entry counterpart of this shape is `parallel_consumers`.
//!
//! CGP error class:
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetWithName)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

#[cgp_component(Farewell)]
pub trait CanBidFarewell {
    fn farewell(&self) -> String;
}

#[cgp_impl(new FarewellWithName)]
#[uses(HasName)]
impl Farewell {
    fn farewell(&self) -> String {
        format!("Goodbye, {}!", self.name())
    }
}

// No `name` field, so both wired providers fail on the one shared cause.
#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        GreeterComponent: GreetWithName,
        FarewellComponent: FarewellWithName,
    }
}

pub struct Holder {
    pub app: App,
}

fn main() {
    let holder = Holder { app: App { age: 8 } };

    // No `check_components!` block, so the failure surfaces here: the use-site anchor.
    let _ = holder.app.greet();
}
