//! Wording the causes in a context's wiring or a provider's table.

use cgp::prelude::*;

use crate::code::{DEP_MISSING_DELEGATE_ENTRY, DEP_MISSING_DISPATCH_ENTRY};
use crate::diagnosis::cause::{CauseDescriber, CauseDescriberComponent};
use crate::diagnosis::leaf::{MissingDispatchEntry, MissingRedirectWiring, MissingWiring};
use crate::diagnosis::wording::missing_wiring;

/// Words a component that the context does not wire.
#[cgp_impl(new DescribeMissingWiring)]
impl CauseDescriber<MissingWiring> {
    fn describe_cause(&self, cause: &MissingWiring) -> String {
        missing_wiring(&cause.owner, &cause.component)
    }

    fn cause_code(&self, _cause: &MissingWiring) -> &'static str {
        DEP_MISSING_DELEGATE_ENTRY
    }
}

/// Words a redirect path that no entry terminates.
#[cgp_impl(new DescribeMissingRedirectWiring)]
impl CauseDescriber<MissingRedirectWiring> {
    fn describe_cause(&self, cause: &MissingRedirectWiring) -> String {
        missing_wiring(&cause.context, &cause.path)
    }

    fn cause_code(&self, _cause: &MissingRedirectWiring) -> &'static str {
        DEP_MISSING_DELEGATE_ENTRY
    }
}

/// Words an entry that a provider's table lacks.
#[cgp_impl(new DescribeMissingDispatchEntry)]
impl CauseDescriber<MissingDispatchEntry> {
    fn describe_cause(&self, cause: &MissingDispatchEntry) -> String {
        format!(
            "missing entry for `{}` in provider `{}`",
            cause.key, cause.table
        )
    }

    fn cause_code(&self, _cause: &MissingDispatchEntry) -> &'static str {
        DEP_MISSING_DISPATCH_ENTRY
    }
}
