#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

pub mod byte_range;
pub mod candidates;
pub mod claim;
pub mod code;
pub mod dedup;
pub mod diagnosis;
pub mod naming;
pub mod order;
pub mod postprocess;
pub mod rewrite;
pub mod shape;
pub mod signals;
pub mod syntax;
pub mod tree;

pub use candidates::{RUSTC_CANDIDATE_LIMIT, bound_candidate_list};
pub use claim::Claim;
pub use dedup::DedupLedger;
pub use diagnosis::{
    Adapter, AnswerNo, AssocTypeMismatch, AutoDispatchOverlap, BodyMistakeFacts, BodyMistakeKind,
    BodySignal, BorrowShape, Bound, BoundHint, BoundLeaf, BoundLeafFacts, BoundLeafShape,
    BuilderStepFailure, COALESCED_SITE_LABEL, COMPONENT_IMPORT_FIX_MESSAGE, CanClearFix,
    CanDescribeCause, CanDrawGraph, CanHelpCause, CanMergeCauses, CanNameFieldlessVariant,
    CanOmitStep, CanOmitStepOfCauses, CanPlanClass, CanRecognizeDataState,
    CanRecognizeUnimplementedProvider, CanReconcileCause, CanWordFailureClass, Cause,
    CauseDescriber, CauseDescriberComponent, CauseHeadline, CauseHelper, CauseHelperComponent,
    CauseIdentity, CauseNotes, CauseReconciler, CauseReconcilerComponent, CauseSignature, Causes,
    CgpImplMisuse, CgpImplProviderNotDeclared, ChainNode, CheckAtUnitParameters, CheckForm,
    CheckMistake, CheckTraitName, ClassPlan, ClassPlanner, ClassPlannerComponent,
    CoalescedHeadline, ComponentNotImported, ComponentNotInModule, CompositeStepOutOfOrder,
    ConsumerFailure, ConsumerHeader, ConsumerTraitAsKey, ConsumerTraitInProviderBound,
    ConsumerTraitInProviderImpl, CopiedFieldFix, CopiedFieldNotCopy, CoreProviderHint, DataLeaf,
    DataOperationFailure, DataStateRecognizer, DataStateRecognizerComponent,
    DataTraitUnimplemented, DelegateLeafFacts, DelegateLeafShape, DepNode, DependencyGraph,
    DependencyTreeLeaf, DerivedComponentName, DescribeAssocTypeMismatch, DescribeBound,
    DescribeCopiedFieldNotCopy, DescribeDataTraitUnimplemented, DescribeField,
    DescribeFieldAlreadySet, DescribeFieldNotOptional, DescribeFieldTypeMismatch,
    DescribeFieldlessVariant, DescribeFieldsNotSet, DescribeMissingDispatchEntry,
    DescribeMissingRedirectWiring, DescribeMissingVariant, DescribeMissingWiring,
    DescribeNotAProvider, DescribePartialLacksDataTrait, DescribePayloadWithoutTrait,
    DescribeProviderForOtherArguments, DescribeSourceWithoutErrorKind, DescribeUnboundedParameter,
    DescribeUnderivedFields, DescribeVariantAlreadyExtracted, DescribeVariantTypeMismatch,
    DescribeVariantsNotExtracted, DescribeWiringWithoutProviderFor, DiagKind, DiagnosisPlan,
    DispatchLeaf, DispatchMismatchFacts, DispatchMismatchOwner, DispatchMismatchShape,
    DispatchPayload, DispatchStep, DuplicateCheck, DuplicateCheckTrait, DuplicateRedirect,
    DuplicateWiring, EntryMistake, EntryParametersNotInKey, EntryTable, ErrorKindFacts,
    ErrorKindFix, ErrorLeaf, ErrorRoute, FailedSubject, FailureClassWorder,
    FailureClassWorderComponent, Field, FieldAlreadySet, FieldFix, FieldIssue, FieldLeaf,
    FieldNotOptional, FieldSteps, FieldTypeMismatch, FieldlessVariant, FieldlessVariantNamer,
    FieldlessVariantNamerComponent, FieldsNotSet, FixClearer, FixClearerComponent, FormatTrait,
    GenericDefaultImpl, GetterReturnsNonCopy, Group, GroupBySharedCause, Grouped, HasChainTypes,
    HasLeafType, Help, HelpAssocTypeMismatch, HelpBound, HelpCopiedFieldNotCopy,
    HelpDataTraitUnimplemented, HelpField, HelpFieldAlreadySet, HelpFieldNotOptional,
    HelpFieldlessVariant, HelpFieldsNotSet, HelpMissingDispatchEntry, HelpMissingRedirectWiring,
    HelpMissingVariant, HelpMissingWiring, HelpNotAProvider, HelpPartialLacksDataTrait,
    HelpPayloadWithoutTrait, HelpSourceWithoutErrorKind, HelpUnboundedParameter,
    HelpUnderivedFields, HelpWiringWithoutProviderFor, HoldsCause, IsDataState, JoinedNamespace,
    KeepAgreedField, KeyNamesNoComponent, KeySegment, KeySegmentFacts, Leaf, LeafTypeProvider,
    LeafTypeProviderComponent, LeaveUnchanged, LogFieldForm, LogFieldNotLogValue,
    LoopKeyWithoutVariable, MergedCause, MissingDispatchEntry, MissingRedirectWiring,
    MissingRedirectWiringFix, MissingUseProvider, MissingVariant, MissingWiring, MissingWiringFix,
    MultipleNamespaces, NameNilPayloadVariant, NilPayloadFix, NoHelp, NonCgpTraitInCgpImpl,
    NotAProvider, NotAProviderFix, OmitUnsetFieldStep, OrphanConflict, OrphanTrigger, OverflowStep,
    OverlapTarget, OverlappingWiring, OwnedGetter, ParameterUse, PartialKind,
    PartialLacksDataTrait, PartialValue, PathTypeNotDeclared, PayloadFix, PayloadWithoutTrait,
    PendingNote, PlanAutoDispatchOverlap, PlanBesideFix, PlanCgpImplProviderNotDeclared,
    PlanCheckAtUnitParameters, PlanComponentNotImported, PlanComponentNotInModule,
    PlanCompositeStepOutOfOrder, PlanConsumerTraitAsKey, PlanConsumerTraitInProviderBound,
    PlanConsumerTraitInProviderImpl, PlanDerivedComponentName, PlanDuplicateCheck,
    PlanDuplicateCheckTrait, PlanDuplicateRedirect, PlanDuplicateWiring,
    PlanEntryParametersNotInKey, PlanGenericDefaultImpl, PlanGetterReturnsNonCopy,
    PlanKeyNamesNoComponent, PlanLogFieldNotLogValue, PlanLoopKeyWithoutVariable,
    PlanMissingUseProvider, PlanMultipleNamespaces, PlanNonCgpTraitInCgpImpl, PlanOrphanConflict,
    PlanOverlappingWiring, PlanPathTypeNotDeclared, PlanProviderImplWithoutMacro,
    PlanProviderNotDeclared, PlanProviderTraitInUses, PlanQuestionMarkOnForeignError,
    PlanRedirectCollision, PlanResolved, PlanUndeclaredRequirement, PlanUndeclaredTrait,
    PlanUnimportedAbstractType, PlanUntypedRaise, PlanWrapForeignError, ProvidedComponent,
    ProviderFailure, ProviderForOtherArguments, ProviderImplWithoutMacro, ProviderLeaf,
    ProviderNotDeclared, ProviderTraitInUses, QuestionMarkOnForeignError, RaiserEntryFacts,
    RealLeaf, RecognizeNotAProvider, ReconcileCopiedFieldNotCopy, ReconcileField,
    ReconcileMissingRedirectWiring, ReconcileMissingWiring, ReconcileNotAProvider,
    ReconcilePayloadWithoutTrait, ReconcileSourceWithoutErrorKind, RedirectCollision, RenderNode,
    RenderNote, Requirement, ResetField, Resolved, ResolvedClass, RewriteWiringOverflow,
    RoutingFacts, RoutingHint, SharedWordings, SourceWithoutErrorKind, SpanPolicy, StepOmitter,
    StepOmitterComponent, StepsFix, Subject, SuggestedCall, UnboundedParameter,
    UndeclaredRequirement, UndeclaredTrait, UnderivedFields, UnimplementedProviderRecognizer,
    UnimplementedProviderRecognizerComponent, UnimportedAbstractType, UnresolvedWiringName,
    UntypedRaise, UseTypeMisspelling, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted, WiredSegment, WiringConflict, WiringHop, WiringHopFacts, WiringKey,
    WiringLeaf, WiringOverflow, WiringWithoutProviderFor, WordBuilderStepFailure,
    WordConsumerFailure, WordDataOperationFailure, WordGroup, WordProviderFailure,
    WordWrapperFailure, WrapForeignError, WrapperFailure, body_mistake, borrowed_type,
    bound_leaf_shape, cgp_impl_provider_not_declared_help, check_at_unit_parameters_help,
    coalesce_underived_fields, component_import_line, component_not_imported_help,
    component_not_in_module_help, component_not_in_module_note, composite_step_out_of_order_help,
    concrete_position, consumer_trait_as_key_help, consumer_trait_in_provider_bound_help,
    consumer_trait_in_provider_impl_help, delegate_leaf_shape, derived_component_name_fix_message,
    derived_component_name_help, derived_component_name_note, dispatch_mismatch_shape,
    duplicate_check_help, duplicate_check_trait_help, entry_parameters_not_in_key_help,
    error_kind_fix, follows_rejected_derive, generic_default_impl_help,
    getter_returns_non_copy_helps, internal_error_note, is_typeable_key, is_under_path,
    keep_agreed, key_names_no_component_help, key_segment_fix, log_field_not_log_value_help,
    loop_key_without_variable_help, merge_helps, missing_use_provider_help, missing_wiring,
    non_cgp_trait_in_cgp_impl_help, orphan_conflict_help, path_type_not_declared_help,
    plan_auto_dispatch_overlap, plan_cgp_impl_provider_not_declared, plan_check_at_unit_parameters,
    plan_component_not_imported, plan_component_not_in_module, plan_composite_step_out_of_order,
    plan_consumer_trait_as_key, plan_consumer_trait_in_provider_bound,
    plan_consumer_trait_in_provider_impl, plan_derived_component_name, plan_duplicate_check,
    plan_duplicate_check_trait, plan_duplicate_redirect, plan_duplicate_wiring,
    plan_entry_parameters_not_in_key, plan_generic_default_impl, plan_getter_returns_non_copy,
    plan_key_names_no_component, plan_log_field_not_log_value, plan_loop_key_without_variable,
    plan_missing_use_provider, plan_multiple_namespaces, plan_non_cgp_trait_in_cgp_impl,
    plan_orphan_conflict, plan_overlapping_wiring, plan_path_type_not_declared,
    plan_provider_impl_without_macro, plan_provider_not_declared, plan_provider_trait_in_uses,
    plan_question_mark_on_foreign_error, plan_redirect_collision, plan_undeclared_requirement,
    plan_undeclared_trait, plan_unimported_abstract_type, plan_untyped_raise,
    plan_wrap_foreign_error, provider_impl_without_macro_help, provider_not_declared_help,
    provider_trait_in_uses_help, question_mark_on_foreign_error_help, redirect_collision_help,
    routing_hint, similar_key, similar_name, undeclared_requirement_helps, undeclared_trait_help,
    unimported_abstract_type_help, untyped_raise_help, use_type_misspelling_help, wiring_hop,
    wiring_overflow_help, wiring_overflow_reason, wrap_foreign_error_help,
};
pub use naming::{
    ELIDED_LIFETIME_HELP, dispatch_walk_name, elide_generated_lifetimes, is_reserved_name,
    reserved_names,
};
pub use postprocess::{
    AmbiguousNames, Origin, context_has_hasfield_impls, postprocess_fragments, postprocess_message,
    resugar_lists, resugar_path, resugar_symbol, rewrite_missing_fields, scan_head_tail,
    strip_module_paths, strip_unambiguous_paths,
};
pub use rewrite::{ComponentNameMap, ComponentTraitNames, RewriteMessage};
pub use shape::{ShapeTag, render_enum_shape, render_struct_shape, render_variant, shape_name};
pub use signals::{
    explain_footer_codes, explain_list_text, explain_pointer_text, invokes_macro,
    is_copy_bound_text, is_explain_footer_text, is_explain_list_text, is_log_value_bound_text,
    is_method_bounds_text, is_method_probe_advice_text, is_missing_type_parameter_help_text,
    is_question_mark_cascade_text, is_question_mark_conversion_text, is_recursion_limit_help_text,
    is_unbounded_type_param_item_text, is_untyped_raise_bound_text, mentions_orphan_param_text,
    mentions_wiring_text, overflow_requirement_rest, unresolved_assoc_type,
    unresolved_type_in_module, unresolved_type_name,
};
pub use syntax::{code_chars, is_ident, is_primitive_type, string_literal_end, with_arguments};
pub use tree::{DependencyTree, render_dependency_forest, render_dependency_tree};
