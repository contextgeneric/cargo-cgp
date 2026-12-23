//! The facts about the crate the emitter reads from the compiler once it can answer, and the edits
//! of a diagnostic that depend on them.

use std::cell::OnceCell;
use std::sync::{Arc, LazyLock};

use cargo_cgp_error_processing::Origin;
use cargo_cgp_strip_paths::AmbiguousNames;
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_span::source_map::SourceMap;

use crate::emitter::attribute_splice::drop_attribute_splices;
use crate::emitter::core_field::CoreField;
use crate::emitter::edit::postprocess_diag;
use crate::emitter::generated_names::drop_generated_names;

/// No ambiguous names, for a message post-processed before the compiler can say which names are
/// ambiguous, which strips every qualifier.
pub static EMPTY_AMBIGUOUS_NAMES: LazyLock<AmbiguousNames> = LazyLock::new(AmbiguousNames::default);

/// Asking the compiler about the crate being compiled. An answer of `None` means that the compiler
/// cannot give one yet, as during parsing and name resolution.
#[cgp_component(CrateFactReader)]
pub trait CanReadCrateFacts {
    /// Whether the crate uses CGP.
    fn read_uses_cgp(&self) -> Option<bool>;

    /// The type names that name more than one item: the glob-imported names, with the items that
    /// the globs bring in under each when `read_glob_items` is set.
    ///
    /// Precondition: `read_glob_items` is set only once the HIR is built, since reading the items
    /// would force the compiler to build it under the emitter.
    fn read_ambiguous_names(&self, read_glob_items: bool) -> Option<AmbiguousNames>;
}

/// What the emitter knows about the crate being compiled, each fact decided on the first
/// diagnostic for which the compiler can answer and kept for the rest of the compilation.
#[derive(Default)]
pub struct CrateFacts {
    /// Whether the crate uses CGP. A crate that does not use CGP can carry no CGP encoding, so its
    /// untransformed diagnostics are left exactly as rustc built them.
    pub cgp_used: OnceCell<bool>,
    /// The type names that name more than one item, so the post-processing keeps the qualifier that
    /// tells such a name's items apart. This set knows the glob-imported names alone.
    pub ambiguous: OnceCell<AmbiguousNames>,
    /// The same, also knowing the items those globs bring in, read from HIR, so it serves only a
    /// diagnostic the tool rewrote, which arrives after lowering.
    pub ambiguous_with_glob_items: OnceCell<AmbiguousNames>,
}

/// The facts of a context that keeps them in its field `emitter_core`, each asked of the compiler
/// until it answers, and then never again.
#[cgp_module(KnowsCrateFacts)]
#[uses(CanReadCrateFacts)]
pub mod known_crate_facts {
    use cargo_cgp_error_processing::Origin;
    use cargo_cgp_strip_paths::AmbiguousNames;
    use cgp::prelude::*;

    use super::{CanReadCrateFacts, CoreField, CrateFacts, EMPTY_AMBIGUOUS_NAMES};

    /// Whether the crate being compiled uses CGP, decided once the compiler can answer. Before then
    /// (a parse or name-resolution error) the answer is `false`, which leaves the diagnostic as
    /// rustc built it.
    pub fn uses_cgp(&self, #[implicit(CoreField<Symbol!("facts")>)] facts: &CrateFacts) -> bool {
        if let Some(&known) = facts.cgp_used.get() {
            return known;
        }
        let Some(known) = self.read_uses_cgp() else {
            return false;
        };
        let _ = facts.cgp_used.set(known);
        known
    }

    /// The type names that name more than one item, decided once the compiler can answer. Before
    /// then the set is empty, which strips every qualifier. A message the tool rewrote also knows
    /// which item each glob import brings in. Reading that needs the HIR, which an untransformed
    /// diagnostic emitted during name resolution would force the compiler to build under the
    /// emitter, so an untransformed message gets the glob-imported names alone.
    pub fn ambiguous_names(
        &self,
        #[implicit(CoreField<Symbol!("facts")>)] facts: &CrateFacts,
        origin: Origin,
    ) -> &AmbiguousNames {
        let read_glob_items = origin == Origin::Rewritten;
        let cell = if read_glob_items {
            &facts.ambiguous_with_glob_items
        } else {
            &facts.ambiguous
        };
        if let Some(names) = cell.get() {
            return names;
        }
        match self.read_ambiguous_names(read_glob_items) {
            Some(names) => cell.get_or_init(|| names),
            None => &EMPTY_AMBIGUOUS_NAMES,
        }
    }
}

/// Post-process a diagnostic after transforming it: strip module paths, resugar the encodings, and
/// reword an unmet field bound. `origin` says whether the tool rewrote it; an untransformed one
/// changes only where the chain recovers a CGP encoding (see [`Origin`]), and only in a crate that
/// loads CGP, so a plain Rust error passes through exactly as rustc built it.
#[cgp_fn(CanPostprocess)]
#[uses(KnowsCrateFacts)]
pub fn postprocess(&self, diag: &mut DiagInner, origin: Origin) {
    if origin == Origin::Untransformed && !self.uses_cgp() {
        return;
    }
    postprocess_diag(diag, origin, self.ambiguous_names(origin));
}

/// Drop the suggestions a CGP macro made wrong ([`drop_attribute_splices`],
/// [`drop_generated_names`]), in a crate that uses CGP.
#[cgp_fn(CanDropMacroSuggestions)]
#[uses(KnowsCrateFacts)]
pub fn drop_macro_suggestions(
    &self,
    #[implicit(CoreField<Symbol!("source_map")>)] source_map: &Option<Arc<SourceMap>>,
    diag: &mut DiagInner,
) {
    if self.uses_cgp() {
        drop_attribute_splices(diag);
        if let Some(source_map) = source_map.as_deref() {
            drop_generated_names(diag, source_map);
        }
    }
}
