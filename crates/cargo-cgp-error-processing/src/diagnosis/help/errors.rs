//! Helping with the causes in a source error.

use cargo_cgp_wiring_key::is_typeable_key;
use cgp::prelude::*;

use crate::diagnosis::cause::{CauseHelper, CauseHelperComponent};
use crate::diagnosis::leaf::{ErrorKindFix, ErrorRoute, SourceWithoutErrorKind};
use crate::diagnosis::wording::{Grouped, Help};

/// Helps with a source error without an error kind.
#[cgp_impl(new HelpSourceWithoutErrorKind)]
impl CauseHelper<SourceWithoutErrorKind> {
    fn cause_helps(&self, cause: &SourceWithoutErrorKind) -> Vec<Help> {
        let helps = error_kind_helps(&cause.source, &cause.fix);
        helps.into_iter().map(Help::Whole).collect()
    }

    fn shared_lead(&self, _cause: &SourceWithoutErrorKind) -> Option<Grouped> {
        None
    }
}

/// The `help`s for a source error without an error kind: implementing `core::error::Error` for a
/// type the program owns, then a route to a raiser that formats the source, in the form the
/// context's wiring takes. The route help names no provider, and it is left out when the type
/// implements neither formatting trait, when the wiring takes another form, or when the source's
/// entry could not be pasted.
fn error_kind_helps(source: &str, fix: &ErrorKindFix) -> Vec<String> {
    let mut helps = Vec::new();
    if fix.local {
        helps.push(format!("implement `core::error::Error` for `{source}`"));
    }
    let or = if fix.local { "or " } else { "" };
    if let (Some(format), Some(route)) = (fix.format, &fix.route)
        && is_typeable_key(source)
    {
        let format = format.name();
        helps.push(match route {
            ErrorRoute::BareKey {
                component,
                provider,
            } => format!(
                "{or}replace `{component}: {provider}` with `open {component};` and one entry for \
                 each source type the context raises, with `{source}`'s routed to a raiser that \
                 formats it through `{format}`"
            ),
            ErrorRoute::Redirect { path } => format!(
                "{or}route `{source}` to a raiser that formats it through `{format}`, with its \
                 entry `{path}.{source}`"
            ),
        });
    }
    helps
}
