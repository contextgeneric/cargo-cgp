//! Wording the causes in a source error.

use cgp::prelude::*;

use crate::code::DEP_SOURCE_WITHOUT_ERROR_KIND;
use crate::diagnosis::cause::{CauseDescriber, CauseDescriberComponent};
use crate::diagnosis::leaf::SourceWithoutErrorKind;

/// Words a source error without an error kind.
#[cgp_impl(new DescribeSourceWithoutErrorKind)]
impl CauseDescriber<SourceWithoutErrorKind> {
    fn describe_cause(&self, cause: &SourceWithoutErrorKind) -> String {
        format!(
            "`{}` has no error kind: it does not implement `core::error::Error`",
            cause.source
        )
    }

    fn cause_code(&self, _cause: &SourceWithoutErrorKind) -> &'static str {
        DEP_SOURCE_WITHOUT_ERROR_KIND
    }
}
