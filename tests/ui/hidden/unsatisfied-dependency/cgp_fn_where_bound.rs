//! A `#[cgp_fn]` trait required through a `where` **bound**, not called as a method.
//!
//! `#[cgp_fn]` turns a function into a *blanket-impl trait* (`impl<Context> GetName for Context
//! where Self: HasField<Symbol!("name")>`), which is not a CGP component. Besides calling its method
//! directly, such a trait is commonly required as a bound on a generic function
//! (`fn greet_all<Context: GetName>(…)`), so the function works on any context providing it. When
//! that function is called with a context missing the field the trait reads, the failure is an
//! `E0277` on the *call*, and the diagnostic names the blanket trait `GetName` (in the bound and
//! its definition) rather than pointing at any method call on a concrete context.
//!
//! This is the by-bound counterpart of `cgp_fn_use_site.rs` (the direct-call shape). No method call
//! on a local context sits at the failure, so the call-site anchor does not apply; the handle is the
//! call of `greet_all`, a generic function called by its path.
//!
//! The bound-call anchor recovers it: it reads the `where` clause of `greet_all`, and takes the
//! context `App` from the argument `app`, whose type its binding gives. Walking `App: GetName`
//! reaches the missing field, and because `GetName` is not a CGP component the block takes the
//! `[CGP-E003]` code and states the cause, ``missing field `name` on `App` ``, over its tree. The
//! by-blanket-trait use-site anchor, which reads a trait that the diagnostic names in its spans, is
//! tried after it.
//!
//! Left to raw rustc, the error says that `App: GetName` is not satisfied, and its help that
//! `GetName` is not implemented for `App`. Neither names the field, or the `HasField` bound that
//! `GetName` needs.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

use cgp::prelude::*;

/// A `#[cgp_fn]` trait that reads a `name` field from its context.
#[cgp_fn]
pub fn get_name(&self, #[implicit] name: &str) -> String {
    name.to_owned()
}

/// A generic function that requires the trait as a `where` bound rather than calling it on a
/// concrete context.
fn greet_all<Context>(context: &Context) -> String
where
    Context: GetName,
{
    format!("Hello, {}!", context.get_name())
}

#[derive(HasField)]
pub struct App {
    // The `name` field is missing, so `App` does not satisfy `GetName`.
    pub locale: String,
}

fn run(app: &App) -> String {
    greet_all(app)
}

fn main() {}
