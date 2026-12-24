#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

pub mod code;
pub mod diagnosis;
pub mod signals;

pub use diagnosis::{
    AutoDispatchOverlap, BodyMistakeFacts, BodyMistakeKind, BodySignal, BoundLeafFacts,
    BoundLeafShape, BuilderStepFailure, COMPONENT_IMPORT_FIX_MESSAGE, CanWordFailureClass,
    CauseHeadline, CauseNotes, CauseSignature, CgpImplMisuse, CgpImplProviderNotDeclared,
    CoalescedHeadline, ComponentNotImported, ComponentNotInModule, CompositeStepOutOfOrder,
    ConsumerFailure, ConsumerHeader, ConsumerTraitAsKey, ConsumerTraitInProviderBound,
    ConsumerTraitInProviderImpl, DataOperationFailure, DerivedComponentName, DiagnosisPlan,
    EntryMistake, EntryParametersNotInKey, EntryTable, FailedSubject, FailureClassWorder,
    FailureClassWorderComponent, GenericDefaultImpl, GetterReturnsNonCopy, GroupBySharedCause,
    KeyNamesNoComponent, Leaf, LogFieldForm, LogFieldNotLogValue, LoopKeyWithoutVariable,
    MergedCause, MissingUseProvider, NonCgpTraitInCgpImpl, OverlapTarget, OwnedGetter,
    ParameterUse, PathTypeNotDeclared, PendingNote, PlanAutoDispatchOverlap,
    PlanCgpImplProviderNotDeclared, PlanComponentNotImported, PlanComponentNotInModule,
    PlanCompositeStepOutOfOrder, PlanConsumerTraitAsKey, PlanConsumerTraitInProviderBound,
    PlanConsumerTraitInProviderImpl, PlanDerivedComponentName, PlanEntryParametersNotInKey,
    PlanGenericDefaultImpl, PlanGetterReturnsNonCopy, PlanKeyNamesNoComponent,
    PlanLogFieldNotLogValue, PlanLoopKeyWithoutVariable, PlanMissingUseProvider,
    PlanNonCgpTraitInCgpImpl, PlanPathTypeNotDeclared, PlanProviderImplWithoutMacro,
    PlanProviderNotDeclared, PlanProviderTraitInUses, PlanQuestionMarkOnForeignError, PlanResolved,
    PlanUndeclaredRequirement, PlanUndeclaredTrait, PlanUnimportedAbstractType, PlanUntypedRaise,
    PlanWrapForeignError, ProviderFailure, ProviderImplWithoutMacro, ProviderNotDeclared,
    ProviderTraitInUses, QuestionMarkOnForeignError, RealLeaf, RenderNote, Requirement, Resolved,
    ResolvedClass, SharedWordings, UndeclaredRequirement, UndeclaredTrait, UnimportedAbstractType,
    UnresolvedWiringName, UntypedRaise, UseTypeMisspelling, WordBuilderStepFailure,
    WordConsumerFailure, WordDataOperationFailure, WordProviderFailure, WordWrapperFailure,
    WrapForeignError, WrapperFailure, body_mistake, bound_leaf_shape,
    cgp_impl_provider_not_declared_help, coalesce_underived_fields, component_import_line,
    component_not_imported_help, component_not_in_module_help, component_not_in_module_note,
    composite_step_out_of_order_help, consumer_trait_as_key_help,
    consumer_trait_in_provider_bound_help, consumer_trait_in_provider_impl_help,
    derived_component_name_fix_message, derived_component_name_help, derived_component_name_note,
    entry_parameters_not_in_key_help, follows_rejected_derive, generic_default_impl_help,
    getter_returns_non_copy_helps, key_names_no_component_help, log_field_not_log_value_help,
    loop_key_without_variable_help, missing_use_provider_help, non_cgp_trait_in_cgp_impl_help,
    path_type_not_declared_help, plan_auto_dispatch_overlap, plan_cgp_impl_provider_not_declared,
    plan_component_not_imported, plan_component_not_in_module, plan_composite_step_out_of_order,
    plan_consumer_trait_as_key, plan_consumer_trait_in_provider_bound,
    plan_consumer_trait_in_provider_impl, plan_derived_component_name,
    plan_entry_parameters_not_in_key, plan_generic_default_impl, plan_getter_returns_non_copy,
    plan_key_names_no_component, plan_log_field_not_log_value, plan_loop_key_without_variable,
    plan_missing_use_provider, plan_non_cgp_trait_in_cgp_impl, plan_path_type_not_declared,
    plan_provider_impl_without_macro, plan_provider_not_declared, plan_provider_trait_in_uses,
    plan_question_mark_on_foreign_error, plan_undeclared_requirement, plan_undeclared_trait,
    plan_unimported_abstract_type, plan_untyped_raise, plan_wrap_foreign_error,
    provider_impl_without_macro_help, provider_not_declared_help, provider_trait_in_uses_help,
    question_mark_on_foreign_error_help, undeclared_requirement_helps, undeclared_trait_help,
    unimported_abstract_type_help, untyped_raise_help, use_type_misspelling_help,
    wrap_foreign_error_help,
};
pub use signals::{
    is_copy_bound_text, is_log_value_bound_text, is_missing_type_parameter_help_text,
    is_question_mark_conversion_text, is_untyped_raise_bound_text, unresolved_assoc_type,
    unresolved_type_in_module,
};
