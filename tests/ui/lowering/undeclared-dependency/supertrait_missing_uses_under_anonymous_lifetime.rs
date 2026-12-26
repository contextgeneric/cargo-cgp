//! A provider that leaves the lifetime of its component without a name, as `Keeper<'_, K>`.
//!
//! The component requires `TagFor<&'a K>` of the context. The provider has no name for that
//! lifetime, so the help writes `#[uses(TagFor<&K>)]`, which gives an `E0637`. The fix is to name
//! the lifetime, as `impl<'a, K: 'a> Keeper<'a, K>`, and to declare `TagFor<&'a K>`. Nothing says
//! so.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<T> {}

#[cgp_component(Keeper)]
#[extend(TagFor<&'a K>)]
pub trait CanKeep<'a, K: 'a> {
    fn keep(&self, value: &'a K);
}

#[cgp_impl(new KeepNothing)]
impl<K> Keeper<'_, K> {
    fn keep(&self, _value: &K) {}
}

fn main() {}
