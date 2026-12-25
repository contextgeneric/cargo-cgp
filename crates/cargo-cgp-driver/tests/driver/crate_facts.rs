//! Tests for which names of the crate the post-processing asks for, over a context that answers in
//! the compiler's place.

use std::cell::RefCell;

use cargo_cgp_driver::emitter_context::BuildMessageCx;
use cargo_cgp_emitter::{
    CanPostprocess as _, CrateFactReader, CrateFactReaderComponent, CrateFacts,
};
use cargo_cgp_postprocess::MessageCxBuilderComponent;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;
use rustc_errors::{DiagInner, Level};

/// A context for a crate that uses CGP, which records whether each question for its names reads the
/// globs' items.
#[derive(HasField, Default)]
struct TestEmitter {
    emitter_core: TestCore,
    asked: RefCell<Vec<bool>>,
}

/// The part of the emitter's core that the post-processing reads.
#[derive(HasField, Default)]
struct TestCore {
    facts: CrateFacts,
}

/// Answers for a crate that uses CGP and has no ambiguous name.
struct WithCgp;

#[cgp_impl(WithCgp)]
impl CrateFactReader for TestEmitter {
    fn read_uses_cgp(&self) -> Option<bool> {
        Some(true)
    }

    fn read_ambiguous_names(&self, read_glob_items: bool) -> Option<AmbiguousNames> {
        self.asked.borrow_mut().push(read_glob_items);
        Some(AmbiguousNames::default())
    }
}

delegate_components! {
    TestEmitter {
        CrateFactReaderComponent: WithCgp,
        MessageCxBuilderComponent: BuildMessageCx,
    }
}

// Property: the post-processing asks for the names that the diagnostic's origin allows. One that
//   the tool left alone can arrive before the HIR exists, so it never has the globs' items read.
#[test]
fn the_postprocessing_asks_for_the_names_of_its_origin() {
    for (origin, read_glob_items) in [(Origin::Untransformed, false), (Origin::Rewritten, true)] {
        let emitter = TestEmitter::default();
        let mut diag = DiagInner::new(Level::Error, "a message");
        emitter.postprocess(&mut diag, origin);
        assert_eq!(*emitter.asked.borrow(), [read_glob_items], "{origin:?}");
    }
}
