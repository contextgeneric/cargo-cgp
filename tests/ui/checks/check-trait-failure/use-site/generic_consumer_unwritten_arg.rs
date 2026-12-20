//! A generic consumer failing at a call whose arguments write no types: the resolver declines, and
//! the fallback strips rustc's misleading method advice.
//!
//! The dispatch parameter is carried by a variable bound to a field access, so nothing at the call
//! names its type: the span-matching anchors cannot recover it (the bare-marker re-check uses an
//! empty `()` slot, the by-consumer anchor needs a `Self`-only consumer), and the call-site
//! anchor's signature unification has no argument type to consume: the expression typer does not
//! read a field access, whose type only typeck gives, and the emitter can never force typeck. The
//! parameter is seeded as an unknown, every root cause behind the wiring depends on it, and the
//! resolver declines to the fallback. What this fixture pins is the fallback's cleanup: the
//! method-probe artifacts of CGP's `self`-less provider methods (the "this is an associated
//! function, not a method" framing and the actively wrong "use associated function syntax instead"
//! suggestion) are dropped, so the unmet `HasField<Symbol!("separator")>` bound the diagnostic
//! names is the first note a reader meets.
//!
//! CGP error class:
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md
//! (use-site face).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_component(PairFormatter)]
pub trait CanFormatPair<T> {
    fn format_pair(&self, value: T) -> String;
}

#[cgp_auto_getter]
pub trait HasSeparator {
    fn separator(&self) -> &String;
}

#[cgp_impl(new FormatWithSeparator)]
impl PairFormatter<(u32, u64)>
where
    Self: HasSeparator,
{
    fn format_pair(&self, value: (u32, u64)) -> String {
        format!("{}{}{}", value.0, self.separator(), value.1)
    }
}

#[derive(HasField)]
pub struct App {
    // missing `separator` field to trigger the error
    pub dummy: (),
}

delegate_components! {
    App {
        PairFormatterComponent: FormatWithSeparator,
    }
}

fn main() {
    let app = App { dummy: () };
    let pairs = ((1_u32, 2_u64),);
    let pair = pairs.0;
    let _ = app.format_pair(pair);
}
