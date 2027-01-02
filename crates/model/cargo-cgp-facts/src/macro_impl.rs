//! The questions of whether a macro of CGP wrote an impl, and where the macro was called.

use cgp::prelude::*;

use crate::{HasDefIdType, HasSpanType};

/// Telling the impl of a CGP definition from one that the program wrote as an impl.
#[cgp_component(MacroImplRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeMacroImpl {
    /// Whether the impl `impl_did` is of this crate and comes from a `#[cgp_fn]`, a `#[cgp_impl]`,
    /// or a `#[cgp_module]`, the definitions that declare what they need by `#[uses]`. An impl
    /// under `#[cgp_provider]` does not, and neither does a composite of `#[cgp_builder]`. Each
    /// macro is known by its definition, so an import under another name changes nothing.
    fn is_definition_impl(&self, impl_did: DefId) -> bool;
}

/// Finding where the macro behind an impl was called.
#[cgp_component(ContextParamFinder)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub trait CanFindContextParam {
    /// The place of the parameter `__Context__`, which CGP's macros give an impl whose definition
    /// names no context, or `None` when the impl `impl_did` has none or is of another crate. The
    /// place is that of the macro's call. A parameter that the program names `__Context__` itself
    /// counts too, with its own place.
    ///
    /// The answer reads the impl's source alone, so it can be asked while the compiler still works
    /// out the impl.
    fn context_param_span(&self, impl_did: DefId) -> Option<Span>;
}
