#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod default_impl_decision;
mod entry_facts;
mod entry_generics;
mod entry_parameters_decision;
mod entry_stages;
mod loop_key_decision;
mod reported;
mod unbound_params;
mod written_key;

pub use code::{ENTRY_PARAMETERS_NOT_IN_KEY, GENERIC_DEFAULT_IMPL, LOOP_KEY_WITHOUT_VARIABLE};
pub use default_impl_decision::ClassifyGenericDefaultImpl;
pub use entry_facts::{
    CanDescribeNamespaceByOwnName, CanEraseLifetimes, CanListImplParams, CanListNamedParams,
    CanListParamBounds, CanListParamImpls, CanReadEntryTrait, CanRecognizeRedirect,
    CanReplaceParam, EntryTrait, EntryTraitReader, EntryTraitReaderComponent, HasParamBoundType,
    HasParamImplType, ImplParam, ImplParamLister, ImplParamListerComponent, LifetimeEraser,
    LifetimeEraserComponent, NamedParamLister, NamedParamListerComponent,
    OwnNameNamespaceDescriber, OwnNameNamespaceDescriberComponent, ParamBinding, ParamBound,
    ParamBoundLister, ParamBoundListerComponent, ParamImpl, ParamImplLister,
    ParamImplListerComponent, ParamKind, ParamReplacer, ParamReplacerComponent, RedirectRecognizer,
    RedirectRecognizerComponent,
};
pub use entry_generics::{
    EntryMistake, EntryParametersNotInKey, EntryTable, GenericDefaultImpl, LoopKeyWithoutVariable,
    ParameterUse, PlanEntryParametersNotInKey, PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable,
    entry_parameters_not_in_key_help, generic_default_impl_help, loop_key_without_variable_help,
    plan_entry_parameters_not_in_key, plan_generic_default_impl, plan_loop_key_without_variable,
};
pub use entry_parameters_decision::{
    CanBindLoopVariable, CanConfirmRegistration, CanReadParameterUse,
    ClassifyEntryParametersNotInKey,
};
pub use entry_stages::{EntryParametersStage, GenericDefaultImplStage, LoopKeyStage};
pub use loop_key_decision::ClassifyLoopKeyWithoutVariable;
pub use reported::{HasReportedEntryMistakes, ReportEntryMistake};
pub use unbound_params::unbound_params;
pub use written_key::written_key;
