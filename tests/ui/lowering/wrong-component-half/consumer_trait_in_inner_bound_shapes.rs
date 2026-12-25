//! Bounds that name a consumer trait, in the shape of an inner provider's bound and beside it.
//!
//! `GreetBoth` names `CanGreet` as the second trait of its inner bound, among bounds of other
//! kinds, and `MapThrough` writes the context in a `where` clause, with an associated type that the
//! help keeps. Both are `[CGP-E034]`. The others keep rustc's `E0107`. The first argument of
//! `GreetWritten`'s bound is no context, `GreetBoxed` bounds `Box<Inner>` and no parameter, and the
//! header of `MapExplicit` names its context, so the tool does not know it as a `#[cgp_impl]`.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E034

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Farewell)]
pub trait CanLeave {
    fn leave(&self);
}

#[cgp_component(Mapper)]
pub trait CanMap<Input> {
    type Output;

    fn map(&self, input: Input) -> Self::Output;
}

#[cgp_impl(new GreetBoth<'a, 'b, Inner>)]
#[use_provider(Inner: Farewell + CanGreet)]
impl<'a, 'b, Inner> Greeter
where
    'b: 'a,
    Inner: 'static + Clone,
    Vec<Inner>: Clone,
{
    fn greet(&self) {}
}

#[cgp_impl(new MapThrough<Inner>)]
impl<Inner, Input> Mapper<Input>
where
    Inner: CanMap<Self, Input, Output = u32>,
{
    type Output = u32;

    fn map(&self, _input: Input) -> u32 {
        1
    }
}

#[cgp_impl(new GreetWritten<Inner>)]
impl<Inner> Greeter
where
    Inner: CanGreet<u32>,
{
    fn greet(&self) {}
}

#[cgp_impl(new GreetBoxed<Inner>)]
impl<Inner> Greeter
where
    Box<Inner>: CanGreet<Self>,
{
    fn greet(&self) {}
}

#[cgp_impl(new MapExplicit<Inner>)]
#[use_provider(Inner: CanMap<Input>)]
impl<Context, Inner, Input> Mapper<Input> for Context {
    type Output = u32;

    fn map(&self, _input: Input) -> u32 {
        1
    }
}

fn main() {}
