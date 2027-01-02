//! The class headline of a resolved failure, and the provider that words each class.

use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, ProviderFailure, Resolved,
    ResolvedClass, WrapperFailure,
};
use cargo_cgp_phrase::quoted_list;
use cargo_cgp_rewrite::PROVIDER_TRAIT_UNIMPLEMENTED;
use cgp::prelude::*;

use crate::code::{
    BUILDER_STEP_UNIMPLEMENTED, CONSUMER_TRAIT_UNIMPLEMENTED, DATA_OPERATION_UNIMPLEMENTED,
    WRAPPER_TRAIT_UNIMPLEMENTED,
};

/// What a class sentence reads of a [`Resolved`] beside its class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FailedSubject<'a> {
    /// The trait(s) that are not implemented ([`Resolved::consumers`]).
    pub consumers: &'a [String],
    /// The type that they are not implemented for ([`Resolved::context`]).
    pub context: &'a str,
    /// Whether that type is the checked context itself ([`Resolved::subject_is_context`]).
    pub is_context: bool,
}

impl<'a> From<&'a Resolved> for FailedSubject<'a> {
    fn from(resolved: &'a Resolved) -> Self {
        FailedSubject {
            consumers: &resolved.consumers,
            context: &resolved.context,
            is_context: resolved.subject_is_context,
        }
    }
}

/// Wording the class of a resolved failure. The traits are named from the typed resolution, which
/// keys each component marker by its full path, so two same-named components in different modules
/// can never be confused. A context that wires [`ResolvedClass`] to
/// [`UseDispatch`](cgp::core::component::UseDispatch) words it as the struct of its variant.
#[cgp_component(FailureClassWorder)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanWordFailureClass<Class> {
    /// The class sentence: which traits fail for `subject`, as `class` words the failure.
    fn class_sentence(&self, #[dispatch] class: &Class, subject: &FailedSubject<'_>) -> String;

    /// The class code.
    fn class_code(&self, #[dispatch] class: &Class) -> &'static str;
}

/// Words a provider's failure as the provider trait that the provider lacks for the context.
#[cgp_impl(new WordProviderFailure)]
impl FailureClassWorder<ProviderFailure> {
    fn class_sentence(&self, class: &ProviderFailure, subject: &FailedSubject<'_>) -> String {
        format!(
            "the provider trait {} with context `{}` is not implemented for provider `{}`",
            quoted_list(subject.consumers),
            subject.context,
            class.provider,
        )
    }

    fn class_code(&self, _class: &ProviderFailure) -> &'static str {
        PROVIDER_TRAIT_UNIMPLEMENTED
    }
}

/// Words a builder step's failure as the step that cannot run on its value: a builder, named in
/// words, or the context type of an initializer.
#[cgp_impl(new WordBuilderStepFailure)]
impl FailureClassWorder<BuilderStepFailure> {
    fn class_sentence(&self, class: &BuilderStepFailure, subject: &FailedSubject<'_>) -> String {
        let noun = if subject.consumers.len() == 1 {
            "builder step"
        } else {
            "builder steps"
        };
        let value = match &class.value {
            Some(value) => value.describe(),
            None => format!("`{}`", subject.context),
        };
        format!(
            "the {noun} {} cannot run on {value}",
            quoted_list(subject.consumers)
        )
    }

    fn class_code(&self, _class: &BuilderStepFailure) -> &'static str {
        BUILDER_STEP_UNIMPLEMENTED
    }
}

/// Words a consumer trait's failure, which reads `the consumer trait …`.
#[cgp_impl(new WordConsumerFailure)]
impl FailureClassWorder<ConsumerFailure> {
    fn class_sentence(&self, _class: &ConsumerFailure, subject: &FailedSubject<'_>) -> String {
        unimplemented_sentence("consumer ", subject)
    }

    fn class_code(&self, _class: &ConsumerFailure) -> &'static str {
        CONSUMER_TRAIT_UNIMPLEMENTED
    }
}

/// Words the failure of an extensible-data operation, whose trait reads plainly as `the trait …`.
#[cgp_impl(new WordDataOperationFailure)]
impl FailureClassWorder<DataOperationFailure> {
    fn class_sentence(&self, _class: &DataOperationFailure, subject: &FailedSubject<'_>) -> String {
        unimplemented_sentence("", subject)
    }

    fn class_code(&self, _class: &DataOperationFailure) -> &'static str {
        DATA_OPERATION_UNIMPLEMENTED
    }
}

/// Words the failure of any other trait, which reads plainly as `the trait …`.
#[cgp_impl(new WordWrapperFailure)]
impl FailureClassWorder<WrapperFailure> {
    fn class_sentence(&self, _class: &WrapperFailure, subject: &FailedSubject<'_>) -> String {
        unimplemented_sentence("", subject)
    }

    fn class_code(&self, _class: &WrapperFailure) -> &'static str {
        WRAPPER_TRAIT_UNIMPLEMENTED
    }
}

/// The sentence that `subject` does not implement its traits, each called a `kind` trait. The
/// subject is named `` context `X` `` when it is the checked context, or plainly `` `X` `` when it
/// is a foreign type that merely holds the context (`Router<Arc<MockApp>>`), so that it is not
/// mislabelled a context.
fn unimplemented_sentence(kind: &str, subject: &FailedSubject<'_>) -> String {
    let (noun, verb) = if subject.consumers.len() == 1 {
        ("trait", "is")
    } else {
        ("traits", "are")
    };
    let list = quoted_list(subject.consumers);
    let context = subject.context;
    let name = if subject.is_context {
        format!("context `{context}`")
    } else {
        format!("`{context}`")
    };
    format!("the {kind}{noun} {list} {verb} not implemented for {name}")
}

/// The class headline of a resolved failure: its class's code and sentence. It is the internal
/// headline that matches a re-report the resolver declined (whose text rewrite produces the same
/// sentence), and the displayed one only when the causes are too mixed to state at once (see
/// [`cause_headline`](crate::CauseHeadline::cause_headline)).
#[cgp_fn]
#[uses(CanWordFailureClass<ResolvedClass>)]
pub fn consumer_header(&self, resolved: &Resolved) -> String {
    let sentence = self.class_sentence(&resolved.class, &resolved.into());
    format!("[{}] {sentence}", self.class_code(&resolved.class))
}
