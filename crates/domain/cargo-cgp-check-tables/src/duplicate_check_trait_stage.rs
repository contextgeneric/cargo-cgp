//! The stage for two check tables whose check traits share a name.

use cargo_cgp_claim::Claim;
use cargo_cgp_stage::{
    CanReadArgument, CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasReshapeType, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{
    CanReadCheckMacro, CheckMistake, DuplicateCheckTrait, ReportCheckMistake, ReportedTable,
    check_trait_name,
};

/// Reports two check tables whose check traits share a name, from the `E0428` on the later trait.
/// Name resolution reports it, so the stage builds no fact context, and asks its own context alone
/// which macro wrote each definition. The name is an argument of rustc's message, and the one
/// secondary label is the earlier definition. A check trait is the only item that a check macro
/// spans on its own code, so a definition from its expansion is one. A trait of the program's own,
/// and the struct of a nested table, which is spanned on the name that the program writes, keep
/// rustc's error.
#[cgp_impl(new DuplicateCheckTraitStage)]
#[uses(
    ReportCheckMistake,
    CanReadDiagnostic,
    CanReadArgument,
    CanReadSpans,
    CanReadCheckMacro
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(428) {
            return None;
        }
        let name = Self::argument(diag, "name")?;
        let first = self.check_macro_at(Self::secondary_span(diag)?)?;
        let caret = Self::primary_span(diag)?;
        let second = self.check_macro_at(caret)?;
        let mistake = DuplicateCheckTrait {
            name: check_trait_name(name, &first, &second),
            first,
            second,
        };
        Some(self.report_check_mistake(
            ReportedTable::Place(caret),
            CheckMistake::DuplicateCheckTrait(mistake),
        ))
    }
}
