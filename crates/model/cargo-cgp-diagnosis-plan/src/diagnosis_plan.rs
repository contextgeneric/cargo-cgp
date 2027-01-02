//! The plan the emitter applies, and the function that builds it.
//!
//! [`PlanResolved::plan_resolved`] is the rustc-free heart of the typed-resolution transform. From
//! the recovered [`Resolved`] and the diagnostic's kind, main-message text, and note texts, it
//! decides the main message and the replacement sub-messages. The resolver takes those inputs from
//! the live `DiagInner` and turns the strings of the [`DiagnosisPlan`] into `rustc`
//! sub-diagnostics.

use cargo_cgp_cause::{CanHelpCause, merge_helps};
use cargo_cgp_coded_header::split_code;
use cargo_cgp_leaf::{Leaf, Resolved, coalesce_underived_fields, without_explained_reads};
use cargo_cgp_plan::DiagKind;
use cargo_cgp_signals::parse_trait_bound;
use cgp::prelude::*;

use crate::categorized_header::{CategorizedHeader, Header, bound_leaf};
use crate::headline::CauseHeadline;
use crate::pending_note::PendingNote;

/// The plan for transforming a resolved wiring failure's diagnostic: the replacement main
/// message (or `None` to keep rustc's own), the `help` sub-messages, and the `note` sub-messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosisPlan {
    /// The displayed main message: the `[CGP-Exxx]` code and the cause (see
    /// [`CauseHeadline::cause_headline`]), or `None` when the original is not an identified
    /// CGP class and must be kept.
    pub header: Option<String>,
    /// The internal headline: the code and the class sentence, as a declined re-report of the same
    /// failure would be worded by the text rewrite. The de-duplication ledger matches on it; it is
    /// shown only when the causes are too mixed to state at once. `None` exactly when `header` is.
    pub class_header: Option<String>,
    /// The headline a declined re-report of the same failure would carry when it differs from the
    /// class headline: the provider form the text rewrite gives an `IsProviderFor` headline the
    /// resolver classed by its consumer. The ledger records it as a second key.
    pub declined_header: Option<String>,
    /// The `help` messages naming each fix the causes call for, in the order the causes are listed
    /// (see [`merge_helps`]).
    pub helps: Vec<String>,
    /// The `root cause:` note, **not yet rendered**: see [`PendingNote`].
    pub note: PendingNote,
}

impl DiagnosisPlan {
    /// Whether the block may join a coalesced block at flush: its headline was rewritten and does
    /// not state a single leaf of its own (a type mismatch, or a kept rustc headline over an
    /// ordinary bound), so the block reads the same when merged with others sharing its cause.
    pub fn coalesces(&self) -> bool {
        self.header.is_some() && self.note.header_leaf.is_none()
    }
}

/// Build the [`DiagnosisPlan`] for a resolved failure. The main message is rewritten only when it
/// is an identified CGP class (see `categorized_header`), and then it states the cause: a mismatch
/// headline is its cause sentence, and every other class gives way to
/// [`CauseHeadline::cause_headline`], keeping the class sentence as the internal headline. The
/// sub-messages are replaced either way. When the main message already states the leaf (a mismatch,
/// or a kept rustc headline that restates the ordinary bound or goes below it), the note drops its
/// `root cause:` lead so it does not repeat the header. A read of a field that another cause
/// explains is left out of all of this ([`without_explained_reads`]). Causes that share one fix
/// (several underived fields on one struct) are first coalesced into a single cause
/// ([`coalesce_underived_fields`]), so the note lists one root cause per required fix. The note is
/// returned unrendered, as a [`PendingNote`]; the caller renders it once it knows what earlier
/// notes have drawn.
#[cgp_fn]
#[uses(CategorizedHeader, CauseHeadline, CanHelpCause<Leaf>)]
pub fn plan_resolved(
    &self,
    kind: DiagKind,
    main_message: Option<&str>,
    notes: &[&str],
    resolved: &Resolved,
) -> DiagnosisPlan {
    let resolved = &Resolved {
        causes: without_explained_reads(&resolved.causes),
        ..resolved.clone()
    };
    let Header {
        text,
        states_leaf,
        declined,
    } = self.categorized_header(kind, main_message, notes, resolved);
    let causes = coalesce_underived_fields(&resolved.causes);
    let helps = merge_helps(causes.iter().map(|cause| self.cause_helps(&cause.leaf)));
    // A mismatch headline already is its cause; every other class headline gives way to the cause.
    let header = text.as_deref().map(|class| match &states_leaf {
        Some(_) => class.to_owned(),
        None => match split_code(class) {
            Some((code, sentence)) => self.cause_headline(code, sentence, &causes),
            None => class.to_owned(),
        },
    });
    // The leaf the main message already states, whether because the header was *rewritten* from
    // that leaf or because rustc's kept header restates the ordinary bound the walk descended to,
    // or says what that bound lacks. Its note then drops the `root cause:` lead rather than
    // repeating the header.
    let header_leaf = states_leaf.or_else(|| {
        if text.is_some() {
            return None;
        }
        bound_leaf(resolved, parse_trait_bound(main_message?)?.bound).cloned()
    });

    DiagnosisPlan {
        header,
        class_header: text,
        declined_header: declined,
        helps,
        note: PendingNote {
            header_leaf,
            causes,
            growing: resolved.growing.clone(),
        },
    }
}
