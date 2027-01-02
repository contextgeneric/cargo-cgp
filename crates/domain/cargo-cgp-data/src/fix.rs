//! The facts that causes in extensible data carry for their `help`s alone, which are not part of a
//! cause's identity.

/// A method a `help` tells the reader to call: `to_optional` on a core builder before an optional
/// one's `set`, or `downcast_fields` on an extractor in place of `downcast`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SuggestedCall {
    /// The method to call, e.g. `downcast_fields`.
    pub method: String,
    /// The method the call replaces, e.g. `downcast`, or `None` for a call made first.
    pub replaces: Option<String>,
    /// The path that imports the method's trait, e.g. `cgp::core::field::impls::CanDowncastFields`,
    /// since the data traits are not in the prelude. `None` when no public path is found.
    pub trait_path: Option<String>,
}

/// The builder steps a `help` names for a field a builder lacks or holds twice: a
/// [`FieldsNotSet`](crate::FieldsNotSet) or a [`FieldAlreadySet`](crate::FieldAlreadySet). It is
/// carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct StepsFix {
    /// The steps that set each field the leaf names, in the leaf's order.
    pub fields: Vec<FieldSteps>,
    /// The operation the fields must be set before, such as `finalize_build`, or `None` when a
    /// builder step's own call needs them.
    pub before: Option<String>,
}

/// The builder steps that set one field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldSteps {
    /// The field, e.g. `config`.
    pub field: String,
    /// Each step's method that sets the field, in definition order, e.g. `["build_config"]`.
    pub steps: Vec<String>,
}

impl StepsFix {
    /// Leave out the step whose method is `step` from every field's list.
    pub fn without_step(&mut self, step: &str) {
        for field in &mut self.fields {
            field.steps.retain(|listed| listed != step);
        }
    }
}
