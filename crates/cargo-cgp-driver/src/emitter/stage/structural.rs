//! The stage for a structural mistake in a wiring or its checks.

use cargo_cgp_error_processing::{CheckMistake, Claim, ClassPlan, EntryMistake, SpanPolicy};
use rustc_errors::codes::{E0119, E0207, E0277, E0428};
use rustc_errors::{DiagArgValue, DiagInner};
use rustc_middle::ty::TyCtxt;

use crate::detect;
use crate::emitter::pipeline::Reshape;

/// The structural stage, with its memory: the mistakes already reported, so a mistake rustc reports
/// as several errors becomes one.
#[derive(Default)]
pub struct StructuralStage {
    /// The mistakes in check tables already reported.
    pub reported_check_mistakes: Vec<CheckMistake>,
    /// The mistakes in entries' generic parameters already reported.
    pub reported_entry_mistakes: Vec<EntryMistake>,
}

impl StructuralStage {
    /// Reword an error on the generated items of a structural mistake, such as a check table
    /// listing one entry twice, to name the mistake and carry its fix, or drop a repeat of one
    /// already reported. One mistake can produce several errors: a loop's key and value variables,
    /// or each parameter of an entry, are unconstrained in the entry and in its `IsProviderFor`
    /// twin.
    pub fn run(&mut self, tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<Claim<Reshape>> {
        match check_mistake(tcx, diag) {
            Some(Claim::Take(mistake)) => Some(report_once(
                &mut self.reported_check_mistakes,
                mistake,
                |mistake| Reshape::new(ClassPlan::check_mistake(mistake), mistake.span_policy()),
            )),
            Some(Claim::Drop) => Some(Claim::Drop),
            // rustc's suggestions to remove the parameter or add it to the context are not the fix;
            // the caret stays on the parameter alone.
            None => Some(report_once(
                &mut self.reported_entry_mistakes,
                entry_mistake(tcx, diag)?,
                |mistake| Reshape::new(ClassPlan::entry_mistake(mistake), SpanPolicy::Primary),
            )),
        }
    }
}

/// The reshape of a mistake that `reported` does not hold yet, which it then does, or a
/// `Claim::Drop` for a repeat.
fn report_once<Mistake: PartialEq>(
    reported: &mut Vec<Mistake>,
    mistake: Mistake,
    reshape: impl FnOnce(&Mistake) -> Reshape,
) -> Claim<Reshape> {
    if reported.contains(&mistake) {
        return Claim::Drop;
    }
    let reshape = reshape(&mistake);
    reported.push(mistake);
    Claim::Take(reshape)
}

/// The mistake in a check table recovered from the generated items at `diag`'s caret: an `E0119`
/// between two identical check impls is a table listing one entry twice (a `Claim::Drop` when
/// `delegate_and_check_components!` wrote it, since the wiring conflict states the mistake), an
/// `E0428` on a check trait is two tables whose check traits share a name, and an `E0277` on a
/// check entry checked at the unit parameters is an entry that names no parameters for a component
/// that takes some. `None` for any other diagnostic.
fn check_mistake(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<Claim<CheckMistake>> {
    let primary_span = diag.span.primary_span()?;
    match diag.code? {
        E0119 => {
            let claim = detect::detect_duplicate_check(tcx?, primary_span)?;
            Some(claim.map(CheckMistake::DuplicateCheck))
        }
        // Name resolution reports a name defined twice, and the derived diagnostic carries the
        // name as an argument rather than in a plain-string message; its one secondary label is
        // the earlier definition.
        E0428 => {
            let Some(DiagArgValue::Str(name)) = diag.args.get("name") else {
                return None;
            };
            let first = diag
                .span
                .span_labels()
                .into_iter()
                .find(|label| !label.is_primary)?
                .span;
            let mistake = detect::detect_duplicate_check_trait(name, first, primary_span)?;
            Some(Claim::Take(CheckMistake::DuplicateCheckTrait(mistake)))
        }
        E0277 => {
            let mistake = detect::detect_check_at_unit_parameters(tcx?, primary_span)?;
            Some(Claim::Take(CheckMistake::CheckAtUnitParameters(mistake)))
        }
        _ => None,
    }
}

/// The mistake in an entry's generic parameters recovered from the generated items at `diag`'s
/// caret: an `E0207` is a `for` loop whose key does not use its variable, a `#[default_impl]` on a
/// generic provider impl, or a wiring entry whose key does not use its generic parameters. `None`
/// for any other diagnostic.
fn entry_mistake(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<EntryMistake> {
    if diag.code != Some(E0207) {
        return None;
    }
    let (tcx, primary_span) = (tcx?, diag.span.primary_span()?);
    detect::detect_loop_key_without_variable(tcx, primary_span)
        .map(EntryMistake::LoopKeyWithoutVariable)
        .or_else(|| {
            detect::detect_generic_default_impl(tcx, primary_span)
                .map(EntryMistake::GenericDefaultImpl)
        })
        .or_else(|| {
            detect::detect_entry_parameters_not_in_key(tcx, primary_span)
                .map(EntryMistake::EntryParametersNotInKey)
        })
}
