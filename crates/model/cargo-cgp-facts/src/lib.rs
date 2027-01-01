#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod body_call;
mod borrow;
mod bound_parts;
mod bound_type;
mod bounded_type;
mod builder_step;
mod byte_range;
mod call_trait;
mod component;
mod data_trait;
mod definition_span;
mod dispatch_walk;
mod field;
mod impl_header;
mod import_path;
mod item_name;
mod key;
mod local_impl;
mod local_type;
mod macro_impl;
mod member;
mod misused_dependency;
mod namespace;
mod obligation;
mod omitted_lifetime;
mod owner_impl;
mod param;
mod path;
mod projection_mismatch;
mod rendered_ty;
mod solver;
mod source_text;
mod symbol;
mod trait_param;
mod types;
mod wiring_entry;

pub use body_call::{
    BodyCall, BodyCallLister, BodyCallListerComponent, CallTypeProvider, CallTypeProviderComponent,
    CanListBodyCalls, HasBodyCallTypes, HasCallType, WrittenType,
};
pub use borrow::{BorrowShapeReader, BorrowShapeReaderComponent, CanReadBorrowShape};
pub use bound_parts::{
    BoundParts, BoundPartsReader, BoundPartsReaderComponent, CanReadBoundParts,
    CanReadProviderContext, HasBoundPartsType, ProviderContextReader,
    ProviderContextReaderComponent,
};
pub use bound_type::{
    BoundType, BoundTypeFinder, BoundTypeFinderComponent, CanFindBoundType, CanFindShortNames,
    HasBoundTypeType, ShortNameFinder, ShortNameFinderComponent,
};
pub use bounded_type::{BoundedTypeLister, BoundedTypeListerComponent, CanListBoundedTypes};
pub use builder_step::{
    BuilderStepMarker, BuilderStepMethodNamer, BuilderStepMethodNamerComponent, BuilderStepReader,
    BuilderStepReaderComponent, CanNameBuilderStepMethod, CanReadBuilderStep,
    HasBuilderStepMarkerType,
};
pub use byte_range::{ByteRangeReader, ByteRangeReaderComponent, CanReadByteRange};
pub use call_trait::{
    CallTrait, CallTraitFinder, CallTraitFinderComponent, CanFindCallTraits, narrow_candidates,
};
pub use component::{
    AbstractTypeReader, AbstractTypeReaderComponent, CanFindConsumerTrait, CanFindKeyedTrait,
    CanFindProviderTrait, CanReadAbstractType, CanReadComponentKey, CanReadComponentParams,
    ComponentKeyReader, ComponentKeyReaderComponent, ComponentParamsReader,
    ComponentParamsReaderComponent, ConsumerTraitFinder, ConsumerTraitFinderComponent,
    KeyedTraitFinder, KeyedTraitFinderComponent, ProviderTraitFinder, ProviderTraitFinderComponent,
};
pub use data_trait::{
    CanCheckDerive, CanNameDataDerive, CanRecognizeDataTrait, DataDeriveNamer,
    DataDeriveNamerComponent, DataTraitRecognizer, DataTraitRecognizerComponent, DeriveChecker,
    DeriveCheckerComponent,
};
pub use definition_span::{CanLocateDefinition, DefinitionLocator, DefinitionLocatorComponent};
pub use dispatch_walk::{
    CanReadDispatchStep, CanReadDispatchWalk, DispatchStepReader, DispatchStepReaderComponent,
    DispatchWalkReader, DispatchWalkReaderComponent,
};
pub use field::{
    CanFindSimilarField, CanReadFieldBound, FieldBound, FieldBoundReader,
    FieldBoundReaderComponent, HasFieldBoundType, SimilarFieldFinder, SimilarFieldFinderComponent,
};
pub use impl_header::{
    CanReadImplHeader, GeneratedContext, HasImplHeaderType, ImplHeader, ImplHeaderReader,
    ImplHeaderReaderComponent,
};
pub use import_path::{
    CanCheckNameInScope, CanFindImportPath, CanNameInScope, ImportPathFinder,
    ImportPathFinderComponent, NameScopeChecker, NameScopeCheckerComponent, ScopeNamer,
    ScopeNamerComponent,
};
pub use item_name::{
    CanNameItem, CanNameTrait, CanNameType, ItemNamer, ItemNamerComponent, TraitNamer,
    TraitNamerComponent, TypeNamer, TypeNamerComponent,
};
pub use key::{
    CanDescribeKey, CanDescribeKeyByOwnName, KeyDescriber, KeyDescriberComponent,
    OwnNameKeyDescriber, OwnNameKeyDescriberComponent,
};
pub use local_impl::{
    CanListLocalImpls, HasLocalImplType, LocalImpl, LocalImplLister, LocalImplListerComponent,
};
pub use local_type::{CanRecognizeLocalType, LocalTypeRecognizer, LocalTypeRecognizerComponent};
pub use macro_impl::{
    CanFindContextParam, CanRecognizeMacroImpl, ContextParamFinder, ContextParamFinderComponent,
    MacroImplRecognizer, MacroImplRecognizerComponent,
};
pub use member::{CanNameMember, MemberNamer, MemberNamerComponent};
pub use misused_dependency::{
    CanRecognizeMisusedDependency, MisusedDependencyRecognizer,
    MisusedDependencyRecognizerComponent,
};
pub use namespace::{CanRecognizeNamespace, NamespaceRecognizer, NamespaceRecognizerComponent};
pub use obligation::{
    CanBuildObligation, CanReadImplObligations, CanReadTraitRef, ImplObligationReader,
    ImplObligationReaderComponent, ObligationBuilder, ObligationBuilderComponent, TraitRefReader,
    TraitRefReaderComponent,
};
pub use omitted_lifetime::{
    CanCheckOmittedLifetime, OmittedLifetimeChecker, OmittedLifetimeCheckerComponent,
};
pub use owner_impl::{CanFindOwnerImpl, OwnerImplFinder, OwnerImplFinderComponent};
pub use param::{
    CanNameTypeParam, CanRecognizeParam, ParamRecognizer, ParamRecognizerComponent, TypeParamNamer,
    TypeParamNamerComponent,
};
pub use path::{
    CanRecognizeNil, CanSplitPath, NilRecognizer, NilRecognizerComponent, PathSplitter,
    PathSplitterComponent,
};
pub use projection_mismatch::{HasProjectionMismatchType, ProjectionMismatch};
pub use rendered_ty::{
    CanPrintTy, CanPrintTyByOwnName, CanPrintTyWithLifetimes, CanRenderTy, LifetimeTyPrinter,
    LifetimeTyPrinterComponent, OwnNameTyPrinter, OwnNameTyPrinterComponent, TyPrinter,
    TyPrinterComponent, TyRenderer, TyRendererComponent,
};
pub use solver::{
    CanCheckHolds, CanCheckHoldsUnder, CanResolveProjection, HoldsChecker, HoldsCheckerComponent,
    HoldsUnderChecker, HoldsUnderCheckerComponent, ProjectionResolver, ProjectionResolverComponent,
};
pub use source_text::{CanReadSourceText, SourceTextReader, SourceTextReaderComponent};
pub use symbol::{CanDecodeSymbol, SymbolDecoder, SymbolDecoderComponent};
pub use trait_param::{
    CanListTraitParams, TraitParam, TraitParamLister, TraitParamListerComponent,
};
pub use types::{
    DefIdTypeProvider, DefIdTypeProviderComponent, HasDefIdType, HasObligationType, HasSpanType,
    HasTraitRefType, HasTyType, ObligationTypeProvider, ObligationTypeProviderComponent,
    SpanTypeProvider, SpanTypeProviderComponent, TraitRefTypeProvider,
    TraitRefTypeProviderComponent, TyTypeProvider, TyTypeProviderComponent,
};
pub use wiring_entry::{
    CanListWiringEntries, CanReadDelegate, CanReadJoinedDelegate, CanReadRedirect,
    CanRecognizeRedirect, CanRecognizeTableLookup, DelegateReader, DelegateReaderComponent,
    HasWiringEntryType, JoinedDelegateReader, JoinedDelegateReaderComponent, RedirectReader,
    RedirectReaderComponent, RedirectRecognizer, RedirectRecognizerComponent,
    TableLookupRecognizer, TableLookupRecognizerComponent, WiringEntry, WiringEntryLister,
    WiringEntryListerComponent,
};
