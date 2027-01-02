#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod check_facts;
mod check_tables;
mod check_trait_name;
mod code;
mod duplicate_check_decision;
mod duplicate_check_stage;
mod duplicate_check_trait_stage;
mod non_component_decision;
mod non_component_stage;
mod reported;
mod unit_parameters_decision;
mod unit_parameters_stage;
mod unmet_requirement;

pub use check_facts::{
    CanFindCheckImpls, CanListPassingParams, CanReadCheckImpl, CanReadCheckMacro,
    CanRecognizeParameterizedComponent, CanRecognizeRepeatedWiring, CanRecognizeUnitParams,
    CanRecognizeWiredCheck, CheckImpl, CheckImplFinder, CheckImplFinderComponent, CheckImplReader,
    CheckImplReaderComponent, CheckMacroReader, CheckMacroReaderComponent, HasCheckImplType,
    ParameterizedComponentRecognizer, ParameterizedComponentRecognizerComponent,
    PassingParamsLister, PassingParamsListerComponent, RepeatedWiringRecognizer,
    RepeatedWiringRecognizerComponent, UnitParamsRecognizer, UnitParamsRecognizerComponent,
    WiredCheckRecognizer, WiredCheckRecognizerComponent,
};
pub use check_tables::{
    CheckAtUnitParameters, CheckConflict, CheckForm, CheckMistake, CheckOfNonComponent,
    CheckTraitName, DuplicateCheck, DuplicateCheckTrait, HelpCheckAtUnitParameters,
    HelpCheckOfNonComponent, HelpDuplicateCheck, HelpDuplicateCheckTrait,
    PlanCheckAtUnitParameters, PlanCheckOfNonComponent, PlanDuplicateCheck,
    PlanDuplicateCheckTrait,
};
pub use check_trait_name::check_trait_name;
pub use code::{
    CHECK_AT_UNIT_PARAMETERS, CHECK_OF_NON_COMPONENT, DUPLICATE_CHECK, DUPLICATE_CHECK_TRAIT,
};
pub use duplicate_check_decision::{ClassifyDuplicateCheck, NamedConflict, named_conflict_in_text};
pub use duplicate_check_stage::DuplicateCheckStage;
pub use duplicate_check_trait_stage::DuplicateCheckTraitStage;
pub use non_component_decision::ClassifyCheckOfNonComponent;
pub use non_component_stage::CheckOfNonComponentStage;
pub use reported::{HasReportedCheckMistakes, ReportCheckMistake, ReportedCheck, ReportedTable};
pub use unit_parameters_decision::ClassifyCheckAtUnitParameters;
pub use unit_parameters_stage::CheckAtUnitParametersStage;
pub use unmet_requirement::unmet_requirement_in_text;
