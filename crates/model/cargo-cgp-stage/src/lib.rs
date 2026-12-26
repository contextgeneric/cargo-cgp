#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod buffered;
mod class_reshape;
mod fact_cx;
mod first_take;
mod read;
mod report_once;
mod reshape;
mod stage;

pub use buffered::{
    BufferEditor, BufferEditorComponent, CanEditBuffer, CanReadEarlyHeaders,
    CanReadUnprovableRequirements, EarlyHeaderReader, EarlyHeaderReaderComponent,
    UnprovableContext, UnprovableRequirement, UnprovableRequirementReader,
    UnprovableRequirementReaderComponent,
};
pub use class_reshape::{ReshapeBesideFix, ReshapeOf};
pub use fact_cx::{FactCxBuilder, FactCxBuilderComponent, HasFactCx};
pub use read::{
    ArgumentReader, ArgumentReaderComponent, CanReadArgument, CanReadDiagnostic, CanReadNotes,
    CanReadSpans, CanSearchMessages, DiagnosticReader, DiagnosticReaderComponent, MessageSearcher,
    MessageSearcherComponent, NoteReader, NoteReaderComponent, SpanReader, SpanReaderComponent,
};
pub use report_once::report_once;
pub use reshape::{HasReshapeType, Reshape, Suggestion};
pub use stage::{
    CanRunStage, DiagnosticTypeProvider, DiagnosticTypeProviderComponent, HasDiagnosticType, Stage,
    StageComponent,
};
