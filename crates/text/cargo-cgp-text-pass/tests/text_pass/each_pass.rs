//! Tests for the list of passes, over passes that each replace one letter.

use cargo_cgp_text_pass::{EachPass, TextPass, TextPassComponent};
use cgp::core::field::types::Nil;
use cgp::prelude::*;

/// A context without a field, since no pass here reads one.
struct Cx;

/// Replaces `a` by `b`.
#[cgp_impl(new AToB)]
impl TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        text.contains('a').then(|| text.replace('a', "b"))
    }
}

/// Replaces `b` by `c`.
#[cgp_impl(new BToC)]
impl TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        text.contains('b').then(|| text.replace('b', "c"))
    }
}

/// What `Passes` makes of `text`.
fn run<Passes>(text: &str) -> Option<String>
where
    EachPass<Passes>: TextPass<Cx>,
{
    EachPass::<Passes>::recover_text(&Cx, text)
}

// Property: the property of `EachPass`, for a list whose every pass changes the text: each one
// reads what the one before it left, so the order of the list decides the result.
#[test]
fn a_pass_reads_what_the_one_before_it_left() {
    assert_eq!(run::<Product![AToB, BToC]>("a").as_deref(), Some("c"));
    assert_eq!(run::<Product![BToC, AToB]>("ab").as_deref(), Some("bc"));
}

// Property: the property of `EachPass`, for a list where some pass returns `None`: the next one
// then reads the text as it was, and an earlier change is kept.
#[test]
fn a_pass_that_changes_nothing_passes_the_text_on() {
    assert_eq!(run::<Product![BToC, AToB]>("a").as_deref(), Some("b"));
    assert_eq!(run::<Product![AToB, AToB]>("a").as_deref(), Some("b"));
}

// Property: the property of `EachPass`, where no pass returns `Some`: an empty list included, the
// result is `None`.
#[test]
fn no_change_gives_none() {
    assert_eq!(run::<Product![AToB, BToC]>("z"), None);
    assert_eq!(run::<Nil>("a"), None);
}
