#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod call_facts;
mod code;
mod missing_use_provider;
mod missing_use_provider_decision;
mod missing_use_provider_stage;
mod undeclared_trait;
mod undeclared_trait_decision;
mod undeclared_trait_stage;

pub use call_facts::{
    BlanketTraitRecognizer, BlanketTraitRecognizerComponent, CallScopeReader,
    CallScopeReaderComponent, CanFindImplParam, CanListTraitFunctions, CanPrintTraitBound,
    CanReadCallScope, CanReadFixedArguments, CanReadHeaderArguments, CanReadReceiverType,
    CanRecognizeBlanketTrait, CanRecognizeHeldType, FixedArgumentReader,
    FixedArgumentReaderComponent, HasReceiverType, HasTraitFunctionType, HeaderArgumentReader,
    HeaderArgumentReaderComponent, HeldTypeRecognizer, HeldTypeRecognizerComponent,
    ImplParamFinder, ImplParamFinderComponent, ReceiverType, ReceiverTypeReader,
    ReceiverTypeReaderComponent, TraitBoundPrinter, TraitBoundPrinterComponent, TraitFunction,
    TraitFunctionLister, TraitFunctionListerComponent,
};
pub use code::{INNER_PROVIDER_NOT_IMPORTED, UNDECLARED_TRAIT};
pub use missing_use_provider::{
    HelpMissingUseProvider, MissingUseProvider, PlanMissingUseProvider,
};
pub use missing_use_provider_decision::{
    CalledProviderTrait, ClassifyMissingUseProvider, WriteUseProviderBound,
};
pub use missing_use_provider_stage::MissingUseProviderStage;
pub use undeclared_trait::{HelpUndeclaredTrait, PlanUndeclaredTrait, UndeclaredTrait};
pub use undeclared_trait_decision::{
    CallOnContext, CandidateTraits, ClassifyUndeclaredTrait, DeclaredAs, DeclaredReceiver,
    FixedTypeArguments, IsNamedContext, IsServedByImpl, QualifiedCallTraits, WriteUsesBound,
};
pub use undeclared_trait_stage::{FailingReceiver, UndeclaredTraitStage, bounded_receiver_in_text};
