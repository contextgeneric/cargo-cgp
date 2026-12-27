//! The helps of a class that the emitter reshapes, and the component that asks for them.

use cgp::prelude::*;

/// The fixes that a class of mistake calls for. No header and no note reads them, so a provider can
/// change without changing what a report says of the mistake. A context that wires an enum of
/// classes to [`UseDispatch`](cgp::core::component::UseDispatch) helps with the payload of its
/// variant.
#[cgp_component(ClassHelper)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanHelpClass<Class> {
    /// The `help`s that name the fix of `class`, in order. Empty where the tool can state none.
    fn class_helps(&self, #[dispatch] class: &Class) -> Vec<String>;
}

/// For a class without a fix to state.
#[cgp_impl(new NoClassHelp)]
impl<Class> ClassHelper<Class> {
    fn class_helps(&self, _class: &Class) -> Vec<String> {
        Vec::new()
    }
}
