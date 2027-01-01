#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod copied_field;
mod declared;
mod describe;
mod field_cause;
mod field_issue;
mod find_issue;
mod fix;
mod group_cause;
mod groups;
mod help;
mod leaf_cases;
mod leaves;
mod owned_read;
mod read_as;
mod read_source;
mod reconcile;
mod required_type;
mod type_mismatch;

pub use code::{
    DEP_COPIED_FIELD_NOT_COPY, DEP_FIELD_TYPE_MISMATCH, DEP_MISSING_FIELD,
    DEP_UNIMPLEMENTED_ACCESSOR,
};
pub use copied_field::{CanNameCopiedField, CanNameCopiedFieldMismatch};
pub use declared::{
    CanFindDeclaredField, CanFindFieldOwner, CanNameTupleIndex, CanReadDerefTarget,
    CanReadFieldType, CanRecognizeNamedFields, DeclaredFieldFinder, DeclaredFieldFinderComponent,
    DerefTargetReader, DerefTargetReaderComponent, FieldOwnerFinder, FieldOwnerFinderComponent,
    FieldTypeReader, FieldTypeReaderComponent, NamedFieldsRecognizer,
    NamedFieldsRecognizerComponent, TupleIndexNamer, TupleIndexNamerComponent,
};
pub use describe::{
    DescribeCopiedFieldNotCopy, DescribeField, DescribeFieldTypeMismatch, DescribeUnderivedFields,
};
pub use field_cause::CanNameFieldCause;
pub use field_issue::FieldIssue;
pub use find_issue::CanFindFieldIssue;
pub use fix::{CopiedFieldFix, FieldFix, FieldTyText, ReadSource};
pub use group_cause::GroupField;
pub use help::{HelpCopiedFieldNotCopy, HelpField, HelpUnderivedFields};
pub use leaf_cases::{ClassifyCopiedField, ClassifyField, FindCopiedFieldNotCopy};
pub use leaves::{CopiedFieldNotCopy, Field, FieldLeaf, FieldTypeMismatch, UnderivedFields};
pub use owned_read::{
    CanCheckClone, CanReadCopiedType, CanReadOwnedRead, CloneChecker, CloneCheckerComponent,
    CopiedTypeReader, CopiedTypeReaderComponent, HasOwnedReadType, OwnedGetter, OwnedRead,
    OwnedReadReader, OwnedReadReaderComponent,
};
pub use read_as::{
    CanNameReadAs, CanReadRequiredAssocType, HasRequiredAssocTypeType, ReadAs, RequiredAssocType,
    RequiredAssocTypeReader, RequiredAssocTypeReaderComponent,
};
pub use read_source::CanTellReadSource;
pub use reconcile::{ReconcileCopiedFieldNotCopy, ReconcileField};
pub use required_type::{
    CanReadRequiredFieldType, RequiredFieldTypeReader, RequiredFieldTypeReaderComponent,
};
